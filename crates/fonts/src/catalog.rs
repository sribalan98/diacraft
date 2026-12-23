//! The catalogue of faces a [`FontDb`](crate::FontDb) knows: what each is called and where its bytes are, read cheaply, with the face itself parsed the first time it is wanted.
//!
//! A face comes from the binary (the optional craft-fonts faces and the bundled ones), from memory a caller added, or from a file under a system font folder.
//! Cataloguing a file reads only its `name`, `OS/2` and `head` tables, a few kilobytes; every size a file can make us read or allocate is capped here, and the
//! folder scan has a time budget of its own ([`system`](crate::system)).
//!
//! **What is held in memory.** A file is read whole only when a face of it is wanted to draw with, once for all the faces of a collection, and is held for the
//! life of the database, up to [`MAX_HELD_BYTES`](crate::catalog::budgets::MAX_HELD_BYTES). A search for a face that has a character never loads a file: each
//! face's `cmap` is read once into ranges ([`Coverage`]), at most [`MAX_INDEX_BYTES`](crate::catalog::budgets::MAX_INDEX_BYTES) of them in a database's life.
//! The way of reading a face's names without loading the file is adapted from DeckCraft's `crates/fonts/src/fontdb.rs` (`docs/provenance.md`).

mod budgets;
mod coverage;
mod entry;
#[cfg(not(target_arch = "wasm32"))]
mod file_cell;
#[cfg(not(target_arch = "wasm32"))]
mod file_reads;

pub(crate) use budgets::Budgets;
pub(crate) use coverage::Coverage;
pub(crate) use entry::{Cov, Entry};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use file_cell::FileCell;
#[cfg(not(target_arch = "wasm32"))]
use file_reads::FileReads;
use std::sync::Arc;

use skrifa::Font;
#[cfg(not(target_arch = "wasm32"))]
use skrifa::Tag;
#[cfg(not(target_arch = "wasm32"))]
use skrifa::font::Blob;
use skrifa::font::Format;
use skrifa::raw::TableProvider;

use crate::face::{FontBytes, contained, declared_style, face_names, face_upem, legacy_family};

/// The most faces one file or collection adds, and the most faces a database holds.
pub(crate) const MAX_FACES_PER_FILE: u32 = 64;
pub(crate) const MAX_ENTRIES: usize = 60_000;

/// The largest font file read for a face, in bytes (the biggest CJK collections are some hundreds of megabytes).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAX_FONT_FILE: u64 = 512 << 20;

/// The largest `name` table read for cataloguing, the largest `OS/2` and `head`, and the most tables a font directory may claim.
#[cfg(not(target_arch = "wasm32"))]
const MAX_NAME_TABLE: u32 = 1 << 20;

#[cfg(not(target_arch = "wasm32"))]
const MAX_SMALL_TABLE: u32 = 1 << 12;

#[cfg(not(target_arch = "wasm32"))]
const MAX_TABLES: usize = 512;

/// Where a face came from, which is also its priority when two faces answer to one name: the nearer the front, the sooner it is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// Added by the caller at run time, such as a face the document embeds.
    Added,
    /// The craft-fonts faces built into the binary, when `CRAFT_FONTS_DIR` was set at build time.
    Craft,
    /// Installed on the machine.
    System,
    /// Compiled into the binary always.
    Bundled,
}

/// What asking a [`FileCell`] for its bytes gave.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum FileRead {
    Bytes(Arc<Vec<u8>>),
    /// The file can't be read, or isn't a font file: decided once.
    Failed,
    /// Holding it would pass [`MAX_HELD_BYTES`](crate::catalog::budgets::MAX_HELD_BYTES). Not decided: a later ask may find room.
    OverBudget,
}

