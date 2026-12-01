//! Libraries that come with requests: a ZIP of images and stylesheets, or of
//! fonts, for one request, unpacked to a directory the render workers and
//! LibreOffice read.
//!
//! A library stays after its request, so that a later request from the same scope
//! can name it by its hash, as with templates. Asset libraries share one budget of
//! disk, and font libraries another. Room is made by removing the libraries
//! nothing uses, the one used longest ago first; a library in use is never
//! removed, and when only those are left a new one is refused.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusticdoc_template::assets::{MAX_NAME_BYTES, SentAssets, copy_name};

use crate::assets;
use crate::error::Error;
use crate::fonts::LibraryFont;
use crate::job::Document;
use crate::pdfops::Deadline;

/// Most libraries of one kind kept. Small ones take little room and an entry
/// each here.
const MAX_LIBRARIES: usize = 1_000;
/// What a file takes on disk is a multiple of this.
const BLOCK: u64 = 4096;
/// Most fonts one font library may hold.
pub const MAX_LIBRARY_FONTS: usize = 200;

/// Why a library was not unpacked.
#[derive(Debug)]
pub enum LibraryError {
    /// Every byte of the budget is held by libraries in use.
    Full,
    Failed(Error),
}

impl From<Error> for LibraryError {
    fn from(e: Error) -> Self {
        Self::Failed(e)
    }
}

impl From<std::io::Error> for LibraryError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed(e.into())
    }
}

/// The bytes the libraries of one kind hold between them.
#[derive(Debug)]
struct Space {
    max: u64,
    used: Mutex<u64>,
}

/// One unpacked library, and what was read from it. Dropping the last handle
/// removes it and gives its room back.
#[derive(Debug)]
struct Unpacked<M> {
    dir: Option<tempfile::TempDir>,
    bytes: u64,
    space: Arc<Space>,
    hash: String,
    meta: M,
}

impl<M> Unpacked<M> {
    fn path(&self) -> &Path {
        self.dir.as_ref().expect("there until drop").path()
    }
}

impl<M> Drop for Unpacked<M> {
    fn drop(&mut self) {
        // Off the disk before its room is anyone else's.
        drop(self.dir.take());
        *lock(&self.space.used) -= self.bytes;
    }
}

/// By scope and hash, the one used longest ago first.
type Held<M> = Vec<(String, Arc<Unpacked<M>>)>;

/// The libraries of one kind, under one budget.
#[derive(Debug)]
struct Shelf<M> {
    space: Arc<Space>,
    held: Arc<Mutex<Held<M>>>,
    /// What one is called in messages: `asset library` or `font library`.
    what: &'static str,
    /// How each one's directory starts.
    prefix: &'static str,
}

impl<M> Clone for Shelf<M> {
    fn clone(&self) -> Self {
        Self {
            space: self.space.clone(),
            held: self.held.clone(),
            what: self.what,
            prefix: self.prefix,
        }
    }
}

/// A library being unpacked: each file written takes its room first.
struct Filling<'a, M> {
    shelf: &'a Shelf<M>,
    unpacked: &'a mut Unpacked<M>,
}

