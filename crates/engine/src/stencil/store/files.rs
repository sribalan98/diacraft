//! The pre-built stencil files: one `.diacraft-stencil` file for each built-in stencil outside the basic set, made from the tables
//! (`docs/architecture.md`, "Built-in stencils"; `docs/releasing.md`, "The stencil files"). The generator (`apps/diacraft-stencil-gen`) names and
//! writes them; this module makes their bytes, behind the feature `stencil-tables`, which no shipped program turns on.
//!
//! A file holds one blank page and a part for each master the stencil lists, hidden ones too, for a US and a metric page, after the masters it
//! brings: one part where the two builds are the same, two where they differ, and only [`StencilFile::parts`] says which a master and
//! units read. The bytes are the same every time: no date and no clock, one part order and compression, masters in the catalogue's order with
//! `UniqueID`s made from what they hold, text measured in the faces built into the program. The six bundled files ([`BUNDLED_SOURCES`]) are given
//! byte for byte. A file is made from the tables, never from the stencil index (`catalogue::with_tables`), which is written from what this module
//! says of a file's parts.

pub use crate::stencil::store::BASIC_SET;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;
use diacraft_native::{Kind, Limits, State, WriteOptions};

use crate::stencil::index::FileMaster;
use crate::stencil::opened::{IconState, Listing, MasterEntry, ModelCost, OpenedStencil};
use crate::stencil::tree::{self, Folder};
use crate::stencil::{MAX_BRING_DEPTH, MasterSpec, Units, bring, build_master_in, catalogue, find_any};

macro_rules! bundled_source {
    ($id:literal, $title:literal, $folder:expr) => {
        BundledSource {
            id: $id,
            title: $title,
            folder: $folder,
            bytes: include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/stencils/", $id, ".diacraft-stencil")),
        }
    };
}

/// The six bundled stencils, in the order a listing offers them: the 250 crops of Open Crop Icons in five stencils (the three left out of the 253 are
/// in none, and there is no `openfarm-crops`) and the electrical clipart. Their files are those of `assets/stencils/`, which
/// `integration-tests/crates/engine/it/solutions/garden_art.rs` makes, and a shipped program reads them from its stencil folder.
pub(crate) static BUNDLED_SOURCES: [BundledSource; 6] = [
    bundled_source!("crops-flowers", "Flowers", &tree::MAPS),
    bundled_source!("crops-field-fibre", "Field and Fibre Crops", &tree::MAPS),
    bundled_source!("crops-kitchen-garden", "Kitchen Garden", &tree::MAPS),
    bundled_source!("crops-vegetables", "Vegetables", &tree::MAPS),
    bundled_source!("crops-fruit", "Fruit", &tree::MAPS),
    bundled_source!("residential-electrical-clipart", "Residential Electrical Clipart", &tree::ELECTRICAL),
];

/// One of the six files made elsewhere: what the index and the generator need of it.
pub(crate) struct BundledSource {
    pub(crate) id: &'static str,
    /// The title the Shapes window shows: no other stencil's.
    pub(crate) title: &'static str,
    /// The folder of More Shapes it stands in.
    pub(crate) folder: &'static Folder,
    /// The whole file.
    pub(crate) bytes: &'static [u8],
}

/// One master part of a stencil file: the master `master` as a page of `units` gets it, in the part whose master has the `ID` `number`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub master: &'static str,
    pub units: Units,
    pub number: u32,
}

/// A pre-built stencil file.
#[derive(Debug)]
pub struct StencilFile {
    pub id: &'static str,
    pub bytes: Vec<u8>,
    /// Which part each master and units read, in the order the parts were made; empty for a bundled file, which is as it was.
    pub parts: Vec<Part>,
}

