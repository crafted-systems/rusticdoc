//! A copy of one font face under another family name, so a layout engine that
//! finds fonts by name alone can draw a stand-in when a page names a font the
//! service lacks. Every table is copied as it is except `name`, which gets the
//! new family, and `DSIG`, which the change would break. A face inside a
//! collection comes out as a font file of its own.

/// Largest font read. CJK collections, the largest common files, are under this.
pub const MAX_INPUT: usize = 128 * 1024 * 1024;
/// Most tables one face may have. Real fonts have under 40.
const MAX_TABLES: usize = 256;

/// Name IDs that carry the family, replaced by the new one: family (1),
/// typographic family and subfamily (16, 17), and WWS family and subfamily
/// (21, 22). The subfamilies go with them so no record pairs a new family with
/// an old style group.
const FAMILY_IDS: &[u16] = &[1, 16, 17, 21, 22];

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// The sum of a table's big-endian words, as the format defines its checksum.
fn checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// Face `index` of `data`, a TrueType, OpenType or collection file, as a font
/// file whose family is `family`. `None` when the file cannot be read as one,
/// or when `index` is past the faces it holds.
pub fn renamed(data: &[u8], index: u32, family: &str) -> Option<Vec<u8>> {
    if data.len() > MAX_INPUT || family.is_empty() {
        return None;
    }
    let directory = if data.get(..4)? == b"ttcf" {
        let faces = u32_at(data, 8)?;
        if index >= faces {
            return None;
        }
        u32_at(data, 12 + 4 * index as usize)? as usize
    } else if index == 0 {
        0
    } else {
        return None;
    };
    let version = u32_at(data, directory)?;
    if !matches!(&version.to_be_bytes(), [0, 1, 0, 0] | b"OTTO" | b"true") {
        return None;
    }
    let count = u16_at(data, directory + 4)? as usize;
    if count == 0 || count > MAX_TABLES {
        return None;
    }
    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(count);
    let mut name = None;
    // A face's tables do not overlap, so together they fit in the file. A
    // directory that points many entries at the same bytes would otherwise
    // copy far more than the file holds.
    let mut copied = 0usize;
    for i in 0..count {
        let record = directory + 12 + 16 * i;
        let tag: [u8; 4] = data.get(record..record + 4)?.try_into().ok()?;
        let offset = u32_at(data, record + 8)? as usize;
        let length = u32_at(data, record + 12)? as usize;
        let bytes = data.get(offset..offset.checked_add(length)?)?;
        copied = copied.checked_add(length)?;
        if copied > data.len() {
            return None;
        }
        match &tag {
            b"name" => name = Some(bytes),
            b"DSIG" => {}
            _ => tables.push((tag, bytes.to_vec())),
        }
    }
    tables.push((*b"name", renamed_table(name?, family)?));
    Some(assemble(version, tables))
}

/// A `name` table with the family records replaced by one for `family`, in
/// Windows Unicode, US English. Records tied to language tags (format 1) are
/// left out, because the table is written as format 0.
fn renamed_table(table: &[u8], family: &str) -> Option<Vec<u8>> {
    let count = u16_at(table, 2)? as usize;
    let storage = u16_at(table, 4)? as usize;
    // (platform, encoding, language, name ID, string)
    let mut records: Vec<(u16, u16, u16, u16, Vec<u8>)> = Vec::with_capacity(count + 1);
    for i in 0..count {
        let at = 6 + 12 * i;
        let (platform, encoding, language, id) = (
            u16_at(table, at)?,
            u16_at(table, at + 2)?,
            u16_at(table, at + 4)?,
            u16_at(table, at + 6)?,
        );
        if FAMILY_IDS.contains(&id) || language >= 0x8000 {
            continue;
        }
        let length = u16_at(table, at + 8)? as usize;
        let offset = storage + u16_at(table, at + 10)? as usize;
        let Some(string) = table.get(offset..offset + length) else {
            continue;
        };
        records.push((platform, encoding, language, id, string.to_vec()));
    }
    let utf16: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    if utf16.len() > u16::MAX as usize {
        return None;
    }
    records.push((3, 1, 0x0409, 1, utf16));
    records.sort_by_key(|r| (r.0, r.1, r.2, r.3));

    let header = 6 + 12 * records.len();
    let mut out = Vec::with_capacity(header + records.iter().map(|r| r.4.len()).sum::<usize>());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&u16::try_from(records.len()).ok()?.to_be_bytes());
    out.extend_from_slice(&u16::try_from(header).ok()?.to_be_bytes());
    let mut strings = Vec::new();
    for (platform, encoding, language, id, string) in &records {
        for value in [*platform, *encoding, *language, *id] {
            out.extend_from_slice(&value.to_be_bytes());
        }
        out.extend_from_slice(&u16::try_from(string.len()).ok()?.to_be_bytes());
        out.extend_from_slice(&u16::try_from(strings.len()).ok()?.to_be_bytes());
        strings.extend_from_slice(string);
    }
    out.extend_from_slice(&strings);
    Some(out)
}