#[derive(Clone)]
pub(crate) enum Source {
    Static {
        bytes: &'static [u8],
        index: u32,
    },
    Shared {
        bytes: Arc<Vec<u8>>,
        index: u32,
    },
    /// A font file read when a face of it is first wanted to draw with. There are no files to read on `wasm32`.
    #[cfg(not(target_arch = "wasm32"))]
    File {
        file: Arc<FileCell>,
        index: u32,
        /// Where this face's table directory starts in the file: 0 for a plain font, a collection's offset for a member.
        dir_start: u32,
        /// The glyph count its `maxp` table states (at most 65,535), which the cmap alone has to be read against.
        glyphs: u16,
    },
}

/// What cataloguing learns about a face.
#[derive(Clone, Debug)]
pub(crate) struct Info {
    pub family: String,
    pub legacy: Option<String>,
    pub style: String,
    pub weight: u16,
    /// `OS/2` `usWidthClass`: 5 is normal, below it narrower.
    pub width: u16,
    pub bold: bool,
    pub italic: bool,
    /// `OS/2` `ulUnicodeRange1` to `4`; all 0 when the face doesn't say.
    pub ranges: [u32; 4],
}

/// How well a face's declared `OS/2` ranges say it has a glyph for `c`: the order a search for a fallback looks in (the passes of
/// [`FontDb::explain_cover`](crate::FontDb::explain_cover)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hint {
    /// The face sets the bit for `c`'s block, or `c` is in no block with a bit.
    Declared,
    /// The face's ranges are all zero: it doesn't say.
    Silent,
    /// The face declares ranges and the block's bit is clear.
    Denied,
}

/// What a parsed face says about itself, for the catalogue.
pub(crate) fn info_of(font: &Font) -> Option<Info> {
    let (family, style) = face_names(font)?;
    let legacy = legacy_family(font, &family);
    let (weight, italic) = declared_style(font, &style);
    // `usWidthClass` is 1 to 9; the OpenType default is 5 (normal), which a face without the table, or with a number outside that
    // range, states.
    let (width, ranges) = match font.tables().os2() {
        Ok(os2) => {
            let width = os2.us_width_class();
            let ranges = [os2.ul_unicode_range_1(), os2.ul_unicode_range_2(), os2.ul_unicode_range_3(), os2.ul_unicode_range_4()];
            (if (1..=9).contains(&width) { width } else { 5 }, ranges)
        }
        Err(_) => (5, [0; 4]),
    };
    Some(Info { family, legacy, style, weight, width, bold: weight >= 600, italic, ranges })
}

/// Entries for the faces in `data`, a font or a collection, from the given origin. Faces whose tables don't parse are counted in
/// the second number and left out.
pub(crate) fn entries_from_bytes(data: FontBytes, origin: Origin) -> (Vec<Entry>, usize) {
    let (slice, shared): (&[u8], _) = match &data {
        FontBytes::Static(b) => (b, None),
        FontBytes::Shared(b) => (b, Some(b.clone())),
    };
    let indices = contained(|| face_indices(slice)).unwrap_or_default();
    if indices.is_empty() {
        return (Vec::new(), 1);
    }
    let mut rejected = 0;
    let mut out = Vec::new();
    for index in indices {
        let info = contained(|| {
            let font = Font::new(data.blob(), index)?;
            face_upem(&font)?;
            info_of(&font)
        });
        let info = info.flatten();
        let Some(info) = info else {
            rejected += 1;
            continue;
        };
        let source = match (&shared, &data) {
            (Some(bytes), _) => Source::Shared { bytes: bytes.clone(), index },
            (None, FontBytes::Static(bytes)) => Source::Static { bytes, index },
            (None, FontBytes::Shared(bytes)) => Source::Shared { bytes: bytes.clone(), index },
        };
        out.push(Entry::new(info, origin, source));
    }
    (out, rejected)
}

