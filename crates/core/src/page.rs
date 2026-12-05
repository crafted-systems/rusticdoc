//! The paper size and margins a request asks for. Both engines apply them
//! over what the document says: LibreOffice to every page style, Fulgur over
//! the page's `@page` rules.
//!
//! Lengths are kept in hundredths of a millimetre, LibreOffice's own unit,
//! so options stay comparable and hashable.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// The smallest side a page may have: 10 mm.
pub const MIN_SIDE: u32 = 1_000;
/// The largest side a page may have: 2 m, beyond A0.
pub const MAX_SIDE: u32 = 200_000;
/// The largest single margin: 50 cm.
pub const MAX_MARGIN: u32 = 50_000;

/// The paper keywords `paperSize` accepts, those of CSS `@page { size }`.
pub const PAPER_KEYWORDS: [&str; 11] = [
    "A3", "A4", "A5", "B4", "B5", "JIS-B4", "JIS-B5", "Letter", "Legal", "Ledger", "Tabloid",
];

/// A page's width and height, in hundredths of a millimetre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PaperSize {
    pub width: u32,
    pub height: u32,
}

impl PaperSize {
    /// `A4`, `Letter`, ... case-insensitively, one length for a square page,
    /// or a width and a height such as `210mm 297mm`.
    pub fn parse(s: &str) -> Result<Self> {
        let words: Vec<&str> = s.split_whitespace().collect();
        let size = match words.as_slice() {
            [word] => match keyword(word) {
                Some(size) => size,
                None => {
                    let side = length(word).map_err(|_| bad_paper(s))?;
                    Self {
                        width: side,
                        height: side,
                    }
                }
            },
            [w, h] => Self {
                width: length(w).map_err(|_| bad_paper(s))?,
                height: length(h).map_err(|_| bad_paper(s))?,
            },
            _ => return Err(bad_paper(s)),
        };
        for side in [size.width, size.height] {
            if !(MIN_SIDE..=MAX_SIDE).contains(&side) {
                return Err(Error::InvalidRequest(format!(
                    "paperSize '{}' has a side outside 10mm to 2000mm",
                    s.trim()
                )));
            }
        }
        Ok(size)
    }

    /// The size turned so it is wider than tall when `landscape` is set; as
    /// given otherwise.
    pub fn oriented(self, landscape: bool) -> Self {
        if landscape && self.width < self.height {
            Self {
                width: self.height,
                height: self.width,
            }
        } else {
            self
        }
    }

    /// Width and height in PDF points.
    pub fn points(self) -> (f32, f32) {
        (points(self.width), points(self.height))
    }
}

/// Space around a page's content, in hundredths of a millimetre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Margins {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Margins {
    /// One to four lengths, as the CSS `margin` shorthand takes them: all
    /// sides; top and bottom, then left and right; top, left and right, then
    /// bottom; or top, right, bottom and left.
    pub fn parse(s: &str) -> Result<Self> {
        let sides = s
            .split_whitespace()
            .map(length)
            .collect::<Result<Vec<u32>>>()
            .map_err(|_| bad_margin(s))?;
        let margins = match sides.as_slice() {
            [all] => Self {
                top: *all,
                right: *all,
                bottom: *all,
                left: *all,
            },
            [v, h] => Self {
                top: *v,
                right: *h,
                bottom: *v,
                left: *h,
            },
            [t, h, b] => Self {
                top: *t,
                right: *h,
                bottom: *b,
                left: *h,
            },
            [t, r, b, l] => Self {
                top: *t,
                right: *r,
                bottom: *b,
                left: *l,
            },
            _ => return Err(bad_margin(s)),
        };
        if [margins.top, margins.right, margins.bottom, margins.left]
            .iter()
            .any(|side| *side > MAX_MARGIN)
        {
            return Err(Error::InvalidRequest(format!(
                "margin '{}' has a side over 500mm",
                s.trim()
            )));
        }
        Ok(margins)
    }

    /// Rejects margins that leave no room for content on `paper`.
    pub fn check_fit(&self, paper: PaperSize) -> Result<()> {
        if self.left + self.right >= paper.width || self.top + self.bottom >= paper.height {
            return Err(Error::InvalidRequest(format!(
                "the margins leave no room on a {}mm by {}mm page",
                mm(paper.width),
                mm(paper.height)
            )));
        }
        Ok(())
    }

    /// Top, right, bottom and left in PDF points.
    pub fn points(&self) -> [f32; 4] {
        [self.top, self.right, self.bottom, self.left].map(points)
    }
}

/// A4, the size a page gets when neither the request nor the page names one.
pub const A4: PaperSize = PaperSize {
    width: 21_000,
    height: 29_700,
};

fn keyword(word: &str) -> Option<PaperSize> {
    let (width, height) = match word.replace('_', "-").to_ascii_uppercase().as_str() {
        "A3" => (29_700, 42_000),
        "A4" => (21_000, 29_700),
        "A5" => (14_800, 21_000),
        "B4" => (25_000, 35_300),
        "B5" => (17_600, 25_000),
        "JIS-B4" => (25_700, 36_400),
        "JIS-B5" => (18_200, 25_700),
        "LETTER" => (21_590, 27_940),
        "LEGAL" => (21_590, 35_560),
        "LEDGER" | "TABLOID" => (27_940, 43_180),
        _ => return None,
    };
    Some(PaperSize { width, height })
}