impl<M: Default> Filling<'_, M> {
    /// Writes `bytes` as `name` in the library, once the budget has room.
    fn write(&mut self, name: &str, bytes: &[u8]) -> std::result::Result<PathBuf, LibraryError> {
        let room = (bytes.len() as u64).next_multiple_of(BLOCK) + MAX_NAME_BYTES as u64;
        self.shelf.charge(self.unpacked, room)?;
        let path = self.unpacked.path().join(name);
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn key(scope: &str, hash: &str) -> String {
    format!("{scope}/{hash}")
}

impl<M: Default> Shelf<M> {
    fn new(max: u64, what: &'static str, prefix: &'static str) -> Self {
        Self {
            space: Arc::new(Space {
                max,
                used: Mutex::new(0),
            }),
            held: Arc::default(),
            what,
            prefix,
        }
    }

    fn recall(&self, scope: &str, hash: &str) -> Option<Arc<Unpacked<M>>> {
        let key = key(scope, &hash.trim().to_ascii_lowercase());
        let mut held = lock(&self.held);
        let at = held.iter().position(|(k, _)| *k == key)?;
        let entry = held.remove(at);
        // What cleans a temp directory may have been here.
        if !entry.1.path().is_dir() {
            return None;
        }
        let library = entry.1.clone();
        held.push(entry);
        Some(library)
    }

    /// Unpacks the ZIP in `zip` with `fill`, which writes its files through the
    /// [`Filling`] it is given, and keeps it for `scope` to recall.
    fn add(
        &self,
        scope: &str,
        zip: &Document,
        fill: impl FnOnce(&mut Filling<'_, M>) -> std::result::Result<M, LibraryError>,
    ) -> std::result::Result<Arc<Unpacked<M>>, LibraryError> {
        if !zip.bytes.starts_with(b"PK") {
            return Err(Error::InvalidRequest(format!(
                "the {} '{}' is not a ZIP",
                self.what, zip.name
            ))
            .into());
        }
        let hash = crate::template::template_hash(&zip.bytes);
        if let Some(library) = self.recall(scope, &hash) {
            return Ok(library);
        }
        let mut unpacked = Unpacked {
            dir: Some(tempfile::Builder::new().prefix(self.prefix).tempdir()?),
            bytes: 0,
            space: self.space.clone(),
            hash: hash.clone(),
            meta: M::default(),
        };
        // A directory grows with the names in it.
        self.charge(&mut unpacked, BLOCK)?;
        unpacked.meta = fill(&mut Filling {
            shelf: self,
            unpacked: &mut unpacked,
        })?;

        let key = key(scope, &hash);
        let library = Arc::new(unpacked);
        // Dropped after the lock: removing a directory takes a while.
        let mut gone = Vec::new();
        let mut held = lock(&self.held);
        if let Some((_, first)) = held.iter().find(|(k, _)| *k == key) {
            // Another request unpacked the same one meanwhile.
            gone.push(library);
            let first = first.clone();
            drop(held);
            return Ok(first);
        }
        while held.len() >= MAX_LIBRARIES {
            gone.push(held.remove(0).1);
        }
        held.push((key, library.clone()));
        drop(held);
        Ok(library)
    }

    /// Takes `bytes` of the budget for `library`, removing libraries nothing uses
    /// until there is room.
    fn charge(
        &self,
        library: &mut Unpacked<M>,
        bytes: u64,
    ) -> std::result::Result<(), LibraryError> {
        if library.bytes + bytes > self.space.max {
            return Err(Error::InvalidRequest(format!(
                "the {} takes more than the {} bytes of disk this service gives them",
                self.what, self.space.max
            ))
            .into());
        }
        loop {
            {
                let mut used = lock(&self.space.used);
                if *used + bytes <= self.space.max {
                    *used += bytes;
                    library.bytes += bytes;
                    return Ok(());
                }
            }
            let idle = {
                let mut held = lock(&self.held);
                // One handle is the one here. `recall` takes another under the lock.
                let at = held.iter().position(|(_, l)| Arc::strong_count(l) == 1);
                at.map(|at| held.remove(at).1)
            };
            match idle {
                Some(idle) => drop(idle),
                None => return Err(LibraryError::Full),
            }
        }
    }

    fn bytes(&self) -> u64 {
        *lock(&self.space.used)
    }
}

/// The asset libraries this service holds. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Libraries {
    shelf: Shelf<()>,
}

fn sent(library: Arc<Unpacked<()>>) -> SentAssets {
    SentAssets::new(library.path().to_path_buf(), library)
}

impl Libraries {
    /// Holds at most `max` bytes on disk, the libraries in use included.
    pub fn new(max: u64) -> Self {
        Self {
            shelf: Shelf::new(max, "asset library", "rusticdoc-library-"),
        }
    }

    /// The library this `scope` sent with the hex SHA-256 `hash`, if it is still
    /// here. A scope is `key` or `public`, as for templates.
    pub fn recall(&self, scope: &str, hash: &str) -> Option<SentAssets> {
        self.shelf.recall(scope, hash).map(sent)
    }

    /// Unpacks the ZIP in `zip`, under the rules of an upload, and keeps it for
    /// `scope` to recall. Blocks: it reads the archive and writes files.
    pub fn add(
        &self,
        scope: &str,
        zip: &Document,
        deadline: &Deadline,
    ) -> std::result::Result<SentAssets, LibraryError> {
        let library = self.shelf.add(scope, zip, |filling| {
            assets::each_in_zip(zip, |asset| {
                deadline.check()?;
                filling.write(&copy_name(&asset.name), &asset.bytes)?;
                Ok::<_, LibraryError>(())
            })?;
            Ok(())
        })?;
        Ok(sent(library))
    }

    /// The bytes of disk the libraries hold.
    pub fn bytes(&self) -> u64 {
        self.shelf.bytes()
    }
}

/// The fonts a request brought, unpacked. While a handle lives, its files stay.
/// Cheap to clone.
#[derive(Clone)]
pub struct SentFonts {
    library: Arc<Unpacked<Vec<LibraryFont>>>,
}

impl SentFonts {
    /// The hex SHA-256 of the ZIP the fonts came in.
    pub fn hash(&self) -> &str {
        &self.library.hash
    }

    /// The directory that holds the font files, and nothing else.
    pub fn dir(&self) -> &Path {
        self.library.path()
    }

    /// Each font, with the faces it holds.
    pub fn fonts(&self) -> &[LibraryFont] {
        &self.library.meta
    }
}

impl std::fmt::Debug for SentFonts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SentFonts").field(&self.dir()).finish()
    }
}

