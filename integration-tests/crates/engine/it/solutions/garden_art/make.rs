//! The generator: the stencil files, made from the source as `diacraft_doc::Document`s of masters and written with the native writer. No clock, no network: the same input
//! gives the same bytes.
//!
//! The 253 downloaded crops are made into **five crop stencils of 250**: the table `sets.tsv` says which crop stands in which, and
//! [`LEFT_OUT`] are in none. A crop that is in neither, or a name of the table that is no crop of the download, stops the generator.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs, SharedVec};
use diacraft_native::{Kind, State, WriteOptions};

use super::outline::{Form, areas, polygons_of};
use super::plant::{self, Plant};
use super::{icon, source};

pub const CLIPART: &str = "residential-electrical-clipart.diacraft-stencil";

/// The sets table: one line `title TAB crop` for each of the 250.
const SETS_TABLE: &str = include_str!("sets.tsv");

/// The crops of the download that no bundled stencil holds. The download, its index and its CC0 credit keep all 253.
pub const LEFT_OUT: [&str; 3] = ["Cannabis", "Hemp", "Psilocybin Mushroom"];

/// The five, in the order a listing offers them.
pub const SETS: [Set; 5] = [
    Set { id: "crops-flowers", title: "Flowers" },
    Set { id: "crops-field-fibre", title: "Field and Fibre Crops" },
    Set { id: "crops-kitchen-garden", title: "Kitchen Garden" },
    Set { id: "crops-vegetables", title: "Vegetables" },
    Set { id: "crops-fruit", title: "Fruit" },
];

/// One of the five crop stencils: its id, which names its file, and its title, which is the first column of its lines in the table.
pub struct Set {
    pub id: &'static str,
    pub title: &'static str,
}

impl Set {
    /// The name of its file in `assets/stencils/`.
    pub fn file(&self) -> String {
        format!("{}.diacraft-stencil", self.id)
    }

    /// The crops the table puts in it.
    pub fn crops(&self) -> BTreeSet<&'static str> {
        rows().filter(|(title, _)| *title == self.title).map(|(_, crop)| crop).collect()
    }
}

/// The lines of the table.
fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    SETS_TABLE.lines().filter_map(|line| line.split_once('\t'))
}

/// Every crop of the download stands in one list or is left out, every list's name is a crop of the download, and no name is in two places.
fn check_sets(crops: &Document) -> Result<(), String> {
    let mut left: BTreeSet<&str> = crops.masters.iter().map(|m| name_of(m)).collect();
    if left.len() != crops.masters.len() {
        return Err("two crops of the download have one name".to_owned());
    }
    for name in rows().map(|(_, name)| name).chain(LEFT_OUT) {
        if !left.remove(name) {
            return Err(format!("{name}: in the table twice, in the table and left out, or no crop of the download"));
        }
    }
    if let Some(name) = left.first() {
        return Err(format!("{name}: a crop of the download that is in no list and is not left out"));
    }
    if let Some((title, name)) = rows().find(|(title, _)| SETS.iter().all(|set| set.title != *title)) {
        return Err(format!("{name}: the table puts it in `{title}`, which is no stencil"));
    }
    Ok(())
}

/// The files, by name: the five crop stencils and the clipart.
pub fn generate() -> Result<Vec<(String, Vec<u8>)>, String> {
    let source = source::read()?;
    check_sets(&source.crops)?;
    let mut files = Vec::with_capacity(SETS.len() + 1);
    for set in &SETS {
        files.push((set.file(), written(&crop_stencil(&source.crops, set, Form::United)?)?));
    }
    files.push((CLIPART.to_owned(), written(&clipart(&source.clipart))?));
    Ok(files)
}

/// The stencil file of `doc`.
pub fn written(doc: &Document) -> Result<Vec<u8>, String> {
    doc.check_limits().map_err(|e| format!("{}: {e}", doc.title))?;
    let options = WriteOptions { kind: Kind::Stencil, written_by: "DiaCraft".to_owned(), ..WriteOptions::default() };
    diacraft_native::write(doc, &State::default(), None, &options).map(|w| w.bytes).map_err(|e| format!("{}: {e}", doc.title))
}

/// An empty document of a stencil with `title`: the root style and no pages.
fn empty(title: &str) -> Document {
    let mut doc = Document::new_blank();
    doc.title = Arc::from(title);
    doc.pages = SharedVec::from_vec(Vec::new());
    doc
}