/// The indices of the distinct faces in a font file or collection, at most [`MAX_FACES_PER_FILE`]. A collection may list one
/// face many times, which counts once. Bytes that are neither a font nor a collection give none.
fn face_indices(data: &[u8]) -> Vec<u32> {
    match Format::new(data) {
        Some(Format::Sfnt(_)) if !data.starts_with(b"ttcf") => vec![0],
        Some(Format::Sfnt(count)) => {
            let mut seen = std::collections::HashSet::new();
            let mut out = Vec::new();
            for i in 0..count.min(MAX_FACES_PER_FILE * 4) {
                // Two entries that point at the same table directory are one face.
                let start = 12usize.saturating_add((i as usize).saturating_mul(4));
                let dir = data.get(start..start.saturating_add(4)).and_then(|b| b.try_into().ok()).map(u32::from_be_bytes);
                if let Some(dir) = dir
                    && seen.insert(dir)
                {
                    out.push(i);
                    if out.len() >= MAX_FACES_PER_FILE as usize {
                        break;
                    }
                }
            }
            out
        }
        // Not a font, or one the cataloguer has no use for: a Type 1 font or a bare CFF font has no `head` table to give a face.
        Some(Format::Type1 | Format::Cff(_)) | None => Vec::new(),
    }
}

/// Entries for the faces of one font file, catalogued from its `name`, `OS/2` and `head` tables alone. The file is not kept in
/// memory: the face is read from it when first wanted. At most `MAX_CATALOGUE_BYTES_PER_FILE` (16 MiB) of it is read.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn entries_from_file(path: &std::path::Path, origin: Origin) -> Vec<Entry> {
    let Ok(file) = std::fs::File::open(path) else { return Vec::new() };
    let Ok(meta) = file.metadata() else { return Vec::new() };
    if !meta.is_file() || meta.len() < 12 || meta.len() > MAX_FONT_FILE {
        return Vec::new();
    }
    let size = meta.len();
    let mut reads = FileReads { file, size, cache: std::collections::HashMap::new(), spent: 0 };
    let be32 = |b: &[u8], at: usize| b.get(at..at + 4).and_then(|s| s.try_into().ok()).map(u32::from_be_bytes);
    let Some(head) = reads.at(0, 12) else { return Vec::new() };
    // Each face as (its index in the collection, where its table directory starts). A collection may list one directory many times:
    // it is one face, and keeps the first index.
    let starts: Vec<(u32, u32)> = if head.starts_with(b"ttcf") {
        let n = be32(&head, 8).unwrap_or(0).min(MAX_FACES_PER_FILE * 4) as usize;
        let listed: Vec<u32> = reads.at(12, n * 4).map(|b| b.as_chunks::<4>().0.iter().map(|c| u32::from_be_bytes(*c)).collect()).unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        let distinct = listed.iter().enumerate().filter(|(_, s)| seen.insert(**s));
        distinct.map(|(i, s)| (u32::try_from(i).unwrap_or(u32::MAX), *s)).take(MAX_FACES_PER_FILE as usize).collect()
    } else {
        vec![(0, 0)]
    };
    let cell = Arc::new(FileCell::new(path.to_path_buf(), size));
    let mut out = Vec::new();
    for (index, start) in starts {
        let Some((info, glyphs)) = face_info_from_file(&mut reads, start) else { continue };
        out.push(Entry::new(info, origin, Source::File { file: cell.clone(), index, dir_start: start, glyphs }));
    }
    out
}