impl PartialEq for SentFonts {
    fn eq(&self, other: &Self) -> bool {
        self.dir() == other.dir()
    }
}

impl Eq for SentFonts {}

/// The font libraries this service holds. Cheap to clone.
#[derive(Debug, Clone)]
pub struct FontLibraries {
    shelf: Shelf<Vec<LibraryFont>>,
}

impl FontLibraries {
    /// Holds at most `max` bytes on disk, the libraries in use included.
    pub fn new(max: u64) -> Self {
        Self {
            shelf: Shelf::new(max, "font library", "rusticdoc-font-library-"),
        }
    }

    /// The font library this `scope` sent with the hex SHA-256 `hash`, if it is
    /// still here.
    pub fn recall(&self, scope: &str, hash: &str) -> Option<SentFonts> {
        let library = self.shelf.recall(scope, hash)?;
        Some(SentFonts { library })
    }

    /// Unpacks the ZIP of fonts in `zip`, under the rules of an upload to
    /// `/v1/fonts`, and keeps it for `scope` to recall. At most
    /// [`MAX_LIBRARY_FONTS`] fonts. Files are named by their content, never by
    /// the archive. Blocks: it reads the archive and writes files.
    pub fn add(
        &self,
        scope: &str,
        zip: &Document,
        deadline: &Deadline,
    ) -> std::result::Result<SentFonts, LibraryError> {
        let library = self.shelf.add(scope, zip, |filling| {
            let mut fonts = Vec::new();
            crate::fonts::each_font_in_zip(zip, |font| {
                deadline.check()?;
                if fonts.len() >= MAX_LIBRARY_FONTS {
                    return Err(Error::InvalidRequest(format!(
                        "the font library holds more than {MAX_LIBRARY_FONTS} fonts"
                    ))
                    .into());
                }
                let ext = match font.file.rsplit('.').next() {
                    Some(ext) if ext.eq_ignore_ascii_case("otf") => "otf",
                    Some(ext) if ext.eq_ignore_ascii_case("ttc") => "ttc",
                    _ => "ttf",
                };
                let path = filling.write(&format!("{}.{ext}", font.id), &font.bytes)?;
                fonts.push(LibraryFont {
                    path,
                    faces: font.faces,
                });
                Ok::<_, LibraryError>(())
            })?;
            Ok(fonts)
        })?;
        Ok(SentFonts { library })
    }

    /// The bytes of disk the font libraries hold.
    pub fn bytes(&self) -> u64 {
        self.shelf.bytes()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::time::Duration;

    use rusticdoc_template::assets::AssetDirs;

    use super::*;

    fn zip_of(entries: &[(&str, &[u8])]) -> Document {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(content).unwrap();
        }
        Document::new("library.zip", zip.finish().unwrap().into_inner())
    }

    fn add(
        libraries: &Libraries,
        scope: &str,
        zip: &Document,
    ) -> std::result::Result<SentAssets, LibraryError> {
        libraries.add(scope, zip, &Deadline::new(Duration::from_secs(30)))
    }

