//! A face the catalogue knows: its names, what it is, where its bytes come from and the class its family says it is.

use std::sync::OnceLock;

use skrifa::Font;

use crate::HANDWRITING_FAMILY;
use crate::face::{Face, FontBytes, contained};
use crate::standin::{GenericClass, class_of_name, key};

#[cfg(not(target_arch = "wasm32"))]
use super::FileRead;
use super::{Budgets, Coverage, Info, Origin, Source};
#[cfg(not(target_arch = "wasm32"))]
use super::{MAX_TABLES, partial_font};

/// The family names of the last-resort faces a system keeps, which draw a box for every character no other face has: macOS names its
/// face `.LastResort`, and older versions of it named the face `LastResort`. The boxes are inked outlines, so a search for a face that
/// draws a missing character would take one as if it had the character; such a face is never looked at for a fallback.
const SYSTEM_LAST_RESORT_FAMILIES: [&str; 2] = [".LastResort", "LastResort"];

/// The largest `cmap` table read for one face.
#[cfg(not(target_arch = "wasm32"))]
const MAX_CMAP_TABLE: u32 = 8 << 20;

/// What asking an entry which characters it maps gave.
pub(crate) enum Cov<'a> {
    Known(&'a Coverage),
    /// The face's `cmap` can't be read: it covers nothing. Decided once.
    Unreadable,
    /// The database has read as many `cmap` bytes as it may. Not decided. (Only a file has `cmap` bytes to read.)
    OverBudget,
}

pub(crate) struct Entry {
    pub keys: Vec<String>,
    pub info: Info,
    pub origin: Origin,
    pub source: Source,
    /// The class the family's name says it is, if it says.
    pub class: Option<GenericClass>,
    /// A face of the handwriting family, wherever it came from (built in, installed on the machine, handed in at run time): a search for
    /// a face that has some letter looks at it after every other face, so that no label another face can draw shows a handwritten letter.
    pub last_resort: bool,
    face: OnceLock<Option<Face>>,
    coverage: OnceLock<Option<Coverage>>,
}

#[cfg(not(target_arch = "wasm32"))]
enum CmapRead {
    Table(Vec<u8>),
    /// No `cmap` in the face's directory, or one too big or past the end of the file.
    Missing,
    OverBudget,
}

impl Entry {
    pub fn new(info: Info, origin: Origin, source: Source) -> Entry {
        let mut keys = vec![key(&info.family)];
        keys.extend(info.legacy.as_deref().map(key));
        keys.retain(|k| !k.is_empty());
        keys.dedup();
        let class = keys.first().and_then(|k| class_of_name(k));
        let last_resort = keys.contains(&key(HANDWRITING_FAMILY));
        Entry { keys, info, origin, source, class, last_resort, face: OnceLock::new(), coverage: OnceLock::new() }
    }

    /// The face, parsed the first time it is asked for. `None` if the bytes can't be read or don't parse, which is decided once, or
    /// if the database already holds [`MAX_HELD_BYTES`](crate::catalog::budgets::MAX_HELD_BYTES) of files, which is not.
    #[cfg_attr(target_arch = "wasm32", expect(unused_variables, reason = "there are no files to read on wasm32, so the byte budgets are unused"))]
    pub fn face(&self, budgets: &Budgets) -> Option<&Face> {
        if let Some(f) = self.face.get() {
            return f.as_ref();
        }
        let (bytes, index) = match &self.source {
            Source::Static { bytes, index } => (FontBytes::Static(bytes), *index),
            Source::Shared { bytes, index } => (FontBytes::Shared(bytes.clone()), *index),
            #[cfg(not(target_arch = "wasm32"))]
            Source::File { file, index, .. } => match file.bytes(budgets) {
                FileRead::Bytes(b) => (FontBytes::Shared(b), *index),
                FileRead::Failed => return self.face.get_or_init(|| None).as_ref(),
                FileRead::OverBudget => return None,
            },
        };
        self.face
            .get_or_init(|| {
                let face = Face::new(bytes, index);
                if face.is_none() {
                    log::warn!("font face {} {} could not be read and is skipped", self.info.family, self.info.style);
                }
                face
            })
            .as_ref()
    }

    /// The face, if it has been loaded.
    pub fn loaded(&self) -> Option<&Face> {
        self.face.get().and_then(Option::as_ref)
    }

    /// Is this one of the last-resort faces a system keeps ([`SYSTEM_LAST_RESORT_FAMILIES`])? Its glyphs are place-holder boxes with ink,
    /// so a search for a face that draws a missing character must pass it over.
    pub(crate) fn is_system_last_resort(&self) -> bool {
        let named = |name: &str| SYSTEM_LAST_RESORT_FAMILIES.iter().any(|last| name.eq_ignore_ascii_case(last));
        named(&self.info.family) || self.info.legacy.as_deref().is_some_and(named)
    }