/// The document of a file being made.
struct Made {
    doc: Document,
    parts: Vec<Part>,
    /// The `ID` of each build the document holds, by its `BaseID` and the `UniqueID` it was built with, which is made from what the master holds: two builds that
    /// are the same have the same two.
    numbers: HashMap<(String, String), u32>,
    /// The masters and units that have their part, so that a master brought twice is made once.
    done: HashSet<(&'static str, bool)>,
}

impl Made {
    /// Adds the part the master `spec` reads on a page of `units`, after those of the masters it brings, at most `depth` deep (as [`crate::stencil::ensure_master`] does).
    fn add(&mut self, spec: &'static MasterSpec, units: Units, depth: usize) -> Result<(), String> {
        if !self.done.insert((spec.id, units == Units::Metric)) {
            return Ok(());
        }
        if depth > 0 {
            for id in spec.more.brings {
                if let Some(brought) = find_any(id).filter(|m| !std::ptr::eq(*m, spec)) {
                    self.add(brought, units, depth - 1)?;
                }
            }
        }
        let next = u32::try_from(self.doc.masters.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| format!("{}: the file holds too many masters", spec.id))?;
        let mut master = build_master_in(spec, next, units);
        let key = (spec.guid_for(units), master.unique_id.as_deref().unwrap_or_default().to_owned());
        let number = match self.numbers.get(&key) {
            Some(number) => *number,
            None => {
                // A `UniqueID` that another master of the file has in its first three groups is made again, as a drop does (`bring::unique_id_for`).
                master.unique_id = bring::unique_id_for(&self.doc, master.unique_id.as_deref());
                self.doc.add_master(master).map_err(|e| format!("{}: {e}", spec.id))?;
                self.numbers.insert(key, next);
                next
            }
        };
        self.parts.push(Part { master: spec.id, units, number });
        Ok(())
    }
}

/// How many masters the file of `source` holds, which the index says for a listing to give before the file is read.
pub(crate) fn bundled_master_count(source: &BundledSource) -> Result<u32, String> {
    let file = diacraft_native::LazyPackage::open(source.bytes.to_vec(), &Limits::default()).map_err(|e| format!("{}: {e}", source.id))?;
    u32::try_from(file.master_count()).map_err(|_| format!("{}: too many masters", source.id))
}

/// The masters of the file of `source`, as opening it lists them (the same listing, of the same reader): what the index holds of a bundled stencil, so that a search finds them
/// and a tile is placed before the file is read.
pub(crate) fn bundled_entries(source: &BundledSource) -> Result<Vec<FileMaster>, String> {
    let mut listing = Listing::default();
    let (file, _) = crate::nativefile::read_stencil(Cow::Borrowed(source.bytes), &Limits::default(), &mut |skeleton, position, master| {
        listing.take_alone(skeleton, position, master);
    })
    .map_err(|e| format!("{}: {e}", source.id))?;
    let size = u64::try_from(source.bytes.len()).unwrap_or(u64::MAX);
    let opened = OpenedStencil::lazy(source.id.to_owned(), source.title.to_owned(), None, size, ModelCost::default(), file, listing);
    opened.entries().iter().map(|entry| file_master(&opened, entry)).collect()
}

fn file_master(stencil: &OpenedStencil, entry: &MasterEntry) -> Result<FileMaster, String> {
    let too_many = |what: &str| format!("{}: `{}` has too many {what}", stencil.id(), entry.name);
    let icon = match entry.icon {
        IconState::None => None,
        IconState::Listed(info) => Some((info.format.word().to_owned(), u32::try_from(info.bytes).map_err(|_| too_many("bytes in its picture"))?)),
        // A picture DiaCraft ships that it cannot show is a fault of the file, and is not written into the index as no picture.
        IconState::Refused(problem) => return Err(format!("{}: the picture of `{}` is {}", stencil.id(), entry.name, problem.words())),
    };
    Ok(FileMaster {
        number: entry.id,
        name: entry.name.clone(),
        size: (entry.width, entry.height),
        points: u32::try_from(entry.connection_points).map_err(|_| too_many("connection points"))?,
        one_d: entry.one_d,
        hidden: entry.hidden,
        part: entry.part,
        icon,
        words: stencil.keywords(entry).into_iter().map(str::to_owned).collect(),
    })
}

/// The ids of the stencils that are files: every shipped built-in stencil outside the basic set, in the catalogue's order, and the bundled ones after them.
pub fn ids() -> Vec<&'static str> {
    catalogue::with_tables(|| {
        crate::stencil::stencils()
            .iter()
            .map(|s| s.id)
            .filter(|id| !BASIC_SET.contains(id))
            .chain(BUNDLED_SOURCES.iter().map(|source| source.id))
            .collect()
    })
}

/// The file of the stencil `id`, which is one of [`ids`] exactly; any other text is refused.
pub fn build(id: &str) -> Result<StencilFile, String> {
    catalogue::with_tables(|| build_from_tables(id))
}

fn build_from_tables(id: &str) -> Result<StencilFile, String> {
    if let Some(source) = BUNDLED_SOURCES.iter().find(|source| source.id == id) {
        return Ok(StencilFile { id: source.id, bytes: source.bytes.to_vec(), parts: Vec::new() });
    }
    let stencil = crate::stencil::stencils().iter().find(|s| s.id == id && !BASIC_SET.contains(&s.id)).ok_or_else(|| {
        format!("no stencil file is made for `{}`: it is the id of no built-in stencil outside the basic set", crate::error::shown(id))
    })?;
    let mut made = Made { doc: Document::new_blank(), parts: Vec::new(), numbers: HashMap::new(), done: HashSet::new() };
    for spec in stencil.listed() {
        for units in [Units::Us, Units::Metric] {
            made.add(spec, units, MAX_BRING_DEPTH)?;
        }
    }
    let options = WriteOptions { kind: Kind::Stencil, written_by: crate::nativefile::save::written_by(), preview: None, limits: Limits::default() };
    let written = diacraft_native::write(&made.doc, &State::default(), None, &options)
        .map_err(|e| format!("the stencil `{}` could not be written: {e}", stencil.id))?;
    Ok(StencilFile { id: stencil.id, bytes: written.bytes, parts: made.parts })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/files/tests.rs"]
mod tests;