fn name_of(master: &Master) -> &str {
    master.name.as_deref().unwrap_or("")
}

/// The comment of a downloaded master's group: the source file and CC0-1.0.
fn comment_of(master: &Master) -> Result<String, String> {
    master
        .shapes
        .iter()
        .next()
        .and_then(|s| s.sheet.cell("Comment"))
        .and_then(|c| c.value.as_ref())
        .map(|v| v.text().to_owned())
        .ok_or_else(|| format!("{}: no comment", name_of(master)))
}

/// What a crop master's `UniqueID` and `BaseID` become: a GUID of the version 4 form from the SHA-256 of the download's own, so that the same input gives the same bytes.
fn renewed_guid(was: &str) -> String {
    let hex = source::digest(format!("diacraft crop master 2 {was}").as_bytes()).to_ascii_uppercase();
    let part = |from: usize, to: usize| hex.get(from..to).unwrap_or_default().to_owned();
    // The fourth group begins with the variant, 8 to B.
    let variant = (u8::from_str_radix(&part(16, 17), 16).unwrap_or(0) & 3) | 8;
    format!("{{{}-{}-4{}-{variant:X}{}-{}}}", part(0, 8), part(8, 12), part(13, 16), part(17, 20), part(20, 32))
}

/// One plant master from a downloaded one: its attributes and page, its icon as a PNG, and the shape tree.
fn plant_master(theirs: &Master, form: Form) -> Result<Master, String> {
    let name = name_of(theirs).to_owned();
    let mut of = theirs.clone();
    of.leave_package();
    // The picture is at the centre of the ring, where an older crop master has it elsewhere, so the master has identities of its own: a drawing that
    // holds the older one keeps it, and a drop adds this one beside it.
    of.unique_id = of.unique_id.as_deref().map(|was| Arc::from(renewed_guid(was).as_str()));
    of.raw = RawAttrs::from_pairs(of.raw.iter().map(|(attr, value)| (attr, if attr == "BaseID" { renewed_guid(value) } else { value.to_owned() })));
    let ico = of.icon.as_deref().ok_or_else(|| format!("{name}: no icon"))?;
    of.icon = Some(Arc::from(icon::png_text(ico).map_err(|e| format!("{name}: {e}"))?.as_str()));
    let areas = areas(&polygons_of(theirs)?, form).map_err(|e| format!("{name}: {e}"))?;
    plant::master(of, &Plant { variety: &name, comment: &comment_of(theirs)?, areas: &areas })
}

/// A stencil of the downloaded masters that `holds` names, in the order of the download, with their `ID` and the identities [`renewed_guid`] gives.
fn plants(crops: &Document, title: &str, holds: impl Fn(&str) -> bool, form: Form) -> Result<Document, String> {
    let mut doc = empty(title);
    for theirs in crops.masters.iter().filter(|m| holds(name_of(m))) {
        doc.add_master(plant_master(theirs, form)?).map_err(|e| format!("{}: {e}", name_of(theirs)))?;
    }
    Ok(doc)
}

/// The crop stencil `set`.
pub fn crop_stencil(crops: &Document, set: &Set, form: Form) -> Result<Document, String> {
    let wanted = set.crops();
    let doc = plants(crops, set.title, |name| wanted.contains(name), form)?;
    if doc.masters.len() == wanted.len() { Ok(doc) } else { Err(format!("{}: {} masters of {} names", set.title, doc.masters.len(), wanted.len())) }
}

/// All the crops of the five stencils in one document: for the measurements and pictures, which are no files of the program.
pub fn all_crops(crops: &Document, form: Form) -> Result<Document, String> {
    let wanted: BTreeSet<&str> = rows().map(|(_, name)| name).collect();
    plants(crops, "Crops", |name| wanted.contains(name), form)
}

/// The clipart stencil: the 11 downloaded masters unchanged, with their styles and faces.
pub fn clipart(theirs: &Document) -> Document {
    let mut doc = theirs.clone();
    doc.title = Arc::from("Residential Electrical Clipart");
    doc.pages = SharedVec::from_vec(Vec::new());
    doc.vsdx = None;
    doc.masters = SharedVec::from_vec(
        theirs
            .masters
            .iter()
            .map(|m| {
                let mut master = (**m).clone();
                master.leave_package();
                Arc::new(master)
            })
            .collect(),
    );
    doc
}
