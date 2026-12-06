//! A page of a rendered document as a PNG, drawn by poppler's `pdftoppm`.
//!
//! Poppler is already in the image as LibreOffice's PDF import library, so the
//! binary costs little, and it draws what viewers draw. The page is measured
//! before anything is drawn, so a request cannot ask for an image larger than
//! [`MAX_SIDE`] on a side, whatever the page size.

use std::path::Path;
use std::time::Duration;

use axum::http::StatusCode;
use lopdf::{Object, ObjectId};
use rusticdoc_core::Error;

use crate::error::{ApiError, ApiResult};

/// Most pixels an image may have on either side.
pub const MAX_SIDE: u32 = 4000;

/// Address space pdftoppm may use: a full 4000-pixel square image is 48 MB, and
/// the rest is room for fonts and a page's content.
const PDFTOPPM_MEMORY: u64 = 1024 * 1024 * 1024;
/// The widths a request may ask for.
pub const MIN_WIDTH: u32 = 16;
pub const MAX_WIDTH: u32 = 2000;
/// The resolutions a request may ask for.
pub const MIN_DPI: u32 = 18;
pub const MAX_DPI: u32 = 300;
/// The highest page number a request may name.
pub const MAX_PAGE: u32 = 100_000;
/// The width when a request names neither.
pub const DEFAULT_WIDTH: u32 = 800;

/// How large to draw the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// This many pixels wide, as tall as the page's shape makes it.
    Width(u32),
    /// At this resolution, as large as the page is.
    Dpi(u32),
}

impl Size {
    /// The size `width` and `dpi` ask for, within the limits. Asking for both
    /// is asking for two things.
    pub fn parse(width: Option<&str>, dpi: Option<&str>) -> ApiResult<Self> {
        let number = |name: &str, text: &str, min: u32, max: u32| -> ApiResult<u32> {
            match text.trim().parse::<u32>() {
                Ok(n) if (min..=max).contains(&n) => Ok(n),
                _ => Err(ApiError::bad_request(format!(
                    "'{name}' is a whole number from {min} to {max}"
                ))),
            }
        };
        match (width, dpi) {
            (Some(_), Some(_)) => Err(ApiError::bad_request("send 'width' or 'dpi', not both")),
            (Some(w), None) => Ok(Size::Width(number("width", w, MIN_WIDTH, MAX_WIDTH)?)),
            (None, Some(d)) => Ok(Size::Dpi(number("dpi", d, MIN_DPI, MAX_DPI)?)),
            (None, None) => Ok(Size::Width(DEFAULT_WIDTH)),
        }
    }

    /// The image's size for a page of `width` by `height` points.
    fn pixels(self, width: f32, height: f32) -> (f32, f32) {
        match self {
            Size::Width(w) => (w as f32, w as f32 * height / width.max(1.0)),
            Size::Dpi(d) => (width / 72.0 * d as f32, height / 72.0 * d as f32),
        }
    }

    /// As [`Size::pixels`], at no more than `max_dpi` when one is given: a
    /// width that would draw a small page sharper than that is drawn at
    /// `max_dpi` instead, as large as the page is.
    fn pixels_within(self, width: f32, height: f32, max_dpi: Option<u32>) -> (f32, f32) {
        let (w, h) = self.pixels(width, height);
        match max_dpi {
            Some(max) if w * 72.0 / width.max(1.0) > max as f32 => {
                Size::Dpi(max).pixels(width, height)
            }
            _ => (w, h),
        }
    }
}

/// A ceiling on a preview's resolution, from the text of a header: a whole
/// number in the range `dpi` itself may have.
pub fn parse_max_dpi(text: &str) -> Option<u32> {
    let text = text.trim();
    let plain = !text.is_empty() && text.len() <= 3 && text.bytes().all(|b| b.is_ascii_digit());
    text.parse::<u32>()
        .ok()
        .filter(|n| plain && (MIN_DPI..=MAX_DPI).contains(n))
}