/// The catalogue entry of the face whose table directory starts at `start`, and the glyph count its `maxp` states: a font of the `name`,
/// `OS/2`, `head` and `maxp` tables (and the `MAXP` of a font that has one) is made of what is read from the file, and is asked what a
/// face is asked ([`face_upem`]) before it is listed, so that a font is listed if and only if the same bytes would be a face given to
/// [`FontDb::add_font_data`](crate::FontDb::add_font_data). Only the first record of each of those tags is read. A `name` table is read up to
/// [`MAX_NAME_TABLE`] bytes: a font with a longer one is not listed, though the same bytes may be a face.
#[cfg(not(target_arch = "wasm32"))]
fn face_info_from_file(reads: &mut FileReads, start: u32) -> Option<(Info, u16)> {
    let dir = reads.at(u64::from(start), 12)?;
    let count = usize::from(u16::from_be_bytes(dir.get(4..6)?.try_into().ok()?));
    if count == 0 || count > MAX_TABLES {
        return None;
    }
    let records = reads.at(u64::from(start) + 12, count * 16)?;
    let mut has_outlines = false;
    let mut wanted: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    for rec in records.as_chunks::<16>().0 {
        let tag: [u8; 4] = rec.get(0..4)?.try_into().ok()?;
        let offset = u32::from_be_bytes(rec.get(8..12)?.try_into().ok()?);
        let len = u32::from_be_bytes(rec.get(12..16)?.try_into().ok()?);
        has_outlines |= matches!(&tag, b"glyf" | b"CFF " | b"CFF2");
        let cap = match &tag {
            b"name" => MAX_NAME_TABLE,
            b"OS/2" | b"head" | b"maxp" | b"MAXP" => MAX_SMALL_TABLE,
            _ => continue,
        };
        // One read for each tag: a directory that lists a tag again is a lie, and its first record is the one that counts.
        if len <= cap && !wanted.iter().any(|(t, _)| *t == tag) {
            wanted.push((tag, reads.at(u64::from(offset), len as usize)?));
        }
    }
    if !has_outlines || !wanted.iter().any(|(t, _)| t == b"name") {
        return None;
    }
    contained(|| {
        let font = partial_font(wanted)?;
        face_upem(&font)?;
        let glyphs = u16::try_from(font.num_glyphs()).unwrap_or(u16::MAX);
        Some((info_of(&font)?, glyphs))
    })
    .flatten()
}

/// A font that has just these tables: what cataloguing has read of a file, which is not the file. The reader asks for a table by its tag
/// when something first reads it, and a table that is not here is a table the font does not have.
#[cfg(not(target_arch = "wasm32"))]
fn partial_font(tables: Vec<([u8; 4], Vec<u8>)>) -> Option<Font> {
    let tables: Vec<([u8; 4], Arc<Vec<u8>>)> = tables.into_iter().map(|(tag, data)| (tag, Arc::new(data))).collect();
    let lookup: Arc<dyn Fn(Tag) -> Option<Blob> + Send + Sync> =
        Arc::new(move |tag: Tag| tables.iter().find(|(t, _)| *t == tag.to_be_bytes()).map(|(_, data)| Blob::Shared(data.clone())));
    Font::new(lookup, 0)
}

/// The `OS/2` Unicode range bit that covers `c`, for the blocks whose bits are usually right. They are only a hint: 15 faces on
/// one machine hold Han with the bit clear, so a face that doesn't set the bit is searched after the ones that do, never left out.
pub(crate) fn range_bit(c: char) -> Option<u32> {
    let cp = c as u32;
    Some(match cp {
        0x0370..=0x03FF => 7,
        0x0400..=0x052F => 9,
        0x0590..=0x05FF => 11,
        0x0600..=0x06FF => 13,
        0x0700..=0x074F => 71,
        0x0780..=0x07BF => 72,
        0x0900..=0x097F => 15,
        0x0E00..=0x0E7F => 24,
        0x0E80..=0x0EFF => 25,
        0x0F00..=0x0FFF => 70,
        0x1000..=0x109F => 74,
        0x1780..=0x17FF => 80,
        0x1800..=0x18AF => 81,
        0x3040..=0x309F => 49,
        0x30A0..=0x30FF => 50,
        0x3100..=0x312F => 51,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF => 59,
        0xA000..=0xA4CF => 83,
        0xAC00..=0xD7AF => 56,
        _ => return None,
    })
}

pub(crate) fn hint(ranges: &[u32; 4], c: char) -> Hint {
    if ranges.iter().all(|r| *r == 0) {
        return Hint::Silent;
    }
    let Some(bit) = range_bit(c) else { return Hint::Declared };
    if ranges.get((bit / 32) as usize).is_none_or(|word| word & (1 << (bit % 32)) != 0) { Hint::Declared } else { Hint::Denied }
}