/// Writes the tables as one font: the directory sorted by tag, each table
/// padded to four bytes with its checksum, and `head`'s checksum adjustment
/// set for the whole file.
fn assemble(version: u32, mut tables: Vec<([u8; 4], Vec<u8>)>) -> Vec<u8> {
    tables.sort_by_key(|(tag, _)| *tag);
    let count = tables.len();
    let selector = (usize::BITS - 1 - count.max(1).leading_zeros()) as u16;
    let range = (1u16 << selector) * 16;
    let mut out = Vec::new();
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(&(count as u16).to_be_bytes());
    out.extend_from_slice(&range.to_be_bytes());
    out.extend_from_slice(&selector.to_be_bytes());
    out.extend_from_slice(&((count as u16) * 16 - range).to_be_bytes());
    let mut offset = 12 + 16 * count;
    let mut head_at = None;
    for (tag, bytes) in &mut tables {
        if tag == b"head" && bytes.len() >= 12 {
            bytes[8..12].fill(0);
            head_at = Some(offset);
        }
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(bytes).to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        offset += bytes.len().next_multiple_of(4);
    }
    for (_, bytes) in &tables {
        out.extend_from_slice(bytes);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    if let Some(at) = head_at {
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[at + 8..at + 12].copy_from_slice(&adjustment.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font with a `head`, a `name` naming `family` in two records, and a `DSIG`.
    fn font(family: &str) -> Vec<u8> {
        let mut head = vec![0u8; 54];
        head[12..16].copy_from_slice(&0x5F0F_3CF5u32.to_be_bytes());
        let utf16: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let style: Vec<u8> = "Bold".encode_utf16().flat_map(u16::to_be_bytes).collect();
        let mut name = Vec::new();
        name.extend_from_slice(&[0, 0, 0, 3, 0, 42]);
        for (id, string, at) in [
            (1u16, &utf16, 0usize),
            (2, &style, utf16.len()),
            (16, &utf16, 0),
        ] {
            for v in [3u16, 1, 0x0409, id, string.len() as u16, at as u16] {
                name.extend_from_slice(&v.to_be_bytes());
            }
        }
        name.extend_from_slice(&utf16);
        name.extend_from_slice(&style);
        assemble(
            0x0001_0000,
            vec![(*b"head", head), (*b"name", name), (*b"DSIG", vec![0; 8])],
        )
    }

    /// Every (name ID, string) in a font's `name` table.
    fn names(font: &[u8]) -> Vec<(u16, String)> {
        let count = u16_at(font, 4).unwrap() as usize;
        let (offset, _) = (0..count)
            .map(|i| 12 + 16 * i)
            .find(|at| &font[*at..*at + 4] == b"name")
            .map(|at| (u32_at(font, at + 8).unwrap() as usize, 0))
            .unwrap();
        let table = &font[offset..];
        let storage = u16_at(table, 4).unwrap() as usize;
        (0..u16_at(table, 2).unwrap() as usize)
            .map(|i| {
                let at = 6 + 12 * i;
                let len = u16_at(table, at + 8).unwrap() as usize;
                let start = storage + u16_at(table, at + 10).unwrap() as usize;
                let units: Vec<u16> = table[start..start + len]
                    .chunks(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect();
                (
                    u16_at(table, at + 6).unwrap(),
                    String::from_utf16(&units).unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn the_family_is_replaced_and_the_rest_kept() {
        let out = renamed(&font("Liberation Serif"), 0, "Times New Roman").unwrap();
        assert_eq!(
            names(&out),
            vec![(1, "Times New Roman".to_string()), (2, "Bold".to_string())]
        );
        // DSIG is dropped; head and name remain, sorted by tag.
        let tags: Vec<&[u8]> = (0..u16_at(&out, 4).unwrap() as usize)
            .map(|i| &out[12 + 16 * i..16 + 16 * i])
            .collect();
        assert_eq!(tags, vec![b"head".as_slice(), b"name"]);
        assert_eq!(checksum(&out), 0xB1B0_AFBA, "the whole-file checksum holds");
        // Names outside Latin come through.
        let out = renamed(&font("Noto Sans CJK SC"), 0, "宋体").unwrap();
        assert_eq!(names(&out)[0], (1, "宋体".to_string()));
    }

    #[test]
    fn a_face_comes_out_of_a_collection() {
        let (a, b) = (font("First"), font("Second"));
        // A collection of two faces, each table directory moved past the header.
        let header = 12 + 8;
        let shift = |face: &[u8], by: usize| -> Vec<u8> {
            let mut face = face.to_vec();
            let count = u16_at(&face, 4).unwrap() as usize;
            for i in 0..count {
                let at = 12 + 16 * i + 8;
                let offset = u32_at(&face, at).unwrap() as usize + by;
                face[at..at + 4].copy_from_slice(&(offset as u32).to_be_bytes());
            }
            face
        };
        let mut ttc = b"ttcf".to_vec();
        ttc.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        ttc.extend_from_slice(&2u32.to_be_bytes());
        ttc.extend_from_slice(&(header as u32).to_be_bytes());
        ttc.extend_from_slice(&((header + a.len()) as u32).to_be_bytes());
        ttc.extend_from_slice(&shift(&a, header));
        ttc.extend_from_slice(&shift(&b, header + a.len()));
        let out = renamed(&ttc, 1, "Alias").unwrap();
        assert_eq!(names(&out), vec![(1, "Alias".into()), (2, "Bold".into())]);
        assert!(renamed(&ttc, 2, "Alias").is_none());
    }

    #[test]
    fn tables_that_alias_the_same_bytes_are_refused() {
        // The name table, then twenty directory entries that all point at it:
        // copied, they would come to many times the file.
        let good = font("A");
        let count = u16_at(&good, 4).unwrap() as usize;
        let name = (0..count)
            .map(|i| 12 + 16 * i)
            .find(|at| &good[*at..*at + 4] == b"name")
            .unwrap();
        let (offset, length) = (
            u32_at(&good, name + 8).unwrap(),
            u32_at(&good, name + 12).unwrap(),
        );
        let entries = 21u16;
        let shift = 16 * (entries as u32 - count as u32);
        let mut out = good[..4].to_vec();
        out.extend_from_slice(&entries.to_be_bytes());
        out.extend_from_slice(&[0; 6]);
        out.extend_from_slice(b"name");
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(offset + shift).to_be_bytes());
        out.extend_from_slice(&length.to_be_bytes());
        for i in 0..entries - 1 {
            out.extend_from_slice(&[b'a', b'a', b'a', b'a' + i as u8]);
            out.extend_from_slice(&[0; 4]);
            out.extend_from_slice(&(offset + shift).to_be_bytes());
            out.extend_from_slice(&length.to_be_bytes());
        }
        out.extend_from_slice(&good[12 + 16 * count..]);
        assert!(renamed(&out, 0, "B").is_none());
        assert!(renamed(&good, 0, "B").is_some(), "a real font still passes");
    }

    #[test]
    fn what_is_not_a_font_is_refused() {
        assert!(renamed(b"<?xml", 0, "A").is_none());
        assert!(
            renamed(&font("A"), 1, "B").is_none(),
            "a lone font has one face"
        );
        let mut cut = font("A");
        cut.truncate(40);
        assert!(renamed(&cut, 0, "B").is_none());
        assert!(renamed(&font("A"), 0, "").is_none());
    }
}