/// Where a mark's rows go on a page `width` by `height` points: the distance
/// of each row's middle from the bottom of the page. A page of an ordinary
/// shape has one, in its middle. A page much taller than it is wide has one
/// for every [`MARK_ROW_EVERY`] widths of its height, so that no stretch of it
/// the size of an ordinary page is left without a mark.
pub fn mark_rows(width: f32, height: f32) -> Vec<f32> {
    let rows = (height / (MARK_ROW_EVERY * width.max(1.0))).ceil() as usize;
    let rows = rows.clamp(1, MAX_MARK_ROWS);
    (0..rows)
        .map(|i| height * (i as f32 + 0.5) / rows as f32)
        .collect()
}

/// A mark's rows are at most this many page widths apart. A4 is 1.41 widths
/// tall and US Legal 1.65, so both keep the one row they always had.
const MARK_ROW_EVERY: f32 = 1.7;
/// Each row is drawn in a pass over the document, so there are only so many.
const MAX_MARK_ROWS: usize = 8;

/// The size in points of page `page` as its content sees it, when the page
/// is there and is shown unturned. `None` for a page that is not there, and
/// for one shown turned: its rows would run across it.
pub async fn unturned_shape(
    pdf: bytes::Bytes,
    page: u32,
    timeout: Duration,
) -> ApiResult<Option<(f32, f32)>> {
    let shape = rusticdoc_core::pdfops::blocking(timeout, move |_| {
        let (_, shape) = measure(&pdf, page)?;
        let turned = lopdf::Document::load_mem(&pdf)
            .ok()
            .and_then(|doc| {
                let id = *doc.get_pages().get(&page)?;
                inherited(&doc, id, b"Rotate")?.as_i64().ok()
            })
            .is_some_and(|r| r.rem_euclid(360) != 0);
        Ok(shape.filter(|_| !turned))
    })
    .await?;
    Ok(shape)
}

/// A drawn page, and how many the document has.
#[derive(Debug)]
pub struct Drawn {
    pub png: Vec<u8>,
    pub pages: u32,
}

/// The number of pages, and the size in points of page `page` as shown, with
/// its rotation applied.
fn measure(pdf: &[u8], page: u32) -> rusticdoc_core::Result<(u32, Option<(f32, f32)>)> {
    let doc = lopdf::Document::load_mem(pdf).map_err(|e| Error::Engine {
        engine: "preview",
        message: format!("the rendered PDF cannot be read: {e}"),
    })?;
    let pages = doc.get_pages();
    let count = pages.len() as u32;
    let Some(&id) = pages.get(&page) else {
        return Ok((count, None));
    };
    // The crop box is what pdftoppm draws. A box that cannot be read is an
    // error rather than a guess: the size decides how many pixels are asked for.
    let read_box = |key: &[u8]| -> Option<(f32, f32)> {
        let array = inherited(&doc, id, key)?.as_array().ok()?.clone();
        let n: Vec<f32> = array
            .iter()
            .map(|o| match o {
                Object::Reference(r) => doc.get_object(*r).ok().and_then(|o| o.as_float().ok()),
                other => other.as_float().ok(),
            })
            .collect::<Option<Vec<f32>>>()?;
        (n.len() == 4 && n.iter().all(|v| v.is_finite()))
            .then(|| ((n[2] - n[0]).abs(), (n[3] - n[1]).abs()))
    };
    let unit = inherited(&doc, id, b"UserUnit")
        .and_then(|o| o.as_float().ok())
        .filter(|u| u.is_finite() && *u > 0.0)
        .unwrap_or(1.0);
    let Some((bw, bh)) = read_box(b"CropBox").or_else(|| read_box(b"MediaBox")) else {
        return Err(Error::Engine {
            engine: "preview",
            message: format!("page {page} has no readable page box"),
        });
    };
    let media = (bw * unit, bh * unit);
    if media.0 < 1.0 || media.1 < 1.0 {
        return Err(Error::Engine {
            engine: "preview",
            message: format!("page {page} has an empty page box"),
        });
    }
    let rotate = inherited(&doc, id, b"Rotate")
        .and_then(|o| o.as_i64().ok())
        .unwrap_or(0);
    let (w, h) = if rotate.rem_euclid(180) == 90 {
        (media.1, media.0)
    } else {
        media
    };
    Ok((count, Some((w, h))))
}