/// A length such as `20mm`, `2.5cm`, `1in`, `72pt` or `96px`, in hundredths of
/// a millimetre. A bare `0` needs no unit.
fn length(s: &str) -> Result<u32> {
    let s = s.trim().to_ascii_lowercase();
    let split = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let (number, unit) = s.split_at(split);
    let value: f64 = number
        .parse()
        .map_err(|_| Error::InvalidRequest(format!("'{s}' is not a length")))?;
    let per_unit = match unit {
        "mm" => 100.0,
        "cm" => 1_000.0,
        "in" => 2_540.0,
        "pt" => 2_540.0 / 72.0,
        "px" => 2_540.0 / 96.0,
        "" if value == 0.0 => 0.0,
        _ => return Err(Error::InvalidRequest(format!("'{s}' is not a length"))),
    };
    let hundredths = value * per_unit;
    if !hundredths.is_finite() || hundredths < 0.0 || hundredths > f64::from(MAX_SIDE) {
        return Err(Error::InvalidRequest(format!("'{s}' is out of range")));
    }
    Ok(hundredths.round() as u32)
}

fn points(hundredths: u32) -> f32 {
    hundredths as f32 * 72.0 / 2_540.0
}

/// Hundredths of a millimetre as millimetres, for messages.
fn mm(hundredths: u32) -> String {
    let mm = f64::from(hundredths) / 100.0;
    format!("{}", (mm * 10.0).round() / 10.0)
}

fn bad_paper(s: &str) -> Error {
    Error::InvalidRequest(format!(
        "paperSize '{}' is not a paper size; use one of {} or a width and height such as '210mm 297mm'",
        s.trim(),
        PAPER_KEYWORDS.join(", ")
    ))
}

fn bad_margin(s: &str) -> Error {
    Error::InvalidRequest(format!(
        "margin '{}' is not one to four lengths such as '20mm' or '1in 0.75in'",
        s.trim()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_and_lengths_become_paper() {
        assert_eq!(PaperSize::parse("a4").unwrap(), A4);
        assert_eq!(
            PaperSize::parse(" Letter ").unwrap(),
            PaperSize {
                width: 21_590,
                height: 27_940
            }
        );
        assert_eq!(
            PaperSize::parse("jis_b5").unwrap(),
            PaperSize::parse("JIS-B5").unwrap()
        );
        assert_eq!(PaperSize::parse("210mm 29.7cm").unwrap(), A4);
        assert_eq!(
            PaperSize::parse("8.5in 11in").unwrap(),
            PaperSize::parse("letter").unwrap()
        );
        assert_eq!(
            PaperSize::parse("100mm").unwrap(),
            PaperSize {
                width: 10_000,
                height: 10_000
            }
        );
        let (w, h) = PaperSize::parse("612pt 792pt").unwrap().points();
        assert!(
            (w - 612.0).abs() < 0.05 && (h - 792.0).abs() < 0.05,
            "{w} {h}"
        );
    }

    #[test]
    fn bad_paper_is_a_client_error() {
        for bad in [
            "",
            "A6",
            "210 297",
            "210mm 297mm 1mm",
            "5mm 5mm",
            "3m 1m",
            "-210mm 297mm",
            "NaNmm 1mm",
            "1e9mm 1mm",
        ] {
            let err = PaperSize::parse(bad).unwrap_err();
            assert!(err.is_client_error(), "{bad}: {err}");
        }
    }

    #[test]
    fn landscape_turns_only_a_tall_page() {
        let wide = A4.oriented(true);
        assert_eq!((wide.width, wide.height), (29_700, 21_000));
        assert_eq!(wide.oriented(true), wide);
        assert_eq!(wide.oriented(false), wide);
        assert_eq!(A4.oriented(false), A4);
    }

    #[test]
    fn margins_follow_the_css_shorthand() {
        let m = |s| Margins::parse(s).unwrap();
        assert_eq!(
            m("20mm"),
            Margins {
                top: 2_000,
                right: 2_000,
                bottom: 2_000,
                left: 2_000
            }
        );
        assert_eq!(
            m("1in 0.5in"),
            Margins {
                top: 2_540,
                right: 1_270,
                bottom: 2_540,
                left: 1_270
            }
        );
        assert_eq!(
            m("1cm 2cm 3cm"),
            Margins {
                top: 1_000,
                right: 2_000,
                bottom: 3_000,
                left: 2_000
            }
        );
        assert_eq!(
            m("0 1mm 2mm 3mm"),
            Margins {
                top: 0,
                right: 100,
                bottom: 200,
                left: 300
            }
        );
        for bad in ["", "1mm 2mm 3mm 4mm 5mm", "10", "1mm auto", "60cm"] {
            assert!(Margins::parse(bad).unwrap_err().is_client_error(), "{bad}");
        }
    }

    #[test]
    fn margins_must_leave_room() {
        let paper = PaperSize::parse("100mm 100mm").unwrap();
        Margins::parse("49mm").unwrap().check_fit(paper).unwrap();
        let err = Margins::parse("50mm")
            .unwrap()
            .check_fit(paper)
            .unwrap_err();
        assert!(err.to_string().contains("100mm by 100mm"), "{err}");
        assert!(
            Margins::parse("0 0 60mm 0")
                .unwrap()
                .check_fit(paper)
                .is_ok()
        );
    }
}