    /// The font file the face is read from: `None` for a face whose bytes are in memory (built in, or added by a caller).
    pub fn file(&self) -> Option<std::path::PathBuf> {
        match &self.source {
            #[cfg(not(target_arch = "wasm32"))]
            Source::File { file, .. } => Some(file.path.clone()),
            Source::Static { .. } | Source::Shared { .. } => None,
        }
    }

    /// The face's index in its file or collection: 0 for a plain font.
    pub fn index(&self) -> u32 {
        match &self.source {
            Source::Static { index, .. } | Source::Shared { index, .. } => *index,
            #[cfg(not(target_arch = "wasm32"))]
            Source::File { index, .. } => *index,
        }
    }

    /// Was this face tried and found unreadable, for good?
    pub(crate) fn face_failed(&self) -> bool {
        matches!(self.face.get(), Some(None))
    }

    /// Which code points the face maps, found from its `cmap` table alone the first time it is asked for.
    pub fn coverage(&self, budgets: &Budgets) -> Cov<'_> {
        fn known(c: &Option<Coverage>) -> Cov<'_> {
            c.as_ref().map_or(Cov::Unreadable, Cov::Known)
        }
        if let Some(c) = self.coverage.get() {
            return known(c);
        }
        let built: Option<Coverage> = match &self.source {
            Source::Static { bytes, index } => coverage_of_bytes(FontBytes::Static(bytes), *index),
            Source::Shared { bytes, index } => coverage_of_bytes(FontBytes::Shared(bytes.clone()), *index),
            #[cfg(not(target_arch = "wasm32"))]
            Source::File { file, dir_start, glyphs, .. } => match file_cmap(&file.path, *dir_start, budgets) {
                CmapRead::Table(table) => {
                    // The reader limits a character map by the glyph count in `maxp` and takes a font with none for a font of no glyphs,
                    // which maps nothing. Only the `cmap` is read here, and the glyph count is the one the catalogue read from the font's
                    // own `maxp`, so a map is cut where it is cut when the whole font is read.
                    let tables = vec![(*b"cmap", table), (*b"maxp", maxp_of(*glyphs))];
                    contained(|| partial_font(tables).map(|f| Coverage::of_font(&f))).flatten()
                }
                CmapRead::Missing => None,
                CmapRead::OverBudget => return Cov::OverBudget,
            },
        };
        // What is kept is bounded as well as what is read.
        if let Some(c) = &built
            && !budgets.take_ranges(c.ranges.len() as u64)
        {
            return Cov::OverBudget;
        }
        known(self.coverage.get_or_init(|| built))
    }
}

/// The coverage of a face whose bytes are all in memory.
fn coverage_of_bytes(bytes: FontBytes, index: u32) -> Option<Coverage> {
    contained(|| Font::new(bytes.blob(), index).map(|f| Coverage::of_font(&f))).flatten()
}

/// A `maxp` table of version 0.5 that states `glyphs` glyphs: all the reader needs of one to limit a character map.
#[cfg(not(target_arch = "wasm32"))]
fn maxp_of(glyphs: u16) -> Vec<u8> {
    let [hi, lo] = glyphs.to_be_bytes();
    vec![0x00, 0x00, 0x50, 0x00, hi, lo]
}

/// Read a face's `cmap` table alone out of a file: the directory at `dir_start`, then the table, by bounded reads.
#[cfg(not(target_arch = "wasm32"))]
fn file_cmap(path: &std::path::Path, dir_start: u32, budgets: &Budgets) -> CmapRead {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else { return CmapRead::Missing };
    let Ok(meta) = file.metadata() else { return CmapRead::Missing };
    let size = meta.len();
    let mut read_at = |offset: u64, len: usize| -> Option<Vec<u8>> {
        if offset.checked_add(len as u64)? > size {
            return None;
        }
        let mut buf = vec![0; len];
        file.seek(SeekFrom::Start(offset)).ok()?;
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    let Some(count) = read_at(u64::from(dir_start), 12).and_then(|d| d.get(4..6).and_then(|b| b.try_into().ok()).map(u16::from_be_bytes)) else {
        return CmapRead::Missing;
    };
    let count = usize::from(count);
    if count == 0 || count > MAX_TABLES {
        return CmapRead::Missing;
    }
    let Some(records) = read_at(u64::from(dir_start) + 12, count * 16) else { return CmapRead::Missing };
    let found = records.as_chunks::<16>().0.iter().find(|rec| rec.get(0..4) == Some(b"cmap".as_slice()));
    let Some(rec) = found else { return CmapRead::Missing };
    let be32 = |at: usize| rec.get(at..at + 4).and_then(|s| s.try_into().ok()).map(u32::from_be_bytes);
    let (Some(offset), Some(len)) = (be32(8), be32(12)) else { return CmapRead::Missing };
    if len == 0 || len > MAX_CMAP_TABLE {
        return CmapRead::Missing;
    }
    if !Budgets::take(&budgets.index, budgets.index_cap, u64::from(len)) {
        return CmapRead::OverBudget;
    }
    match read_at(u64::from(offset), len as usize) {
        Some(t) => CmapRead::Table(t),
        None => CmapRead::Missing,
    }
}