/// A page attribute, from the page or the nearest of its parents that has it.
fn inherited(doc: &lopdf::Document, mut id: ObjectId, key: &[u8]) -> Option<Object> {
    // The page tree is a client's; a loop in it must not hang the request.
    for _ in 0..64 {
        let dict = doc.get_dictionary(id).ok()?;
        if let Ok(value) = dict.get(key) {
            return match value {
                Object::Reference(r) => doc.get_object(*r).ok().cloned(),
                other => Some(other.clone()),
            };
        }
        id = dict.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

/// How many pages are drawn at once, across every caller.
const MAX_DRAWINGS: usize = 4;
static DRAWINGS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(MAX_DRAWINGS);

/// Draws page `page` (from 1) of `pdf` as a PNG of `size`, at no more than
/// `max_dpi` when one is given. With `annotations` off, only the page's own
/// content is drawn: what a mark in that content needs, since a viewer draws
/// annotations above it.
pub async fn draw(
    bin: Option<&Path>,
    pdf: bytes::Bytes,
    page: u32,
    size: Size,
    max_dpi: Option<u32>,
    annotations: bool,
    timeout: Duration,
) -> ApiResult<Drawn> {
    let Some(bin) = bin else {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "engine_unavailable",
            "previews need poppler's pdftoppm, which this service does not have; set RUSTICDOC_PDFTOPPM_BIN",
        ));
    };
    let started = std::time::Instant::now();
    let measured = pdf.clone();
    let (pages, shape) =
        rusticdoc_core::pdfops::blocking(timeout, move |_| measure(&measured, page)).await?;
    let Some((width, height)) = shape else {
        return Err(ApiError::bad_request(format!(
            "page {page} was asked for, and the document has {pages}"
        )));
    };
    let (w, h) = size.pixels_within(width, height, max_dpi);
    if w > MAX_SIDE as f32 || h > MAX_SIDE as f32 {
        return Err(ApiError::bad_request(format!(
            "this page would be {} by {} pixels; the limit is {MAX_SIDE} on a side, so ask for a smaller 'width' or 'dpi'",
            w.round(),
            h.round()
        )));
    }

    let dir = tempfile::Builder::new()
        .prefix("rusticdoc-preview-")
        .tempdir()
        .map_err(Error::from)?;
    tokio::fs::write(dir.path().join("in.pdf"), &pdf)
        .await
        .map_err(Error::from)?;
    let mut args = vec![
        "-png".to_string(),
        "-f".into(),
        page.to_string(),
        "-l".into(),
        page.to_string(),
        "-singlefile".into(),
    ];
    // The image's size in pixels is given outright, whatever DPI was asked
    // for, so pdftoppm never draws more than was measured and checked above,
    // even if it reads the page box differently.
    args.extend([
        "-scale-to-x".into(),
        (w.round() as u32).max(1).to_string(),
        "-scale-to-y".into(),
        (h.round() as u32).max(1).to_string(),
    ]);
    if !annotations {
        args.push("-hide-annotations".into());
    }
    args.extend(["in.pdf".into(), "out".into()]);
    // One of the few places a drawing may run in, waited for within the
    // request's time: a caller's requests cost little to send, and each of
    // these is a process with up to [`PDFTOPPM_MEMORY`] of its own. Dropped
    // with the request, as the process is.
    let left = timeout.saturating_sub(started.elapsed());
    let _place = tokio::time::timeout(left, DRAWINGS.acquire())
        .await
        .map_err(|_| Error::Timeout(timeout))?
        .map_err(|e| Error::from(std::io::Error::other(e)))?;
    let left = timeout.saturating_sub(started.elapsed());
    rusticdoc_core::process::run_limited(
        "pdftoppm",
        bin,
        &args,
        dir.path(),
        &[],
        left,
        Some(PDFTOPPM_MEMORY),
    )
    .await?;
    let png = tokio::fs::read(dir.path().join("out.png"))
        .await
        .map_err(|e| {
            ApiError::from(Error::Engine {
                engine: "pdftoppm",
                message: format!("no image came out: {e}"),
            })
        })?;
    Ok(Drawn { png, pages })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_bounded_and_one_at_a_time() {
        assert_eq!(Size::parse(None, None).unwrap(), Size::Width(DEFAULT_WIDTH));
        assert_eq!(Size::parse(Some("640"), None).unwrap(), Size::Width(640));
        assert_eq!(Size::parse(None, Some("150")).unwrap(), Size::Dpi(150));
        for (w, d) in [
            (Some("0"), None),
            (Some("5000"), None),
            (Some("wide"), None),
            (None, Some("1200")),
            (Some("640"), Some("72")),
        ] {
            assert!(Size::parse(w, d).is_err(), "{w:?} {d:?}");
        }
    }

    #[test]
    fn a_ceiling_on_resolution_lowers_only_what_passes_it() {
        // A4 at 800 pixels wide is 97 dpi: under a ceiling of 120, as asked.
        let a4 = (595.0, 842.0);
        assert_eq!(
            Size::Width(800).pixels_within(a4.0, a4.1, Some(120)),
            Size::Width(800).pixels(a4.0, a4.1)
        );
        // A receipt 80 mm wide at 800 pixels is 254 dpi: drawn at 120.
        let receipt = (226.8, 600.0);
        assert_eq!(
            Size::Width(800).pixels_within(receipt.0, receipt.1, Some(120)),
            Size::Dpi(120).pixels(receipt.0, receipt.1)
        );
        assert_eq!(
            Size::Dpi(300).pixels_within(a4.0, a4.1, Some(120)),
            Size::Dpi(120).pixels(a4.0, a4.1)
        );
        assert_eq!(
            Size::Dpi(96).pixels_within(a4.0, a4.1, Some(120)),
            Size::Dpi(96).pixels(a4.0, a4.1)
        );
        // No ceiling, no change.
        assert_eq!(
            Size::Dpi(300).pixels_within(a4.0, a4.1, None),
            Size::Dpi(300).pixels(a4.0, a4.1)
        );
        assert_eq!(parse_max_dpi("120"), Some(120));
        assert_eq!(parse_max_dpi(" 18 "), Some(18));
        for wrong in ["", "17", "301", "1e2", "+96", "96.0", "0120", "dpi"] {
            assert_eq!(parse_max_dpi(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn a_tall_page_has_a_mark_in_every_stretch_of_it() {
        // The shapes people print on keep the one row in the middle.
        for (w, h) in [
            (595.0, 842.0),
            (612.0, 792.0),
            (612.0, 1008.0),
            (842.0, 595.0),
        ] {
            assert_eq!(mark_rows(w, h), vec![h / 2.0], "{w} by {h}");
        }
        // 210 mm by 800 mm: rows no further apart than 1.7 widths.
        let rows = mark_rows(595.0, 2268.0);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows, vec![378.0, 1134.0, 1890.0]);
        // A roll of any length gets no more than the passes allow.
        assert_eq!(mark_rows(227.0, 14_400.0).len(), MAX_MARK_ROWS);
    }

    #[test]
    fn pixels_follow_the_page_shape() {
        let (w, h) = Size::Width(612).pixels(612.0, 792.0);
        assert_eq!((w, h), (612.0, 792.0));
        let (w, h) = Size::Dpi(144).pixels(612.0, 792.0);
        assert_eq!((w, h), (1224.0, 1584.0));
    }
}
