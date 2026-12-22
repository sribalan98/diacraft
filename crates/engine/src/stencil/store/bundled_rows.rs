//! **Bundled stencils**: the six clip art stencil files (the crops and the electrical clipart) that a program opens by their ids, as it opens a built-in
//! stencil (`stencil.open {id}`). What More Shapes, `stencil.list`, a template and a search need before a person opens one comes from the stencil index ([`rows`]): its title, and
//! each of its masters as opening the file would list it (`Bundled::listed`). The file itself is read like the file of any other built-in stencil (`store.rs`), and only
//! when one of its shapes is wanted. A bundled stencil is never saved over, and it is listed as built in, so closing its title closes it as a built-in one.

use std::sync::LazyLock;

use crate::stencil::icon::{IconFormat, IconInfo};
use crate::stencil::index;
use crate::stencil::opened::{IconState, MasterEntry};
use crate::stencil::tree::{self, Folder};

/// The longest id a caller's text is compared as.
const MAX_ID_BYTES: usize = 128;

/// One bundled stencil.
#[derive(Debug)]
pub struct Bundled {
    /// The id `stencil.open`, `stencil.list`, a template and a drawing name it by.
    pub id: &'static str,
    /// The title the Shapes window shows: no other stencil's.
    pub title: &'static str,
    /// The folder of More Shapes it stands in.
    pub folder: &'static Folder,
    /// How many masters its file holds, which a listing says before the file is read.
    pub masters: usize,
    /// The masters of its file, in the file's order, which a search reads while the stencil is closed.
    listed: Vec<Listed>,
}

/// A master of a bundled stencil, as the stencil index holds it.
#[derive(Debug)]
pub(crate) struct Listed {
    /// What the listing of the open file says of it.
    pub entry: MasterEntry,
    /// The texts of its `ShapeKeywords` cells.
    pub words: Vec<&'static str>,
}

impl Bundled {
    /// The masters of its file as opening it would list them, from the stencil index: nothing is read.
    pub(crate) fn listed(&self) -> &[Listed] {
        &self.listed
    }
}

/// The master the index's `master` is, at `position` of its file.
fn listed_of(position: usize, master: &'static index::FileMaster) -> Listed {
    let icon =
        master.icon.as_ref().and_then(|(kind, bytes)| Some(IconInfo { format: IconFormat::from_word(kind)?, bytes: usize::try_from(*bytes).ok()? }));
    Listed {
        entry: MasterEntry {
            position,
            id: master.number,
            name: master.name.clone(),
            width: master.size.0,
            height: master.size.1,
            connection_points: usize::try_from(master.points).unwrap_or(usize::MAX),
            one_d: master.one_d,
            hidden: master.hidden,
            // What a drop takes of a master: the listing of the open file says how many there are, and nothing else reads it here.
            top_shapes: 1,
            icon: icon.map_or(IconState::None, IconState::Listed),
            part: master.part,
        },
        words: master.words.iter().map(String::as_str).collect(),
    }
}

/// The bundled stencils, in the order a listing offers them.
pub fn rows() -> &'static [Bundled] {
    static ROWS: LazyLock<Vec<Bundled>> = LazyLock::new(|| {
        index::records()
            .unwrap_or_default()
            .iter()
            .filter(|record| record.bundled)
            .filter_map(|record| {
                Some(Bundled {
                    id: &record.id,
                    title: &record.title,
                    folder: tree::by_id(&record.folder)?,
                    masters: usize::try_from(record.shown).ok()?,
                    listed: record.entries.iter().enumerate().map(|(position, master)| listed_of(position, master)).collect(),
                })
            })
            .collect()
    });
    &ROWS
}

/// The bundled stencil of the id `key`, in any case, with white space round it.
pub fn find(key: &str) -> Option<&'static Bundled> {
    if key.len() > MAX_ID_BYTES {
        return None;
    }
    let wanted = key.trim();
    rows().iter().find(|row| row.id.eq_ignore_ascii_case(wanted))
}

/// What a listing says of a bundled stencil whether or not it is open: `{id, name, builtin: true, bundled: true, category, category_path}`.
pub(in crate::stencil) fn listing_json(row: &Bundled) -> serde_json::Value {
    serde_json::json!({
        "id": row.id,
        "name": row.title,
        "builtin": true,
        "bundled": true,
        "category": row.folder.category().name,
        "category_path": tree::path_json(row.folder),
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/bundled_rows/tests.rs"]
mod tests;