    fn read(library: &SentAssets, name: &str) -> Option<Vec<u8>> {
        let dirs = AssetDirs {
            sent: Some(library.clone()),
            ..AssetDirs::default()
        };
        dirs.read(name).unwrap()
    }

    fn path(library: &SentAssets) -> std::path::PathBuf {
        serde_json::from_value(serde_json::to_value(library).unwrap()).unwrap()
    }

    #[test]
    fn a_library_is_read_by_name_and_recalled_by_hash_in_its_scope() {
        let libraries = Libraries::new(1024 * 1024);
        let zip = zip_of(&[
            ("brand/a.css", b"p { color: red }"),
            ("LICENSE.txt", b"terms"),
        ]);
        let hash = crate::template::template_hash(&zip.bytes);
        assert!(libraries.recall("key", &hash).is_none());
        let library = add(&libraries, "key", &zip).unwrap();
        assert_eq!(read(&library, "brand/a.css").unwrap(), b"p { color: red }");
        assert!(read(&library, "LICENSE.txt").is_none());
        assert!(read(&library, "a.css").is_none());
        let recalled = libraries.recall("key", &hash.to_uppercase()).unwrap();
        assert_eq!(recalled, library);
        assert!(libraries.recall("public", &hash).is_none());
        // Sent again, it is the same copy.
        assert_eq!(add(&libraries, "key", &zip).unwrap(), library);
        assert_ne!(add(&libraries, "public", &zip).unwrap(), library);
        // Removed behind its back, it is a miss, and is unpacked again.
        std::fs::remove_dir_all(path(&library)).unwrap();
        assert!(libraries.recall("key", &hash).is_none());
        let again = add(&libraries, "key", &zip).unwrap();
        assert!(read(&again, "brand/a.css").is_some());
    }

    #[test]
    fn room_is_made_from_what_nothing_uses_and_never_from_what_something_does() {
        let room = 3 * (2 * BLOCK + MAX_NAME_BYTES as u64);
        let libraries = Libraries::new(room);
        let zips: Vec<Document> = (0..5)
            .map(|i| zip_of(&[("a.css", format!("p {{ margin: {i}px }}").as_bytes())]))
            .collect();
        let hash = |i: usize| crate::template::template_hash(&zips[i].bytes);
        let held = |i: usize| libraries.recall("key", &hash(i)).is_some();

        let first = add(&libraries, "key", &zips[0]).unwrap();
        drop(add(&libraries, "key", &zips[1]).unwrap());
        drop(add(&libraries, "key", &zips[2]).unwrap());
        assert_eq!(libraries.bytes(), room);
        // Used again, so the third is now the one used longest ago.
        assert!(held(1));
        let fourth = add(&libraries, "key", &zips[3]).unwrap();
        assert!(held(0) && held(1) && !held(2) && held(3));
        assert_eq!(libraries.bytes(), room);

        let second = libraries.recall("key", &hash(1)).unwrap();
        assert!(matches!(
            add(&libraries, "key", &zips[4]),
            Err(LibraryError::Full)
        ));
        assert_eq!(libraries.bytes(), room, "a refused library holds nothing");
        for library in [&first, &second, &fourth] {
            assert!(read(library, "a.css").is_some());
        }
        drop(second);
        assert!(add(&libraries, "key", &zips[4]).is_ok());
    }

    #[test]
    fn a_library_past_the_budget_or_not_one_is_refused_and_leaves_nothing() {
        let libraries = Libraries::new(64 * 1024);
        let big = zip_of(&[("a.css", b"p {}"), ("big.css", &vec![b' '; 128 * 1024])]);
        for (zip, why) in [
            (&big, "bytes of disk"),
            (&Document::new("logo.svg", &b"<svg/>"[..]), "not a ZIP"),
            (&zip_of(&[("../a.css", b"")]), "not an asset name"),
            (&zip_of(&[("a.css", b""), ("a.png", b"p {}")]), "extension"),
            (&zip_of(&[("notes.txt", b"")]), "no images"),
        ] {
            match add(&libraries, "key", zip) {
                Err(LibraryError::Failed(Error::InvalidRequest(m))) => {
                    assert!(m.contains(why), "{m}");
                }
                other => panic!("{why}: {other:?}"),
            }
            assert_eq!(libraries.bytes(), 0);
        }
        let late = libraries.add(
            "key",
            &zip_of(&[("a.css", b"")]),
            &Deadline::new(Duration::ZERO),
        );
        assert!(matches!(late, Err(LibraryError::Failed(Error::Timeout(_)))));
        assert_eq!(libraries.bytes(), 0);
    }

