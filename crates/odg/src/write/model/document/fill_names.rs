//! The names the pictures of the fill images take, and the pictures already given one: the model's own entries and the entries the writer makes are no picture's, and a picture of the same bytes as an earlier one is that one's entry.

use crate::limits::Limits;
use crate::write::{WriteError, WriteWork};
use diacraft_doc::Document;
use std::collections::HashSet;
use std::sync::Arc;

/// A picture of a fill image definition, which the package made holds as an entry of its own: the entry's name, its bytes (the model's, shared) and the media type of its
/// manifest row.
#[derive(Clone, Debug)]
pub(crate) struct FillPicture {
    pub name: String,
    pub bytes: Arc<[u8]>,
    pub media: String,
}

/// The names the pictures of the fill images take, and the pictures already given one: the model's own entries and the entries the writer makes are no picture's, and a picture of the same
/// bytes as an earlier one is that one's entry.
pub(crate) struct FillNames {
    /// Lower-cased, as the package's entries are told apart.
    taken: HashSet<String>,
    pub(crate) made: Vec<FillPicture>,
    cursor: u64,
}

impl FillNames {
    pub(crate) fn of(doc: &Document) -> FillNames {
        let mut taken: HashSet<String> = doc.parts.iter().map(|p| p.name.to_ascii_lowercase()).collect();
        // The thumbnail the splice writes, whatever the model holds.
        taken.insert("thumbnails/thumbnail.png".to_owned());
        FillNames { taken, made: Vec::new(), cursor: 1 }
    }

    /// The entry the picture `bytes` is written as: an earlier picture's of the same bytes, else `wanted` (the name its definition gave it) when the package can give it that name, else
    /// `Pictures/fill` and the least number no entry takes. Each name tried, and each earlier picture the bytes are compared with, is a step; the comparison of bytes is charged.
    pub(super) fn name_for(
        &mut self,
        bytes: &Arc<[u8]>,
        wanted: Option<&str>,
        media: String,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<String, WriteError> {
        for picture in &self.made {
            work.charge_steps(1)?;
            if Arc::ptr_eq(&picture.bytes, bytes) {
                return Ok(picture.name.clone());
            }
            if picture.bytes.len() == bytes.len() {
                work.charge_copy(bytes.len(), limits)?;
                if picture.bytes == *bytes {
                    return Ok(picture.name.clone());
                }
            }
        }
        let fits = |name: &str| crate::write::elements::shapes::entry_name_ok(name) && !super::super::reserved(name);
        let name = match wanted.filter(|w| fits(w)) {
            Some(w) if self.taken.insert(w.to_ascii_lowercase()) => w.to_owned(),
            _ => {
                let ext = crate::package::picturetype::picture_kind(bytes).map_or("bin", |k| k.ext);
                loop {
                    work.charge_steps(1)?;
                    let name = format!("Pictures/fill{}.{ext}", self.cursor);
                    self.cursor = self.cursor.saturating_add(1);
                    if self.taken.insert(name.to_ascii_lowercase()) {
                        break name;
                    }
                }
            }
        };
        self.made.push(FillPicture { name: name.clone(), bytes: Arc::clone(bytes), media });
        Ok(name)
    }
}
