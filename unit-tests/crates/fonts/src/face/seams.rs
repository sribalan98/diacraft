//! Seams for the tests of this crate and the crates above: a contained read on a face, a face whose tables call back, and the tags of its tables.

use std::sync::Arc;

use skrifa::{Font, Tag};

use super::{Face, FontBytes, contained};

/// The most table tags [`Face::table_tags`] lists. The directory's count is 16 bits; no real font has more than a few dozen.
const MAX_LISTED_TABLES: usize = 512;

impl Face {
    /// The tags of the tables the face's directory lists, in its order (at most `MAX_LISTED_TABLES`), such as `glyf` and `sbix`: for a
    /// diagnostic of what a face holds. Empty for the face with nothing in it, or a directory that cannot be read.
    pub fn table_tags(&self) -> Vec<String> {
        if self.0.null {
            return Vec::new();
        }
        let tags = contained(|| {
            let raw = skrifa::raw::FontRef::from_index(self.data(), self.index()).ok()?;
            let records = raw.table_directory().table_records();
            Some(records.iter().take(MAX_LISTED_TABLES).map(|r| String::from_utf8_lossy(&r.tag().to_be_bytes()).into_owned()).collect())
        });
        tags.flatten().unwrap_or_default()
    }

    /// Runs `f` as every read of the font's tables is run: contained, a panic setting the face aside, and nothing run at all on a face
    /// already set aside. For tests of what such a panic does to a face and to a layout, since the reader this crate uses has no known
    /// panic to provoke with a damaged font (`read-fonts` 0.41.0 had one). The panic is raised outside the reader; see
    /// [`Face::with_table_watch`] for one raised inside it.
    pub fn guarded_read<T>(&self, f: impl FnOnce() -> T) -> Option<T> {
        self.guard(f)
    }

    /// A face of the font in `bytes`, a plain font and not a collection (`None` for a `ttcf` header), whose tables reach the reader through
    /// a function, which calls `on_table` with the tag each time the reader first asks for a table, before it hands the table over. A test that makes
    /// `on_table` panic for one tag raises the panic inside the reader, in the middle of the read that asked for that table, which is
    /// where a damaged font would raise one: the face's containment is then tried on a real read. `None` if `bytes` is no face, or if
    /// `on_table` panics while the face is being made. Only [`Face::data`] still holds the whole file.
    pub fn with_table_watch(bytes: Vec<u8>, on_table: impl Fn([u8; 4]) + Send + Sync + 'static) -> Option<Face> {
        use std::ops::Range;

        /// A table of the file, which the reader holds as bytes.
        struct Slice {
            file: Arc<Vec<u8>>,
            range: Range<usize>,
        }
        impl AsRef<[u8]> for Slice {
            fn as_ref(&self) -> &[u8] {
                self.file.get(self.range.clone()).unwrap_or_default()
            }
        }

        if bytes.starts_with(b"ttcf") {
            return None;
        }
        let be = |at: usize, len: usize| bytes.get(at..at.checked_add(len)?);
        let count = be(4, 2).and_then(|b| b.try_into().ok()).map(u16::from_be_bytes)?;
        let mut tables: Vec<([u8; 4], Range<usize>)> = Vec::new();
        for i in 0..usize::from(count) {
            let rec = 12usize.checked_add(i.checked_mul(16)?)?;
            let tag: [u8; 4] = be(rec, 4)?.try_into().ok()?;
            let offset = usize::try_from(u32::from_be_bytes(be(rec.checked_add(8)?, 4)?.try_into().ok()?)).ok()?;
            let len = usize::try_from(u32::from_be_bytes(be(rec.checked_add(12)?, 4)?.try_into().ok()?)).ok()?;
            tables.push((tag, offset..offset.checked_add(len)?));
        }
        let file = Arc::new(bytes);
        let lookup: Arc<dyn Fn(Tag) -> Option<skrifa::font::Blob> + Send + Sync> = {
            let file = file.clone();
            Arc::new(move |tag: Tag| {
                let tag = tag.to_be_bytes();
                on_table(tag);
                let range = tables.iter().find(|(t, _)| *t == tag)?.1.clone();
                Some(skrifa::font::Blob::Shared(Arc::new(Slice { file: file.clone(), range })))
            })
        };
        contained(|| {
            let font = Font::new(lookup, 0)?;
            Face::from_font(FontBytes::Shared(file), 0, font)
        })
        .flatten()
    }
}