    #[test]
    fn a_library_leaves_the_disk_with_its_last_reader() {
        let libraries = Libraries::new(1024 * 1024);
        let library = add(&libraries, "key", &zip_of(&[("a.css", b"")])).unwrap();
        let path = path(&library);
        drop(libraries);
        assert!(path.is_dir());
        drop(library);
        assert!(!path.exists());
    }

    /// The smallest font the parsers accept: an sfnt with the tables they
    /// require and a name table giving it `family`.
    pub(crate) fn minimal_font(family: &str) -> Vec<u8> {
        let be16 = |v: u16| v.to_be_bytes().to_vec();
        let be32 = |v: u32| v.to_be_bytes().to_vec();
        let mut head = Vec::new();
        head.extend(be32(0x0001_0000));
        head.extend(be32(0x0001_0000));
        head.extend(be32(0));
        head.extend(be32(0x5F0F_3CF5));
        head.extend(be16(0));
        head.extend(be16(1000));
        head.extend([0u8; 16]);
        head.extend([0u8; 8]);
        head.extend(be16(0));
        head.extend(be16(8));
        head.extend(be16(2));
        head.extend(be16(0));
        head.extend(be16(0));
        let mut hhea = Vec::new();
        hhea.extend(be32(0x0001_0000));
        hhea.extend(be16(800));
        hhea.extend(be16(0xFF38));
        hhea.extend([0u8; 26]);
        hhea.extend(be16(1));
        let mut maxp = Vec::new();
        maxp.extend(be32(0x0000_5000));
        maxp.extend(be16(1));
        let hmtx = [be16(500), be16(0)].concat();
        let encoded: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let mut name = Vec::new();
        name.extend(be16(0));
        name.extend(be16(2));
        name.extend(be16(6 + 2 * 12));
        for id in [1, 6] {
            name.extend(be16(3));
            name.extend(be16(1));
            name.extend(be16(0x0409));
            name.extend(be16(id));
            name.extend(be16(encoded.len() as u16));
            name.extend(be16(0));
        }
        name.extend(encoded);
        let tables: [(&[u8; 4], Vec<u8>); 5] = [
            (b"head", head),
            (b"hhea", hhea),
            (b"hmtx", hmtx),
            (b"maxp", maxp),
            (b"name", name),
        ];
        let mut font = Vec::new();
        font.extend(be32(0x0001_0000));
        font.extend(be16(tables.len() as u16));
        font.extend([0u8; 6]);
        let mut offset = 12 + 16 * tables.len() as u32;
        for (tag, data) in &tables {
            font.extend_from_slice(*tag);
            font.extend(be32(0));
            font.extend(be32(offset));
            font.extend(be32(data.len() as u32));
            offset += (data.len() as u32).div_ceil(4) * 4;
        }
        for (_, data) in &tables {
            font.extend_from_slice(data);
            font.resize(font.len().div_ceil(4) * 4, 0);
        }
        font
    }

    fn add_fonts(
        libraries: &FontLibraries,
        scope: &str,
        zip: &Document,
    ) -> std::result::Result<SentFonts, LibraryError> {
        libraries.add(scope, zip, &Deadline::new(Duration::from_secs(30)))
    }

    fn families(library: &SentFonts) -> Vec<String> {
        let mut names: Vec<String> = library
            .fonts()
            .iter()
            .flat_map(|f| f.faces.iter().map(|face| face.family.clone()))
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_font_library_holds_its_fonts_under_names_of_its_own_and_is_recalled_by_hash() {
        let libraries = FontLibraries::new(1024 * 1024);
        let brand = minimal_font("Brand Sans");
        let zip = zip_of(&[
            ("fonts/Brand Sans.TTF", &brand),
            ("../../Brand Serif.otf", &minimal_font("Brand Serif")),
            ("copy/brand.ttf", &brand),
            ("OFL.txt", b"licence"),
            ("web/brand.woff2", b"wOF2"),
        ]);
        let hash = crate::template::template_hash(&zip.bytes);
        assert!(libraries.recall("key", &hash).is_none());
        let library = add_fonts(&libraries, "key", &zip).unwrap();
        assert_eq!(library.hash(), hash);
        assert_eq!(families(&library), ["Brand Sans", "Brand Serif"]);
        let mut files: Vec<String> = std::fs::read_dir(library.dir())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert_eq!(files.len(), 2, "{files:?}");
        let id = crate::template::template_hash(&brand);
        assert!(files.contains(&format!("{id}.ttf")), "{files:?}");
        assert!(files.iter().any(|f| f.ends_with(".otf")), "{files:?}");
        for font in library.fonts() {
            assert!(font.path.starts_with(library.dir()));
        }
        assert_eq!(
            libraries.recall("key", &hash.to_uppercase()).unwrap(),
            library
        );
        assert!(libraries.recall("public", &hash).is_none());
        assert_eq!(add_fonts(&libraries, "key", &zip).unwrap(), library);
        // Asset and font libraries are kept apart.
        assert!(Libraries::new(1024 * 1024).recall("key", &hash).is_none());
    }

    #[test]
    fn a_font_library_that_is_not_one_or_holds_too_much_is_refused_and_leaves_nothing() {
        let libraries = FontLibraries::new(64 * 1024);
        let font = minimal_font("Brand Sans");
        let many: Vec<(String, Vec<u8>)> = (0..=MAX_LIBRARY_FONTS)
            .map(|i| (format!("f{i}.ttf"), minimal_font(&format!("Brand {i}"))))
            .collect();
        let many: Vec<(&str, &[u8])> = many
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        let roomy = FontLibraries::new(64 * 1024 * 1024);
        match add_fonts(&roomy, "key", &zip_of(&many)) {
            Err(LibraryError::Failed(Error::InvalidRequest(m))) => {
                assert!(m.contains("more than 200 fonts"), "{m}");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(roomy.bytes(), 0);
        let big = [font.clone(), vec![0; 128 * 1024]].concat();
        for (zip, why) in [
            (&Document::new("brand.ttf", font.clone()), "not a ZIP"),
            (
                &zip_of(&[("a.ttf", &font), ("b.ttf", b"not a font")]),
                "not a font that can be read",
            ),
            (
                &zip_of(&[("OFL.txt", b"licence"), ("a.woff2", b"wOF2")]),
                "no TTF, OTF or TTC",
            ),
            (&zip_of(&[("big.ttf", &big)]), "bytes of disk"),
        ] {
            match add_fonts(&libraries, "key", zip) {
                Err(LibraryError::Failed(Error::InvalidRequest(m))) => {
                    assert!(m.contains(why), "{why}: {m}");
                }
                other => panic!("{why}: {other:?}"),
            }
            assert_eq!(libraries.bytes(), 0);
        }
    }

    #[test]
    fn font_libraries_make_room_from_what_nothing_uses() {
        let font = |i: usize| minimal_font(&format!("Brand {i}"));
        let room = 3 * (2 * BLOCK + MAX_NAME_BYTES as u64);
        let libraries = FontLibraries::new(room);
        let zips: Vec<Document> = (0..4).map(|i| zip_of(&[("a.ttf", &font(i))])).collect();
        let hash = |i: usize| crate::template::template_hash(&zips[i].bytes);
        let first = add_fonts(&libraries, "key", &zips[0]).unwrap();
        drop(add_fonts(&libraries, "key", &zips[1]).unwrap());
        drop(add_fonts(&libraries, "key", &zips[2]).unwrap());
        assert_eq!(libraries.bytes(), room);
        let path = first.dir().to_path_buf();
        drop(add_fonts(&libraries, "key", &zips[3]).unwrap());
        // The first is in use, so the second, used longest ago of the rest, went.
        assert!(libraries.recall("key", &hash(0)).is_some());
        assert!(libraries.recall("key", &hash(1)).is_none());
        assert!(libraries.recall("key", &hash(3)).is_some());
        assert!(path.is_dir());
    }
}
