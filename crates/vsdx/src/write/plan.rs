//! The plan of a save to a package: the parts in the order they are written, their relationships and content types.

mod document;
mod document_changes;
mod finish;
mod masters;
mod matched;
mod pages;
mod properties;

use std::collections::{BTreeSet, HashMap};

use document_changes::DocumentChanges;
use matched::Matched;

use diacraft_doc::{Connects, Document, Ext, Format, Master, Page, ShapeList};
use diacraft_opc::Package;
use diacraft_opc::name::{fold, is_rels_part, rels_source, resolve};
use diacraft_opc::xml::{El, Node};

use crate::VsdxError;
use crate::limits::Limits;
use crate::ns::Scope;
use crate::parts::macro_type::is_macro_type;
use crate::parts::props::CT_CUSTOM;
use crate::read::Known;
use crate::read::unheld::part_label;
use crate::report::{Kind, Variant};
use crate::write::beside_pages::{props, settings};
use crate::write::foreign::page_rows;
use crate::write::from_model::{held, model, skeleton};
use crate::write::trees::build::{self, rest_of};
use crate::write::trees::par::{Rewrite, patch_together};
use crate::write::trees::parts::{OD, PK, RelRow, RelsTree, Tree, VIS, folder_of, rel_type, relative_target, rels_name};
use crate::write::trees::patch;
use crate::write::trees::types::TypesTree;
use crate::write::{Carried, MacroProject, NameWalk, WriteError, WriteOptions, Written};

pub(super) const CT_PAGE: &str = "application/vnd.ms-visio.page+xml"; // brand-ok: a content type the format defines
pub(super) const CT_PAGES: &str = "application/vnd.ms-visio.pages+xml"; // brand-ok: a content type the format defines
pub(super) const CT_MASTER: &str = "application/vnd.ms-visio.master+xml"; // brand-ok: a content type the format defines
pub(super) const CT_MASTERS: &str = "application/vnd.ms-visio.masters+xml"; // brand-ok: a content type the format defines
pub(super) const CT_OCTET: &str = "application/octet-stream";
pub(super) const VBA_PROJECT: &str = "http://schemas.microsoft.com/office/2006/relationships/vbaProject"; // brand-ok: a URI the format defines
/// The most part names a warning about dropped macros lists; the count says the rest.
pub(super) const MACRO_NAMES_SHOWN: usize = 6;
pub(super) const REMOVABLE_TARGETS: [&str; 4] = ["/image", "/oleObject", "/package", "/activeXControlBinary"];

pub(super) struct Plan<'a> {
    pub(super) pkg: Package,
    pub(super) base: &'a Document,
    pub(super) doc: &'a Document,
    pub(super) opts: &'a WriteOptions,
    new_file: bool,
    /// The parts, in the order they are written: the original's, in the order of its central directory, then the new ones in the order they are made, the
    /// relationships parts last (`finish`, by [`Plan::source_place`]). By name as present, with the slash. `[Content_Types].xml` and `_rels/.rels` are
    /// written before all of these.
    pub(super) order: Vec<String>,
    pub(super) present: HashMap<String, usize>,
    /// Names given to parts that are not written yet, so that a second new part does not take the same name.
    pub(super) reserved: std::collections::HashSet<String>,
    /// What replaces a part, by folded name. A part not here is the original's.
    bodies: HashMap<String, Body>,
    /// The relationships parts that were opened to edit, by the folded name of their source.
    pub(super) rels: HashMap<String, RelsTree>,
    pub(super) types: TypesTree,
    root_rels: Vec<RelRow>,
    pub(super) document_part: String,
    pub(super) document_rels: Vec<RelRow>,
    /// The solutions index this save made, when the file had none: a second solution of the save goes into it.
    pub(super) solutions_made: Option<String>,
    pub(super) pages_index: Option<String>,
    pub(super) masters_index: Option<String>,
    pub(super) base_page_parts: Vec<Option<String>>,
    base_master_parts: Vec<Option<String>>,
    /// The part of each master of the new model, by `ID`.
    master_part: HashMap<u32, String>,
    pub(super) page_part: HashMap<u32, String>,
    removed_pages: Vec<u32>,
    removed_masters: Vec<u32>,
    pub(super) warnings: Vec<String>,
    rewritten: Vec<String>,
    added: Vec<String>,
    /// The folded names of `added`, asked instead of folding each in turn.
    added_keys: std::collections::HashSet<String>,
    removed: Vec<String>,
    pub(super) edited: bool,
    /// The file was a stencil and is written as another kind: a page with no part gets one.
    leaving_stencil: bool,
    /// The type written is a stencil: [`Plan::variant`].
    stencil_written: bool,
    /// The parts of the macro project the caller chose to leave out.
    pub(super) macros_dropped: Vec<String>,
    /// What the file carries of the other format's data.
    pub(super) carried_report: Carried,
    /// The parts of the other format this save wrote as embeddings (`Written::natively`).
    pub(super) natively_parts: Vec<std::sync::Arc<str>>,
    /// The parts of a data list that was not read, left out of the file (`data_sets/unread.rs`).
    pub(super) unread_left: Vec<String>,
    /// This save wrote the model's DiaCraft data into the file (or took it out): the baseline it returns is then the model's.
    pub(super) diacraft_written: bool,
    /// The parts of DiaCraft's own that this save wrote from bytes of the model, by name: the check of the file made shares them with the model.
    pub(super) carried_blobs: Vec<(String, std::sync::Arc<[u8]>)>,
    /// The Snap & Glue words were left as the file has them (the model and the writer would not have meant the same element): the baseline the save returns
    /// holds the file's words, so that the next save tries again and says so again.
    words_left: bool,
    /// The most threads the save may use: 1 makes none.
    threads: usize,
    /// The parts the rows of a page part this save makes reach (`page_rows.rs`), folded: a part taken out with another is not taken out when one of them leads to it.
    pub(super) keep: std::collections::HashSet<String>,
    /// What the rows of the page parts this save makes are found from (`page_rows.rs`).
    pub(super) new_rows: page_rows::SpliceRows,
}

pub(super) enum Body {
    New(Vec<u8>),
    /// A part written from bytes the model holds (a part of DiaCraft's own): shared with the model, not copied.
    Shared(std::sync::Arc<[u8]>),
    Gone,
}

/// A page's background before and after, when it changed: `(old, new)`.
type Background = Option<(Option<u32>, Option<u32>)>;

pub(super) type R<T> = Result<T, WriteError>;

impl<'a> Plan<'a> {
    fn new(pkg: Package, base: &'a Document, doc: &'a Document, opts: &'a WriteOptions, new_file: bool) -> R<Plan<'a>> {
        let order: Vec<String> = pkg.parts().map(str::to_owned).collect();
        let present = order.iter().enumerate().map(|(i, n)| (fold(n), i)).collect();
        // The content types are the file's own stream: every row is carried, and when none changes the bytes are written as they were.
        let types = TypesTree::read(pkg.content_types_bytes())?;
        Ok(Plan {
            pkg,
            base,
            doc,
            opts,
            new_file,
            order,
            present,
            reserved: std::collections::HashSet::new(),
            bodies: HashMap::new(),
            rels: HashMap::new(),
            types,
            root_rels: Vec::new(),
            document_part: String::new(),
            document_rels: Vec::new(),
            solutions_made: None,
            pages_index: None,
            masters_index: None,
            base_page_parts: Vec::new(),
            base_master_parts: Vec::new(),
            master_part: HashMap::new(),
            page_part: HashMap::new(),
            removed_pages: Vec::new(),
            removed_masters: Vec::new(),
            warnings: Vec::new(),
            rewritten: Vec::new(),
            added: Vec::new(),
            added_keys: std::collections::HashSet::new(),
            removed: Vec::new(),
            edited: new_file,
            leaving_stencil: false,
            stencil_written: false,
            macros_dropped: Vec::new(),
            carried_report: Carried::default(),
            natively_parts: Vec::new(),
            unread_left: Vec::new(),
            diacraft_written: false,
            carried_blobs: Vec::new(),
            words_left: false,
            threads: 1,
            keep: std::collections::HashSet::new(),
            new_rows: page_rows::SpliceRows::default(),
        })
    }

    // ------------------------------------------------------------------------------------------------------------- parts

    pub(super) fn alive(&self, name: &str) -> bool {
        let key = fold(name);
        self.present.contains_key(&key) && !matches!(self.bodies.get(&key), Some(Body::Gone))
    }

    /// Where the relationships of the source `key` (a folded name, `/` for the package) go among the relationships parts a save writes: the package's
    /// own first, then those of the parts in the order of `order` (so those of `page2.xml` come before those of `page10.xml`, whatever their names),
    /// then those of a source that is no part (a relationships part whose part the package does not have).
    fn source_place(&self, key: &str) -> (u8, usize) {
        if key == "/" {
            (0, 0)
        } else {
            match self.present.get(key) {
                Some(&at) => (1, at),
                None => (2, 0),
            }
        }
    }

    pub(super) fn bytes_of(&self, name: &str) -> Option<&[u8]> {
        match self.bodies.get(&fold(name)) {
            Some(Body::New(bytes)) => Some(bytes),
            Some(Body::Shared(bytes)) => Some(bytes),
            Some(Body::Gone) => None,
            None => self.pkg.part(name),
        }
    }

    /// The name of the part `name` names as the file or this save spelt it, which is the name it is written under (a lookup folds ASCII case, and
    /// the case a part arrived with is kept): `name` itself for a part that is not here. `key` is `name` folded, which the caller has made.
    pub(super) fn spelt(&self, key: &str, name: &str) -> String {
        self.present.get(key).and_then(|&at| self.order.get(at)).map_or_else(|| name.to_owned(), String::clone)
    }

    /// Puts `bytes` in the part `name`, new or not, and gives it the type `content_type` by an `Override` when one is given. A part that is here under another spelling
    /// keeps its own, in the lists of what the save did and in a row it is given.
    pub(super) fn set_part(&mut self, name: &str, bytes: Vec<u8>, content_type: Option<&str>) {
        let key = fold(name);
        let name = self.spelt(&key, name);
        if self.present.contains_key(&key) {
            if matches!(self.bodies.get(&key), Some(Body::Gone)) {
                self.removed.retain(|n| fold(n) != key);
                self.added_keys.insert(key.clone());
                self.added.push(name.clone());
            } else if !self.added_keys.contains(&key) {
                self.rewritten.push(name.clone());
            }
        } else {
            self.present.insert(key.clone(), self.order.len());
            self.order.push(name.clone());
            self.added_keys.insert(key.clone());
            self.added.push(name.clone());
        }
        self.bodies.insert(key, Body::New(bytes));
        if let Some(ct) = content_type {
            self.types.set_override(&name, ct);
        }
    }

    /// [`Plan::set_part`] for a part written from bytes the model holds: they are shared with the model and not copied.
    pub(super) fn set_shared_part(&mut self, name: &str, bytes: std::sync::Arc<[u8]>, content_type: Option<&str>) {
        self.set_part(name, Vec::new(), content_type);
        self.bodies.insert(fold(name), Body::Shared(bytes));
    }

    /// Takes a part out, with its relationships part and its `Override`.
    pub(super) fn remove_part(&mut self, name: &str) {
        if !self.alive(name) {
            return;
        }
        let key = fold(name);
        self.bodies.insert(key.clone(), Body::Gone);
        self.types.remove_override(name);
        self.rels.remove(&key);
        if self.added_keys.remove(&key) {
            self.added.retain(|n| fold(n) != key);
        }
        self.removed.push(self.spelt(&key, name));
        if !is_rels_part(name) {
            let own = rels_name(name);
            self.remove_part(&own);
        }
    }

    /// [`Plan::remove_part`] for many parts in one pass over the content types and the lists: the parts, their relationships parts and their
    /// `Override`s go. (One `remove_part` for each of tens of thousands of parts scans the content types once each.)
    pub(super) fn remove_parts(&mut self, names: &[String]) {
        let mut gone: std::collections::HashSet<String> = std::collections::HashSet::new();
        crate::work::parts(names.len());
        for name in names {
            let own = rels_name(name);
            for target in [name.as_str(), own.as_str()] {
                if !self.alive(target) {
                    continue;
                }
                let key = fold(target);
                self.bodies.insert(key.clone(), Body::Gone);
                self.rels.remove(&key);
                self.removed.push(self.spelt(&key, target));
                gone.insert(key);
            }
        }
        self.types.remove_overrides(&gone);
        if !self.added_keys.is_disjoint(&gone) {
            self.added.retain(|n| !gone.contains(&fold(n)));
            self.added_keys.retain(|key| !gone.contains(key));
        }
    }

    /// The relationships of `source` (`/` for the package), opened for editing.
    pub(super) fn rels_mut(&mut self, source: &str) -> R<&mut RelsTree> {
        let key = fold(source);
        if !self.rels.contains_key(&key) {
            let name = rels_name(source);
            let tree = match self.bytes_of(&name) {
                Some(bytes) => RelsTree::parse(&name, bytes)?,
                None => RelsTree::empty(&name),
            };
            self.rels.insert(key.clone(), tree);
        }
        self.rels.get_mut(&key).ok_or(WriteError::Mismatch("a relationships part was not kept"))
    }

    /// The next name for a new part of `walk`: `{dir}{stem}{n}{ext}` for the least `n` above the last one the walk gave that no part has and none
    /// has reserved. The walk goes up the numbers **once**, however many names it hands out (each number is tried once, so the tries are the parts
    /// made and the names in the way, and not that many for each part). `None` only if the numbers run out.
    pub(super) fn next_name(&self, walk: &mut NameWalk) -> Option<String> {
        loop {
            walk.n = walk.n.checked_add(1)?;
            let name = format!("{}{}{}{}", walk.dir, walk.stem, walk.n, walk.ext);
            crate::work::name_probe();
            let key = fold(&name);
            if !self.present.contains_key(&key) && !self.reserved.contains(&key) {
                return Some(name);
            }
        }
    }

    /// Names for `count` new parts in `dir` (with its trailing slash), in one walk up the numbers: the `count` least `n` no part has and none
    /// has reserved. Fewer than `count` come back only if the numbers run out.
    pub(super) fn fresh_names(&self, dir: &str, stem: &'static str, ext: &'static str, count: usize) -> Vec<String> {
        let mut walk = NameWalk::new(dir, stem, ext);
        let mut names = Vec::new();
        while names.len() < count {
            let Some(name) = self.next_name(&mut walk) else { break };
            names.push(name);
        }
        names
    }

    // ----------------------------------------------------------------------------------------------------------- layout

    fn layout(&mut self) -> R<()> {
        let original = |e| WriteError::Original(VsdxError::Package(e));
        let root_rels = self.pkg.rels("/").map_err(original)?;
        let Some(document) = first_target(&root_rels, &rel_type(VIS, "document")) else {
            return Err(WriteError::Original(VsdxError::NoDrawingParts("no relationship leads to a document part")));
        };
        if self.pkg.part(&document).is_none() {
            return Err(WriteError::Original(VsdxError::NoDrawingParts("the document relationship names a part the package does not have")));
        }
        let doc_rels = self.pkg.rels(&document).map_err(original)?;
        let exists = |p: Option<String>, pkg: &Package| p.filter(|n| pkg.part(n).is_some());
        self.pages_index = exists(first_target(&doc_rels, &rel_type(VIS, "pages")), &self.pkg);
        self.masters_index = exists(first_target(&doc_rels, &rel_type(VIS, "masters")), &self.pkg);
        self.base_page_parts = self.row_parts(
            self.pages_index.clone(),
            &self.base.pages.iter().map(|p| p.rel_id.as_deref().map(str::to_owned)).collect::<Vec<_>>(),
            "page",
        )?;
        self.base_master_parts = self.row_parts(
            self.masters_index.clone(),
            &self.base.masters.iter().map(|m| m.rel_id.as_deref().map(str::to_owned)).collect::<Vec<_>>(),
            "master",
        )?;
        self.root_rels = rows_of(&root_rels);
        self.document_rels = rows_of(&doc_rels);
        self.document_part = document;
        for (i, part) in self.base_master_parts.iter().enumerate() {
            if let (Some(part), Some(master)) = (part, self.base.masters.get(i)) {
                self.master_part.entry(master.id).or_insert_with(|| part.clone());
            }
        }
        Ok(())
    }

    /// The part each row of an index names, through the index's relationships: of the type that kind of row has, internal, and in the package.
    fn row_parts(&self, index: Option<String>, ids: &[Option<String>], word: &str) -> R<Vec<Option<String>>> {
        let Some(index) = index else { return Ok(vec![None; ids.len()]) };
        // An index whose relationships do not read, in a file that opened, is one the reader did not read either (its root was not the one it
        // should have, say): it has no rows in the model, and the save keeps it as bytes. A save that edits it is refused by `Mismatch` later.
        let Ok(rels) = self.pkg.rels(&index) else { return Ok(vec![None; ids.len()]) };
        let ty = rel_type(VIS, word);
        Ok(ids
            .iter()
            .map(|id| {
                let rel = rels.get(id.as_deref()?)?;
                (rel.ty == ty).then_some(())?;
                rel.target.clone().filter(|t| self.pkg.part(t).is_some())
            })
            .collect())
    }

    // ---------------------------------------------------------------------------------------------------------- variant

    /// The document part's type follows the variant asked for, and a macro project is never dropped, silently or at all, by a type
    /// that cannot hold one unless the caller chose to ([`WriteOptions::drop_macros`]), and then the file says so in words.
    ///
    /// Everything else a Save As between the six does is in the document part's `Override`. The two kinds that differ in what the file
    /// should hold are said: a stencil is used for its masters, and a stencil's pages have no parts, which a
    /// drawing or a template should, so a stencil written as one of those gets a part for each page that has none
    /// ([`Plan::parts_for_pages`]).
    fn variant(&mut self) -> R<()> {
        let current = self.pkg.content_type(&self.document_part).and_then(Variant::from_content_type);
        let Some(target) = self.opts.variant.or(current) else { return Ok(()) };
        let changing = Some(target) != current;
        if !target.macro_enabled {
            let found = self.macro_project()?;
            if !found.is_empty() {
                if self.opts.drop_macros {
                    self.drop_macros(found, target)?;
                } else if changing {
                    return Err(WriteError::MacroProject);
                }
            }
        }
        // A new drawing is the skeleton, a drawing, whatever it is written as.
        let from = if self.new_file { Some(Variant { kind: Kind::Drawing, macro_enabled: false }) } else { current };
        self.stencil_written = target.kind == Kind::Stencil;
        if self.stencil_written && !from.is_some_and(|v| v.kind == Kind::Stencil) {
            self.stencil_notes();
        }
        if !changing {
            return Ok(());
        }
        self.leaving_stencil = !self.new_file && current.is_some_and(|v| v.kind == Kind::Stencil) && target.kind != Kind::Stencil;
        let part = self.document_part.clone();
        self.types.set_override(&part, target.content_type());
        Ok(())
    }

    /// What a drawing or a template saved as a stencil should be told ([`stencil_notes`]).
    pub(super) fn stencil_notes(&mut self) {
        self.warnings.extend(stencil_notes(self.doc));
    }

    /// The macro project of the package: the relationships to it, from the package and from the document, the parts they reach, the signature
    /// parts the project's own relationships reach, and any other part whose content type is a VBA one (a part no relationship reaches is
    /// still VBA, and R18 lets only a macro-enabled type hold it).
    fn macro_project(&mut self) -> R<MacroProject> {
        let mut found = MacroProject::default();
        let sources: [(String, Vec<RelRow>); 2] =
            [("/".to_owned(), self.root_rels.clone()), (self.document_part.clone(), self.document_rels.clone())];
        for (source, rows) in &sources {
            for row in rows.iter().filter(|r| r.ty == VBA_PROJECT && !r.external) {
                found.rows.push((source.clone(), row.id.clone()));
                if let Some(part) = resolve(source, &row.target).filter(|p| self.alive(p)) {
                    found.add(part);
                }
            }
        }
        for project in found.parts.clone() {
            if !self.alive(&rels_name(&project)) {
                continue;
            }
            // A relationships part that does not read is not found out here: the project goes with it, and a signature part is found by its
            // content type below. (The save of a file that kept the project would never have read it.)
            let Ok(rels) = self.pkg.rels(&project) else { continue };
            for row in rels.items.iter().filter(|r| r.mode != diacraft_opc::TargetMode::External && r.ty.contains("/vbaProjectSignature")) {
                if let Some(part) = row.target.clone().filter(|p| self.alive(p)) {
                    found.add(part);
                }
            }
        }
        for name in &self.order {
            if self.alive(name) && !is_rels_part(name) && self.pkg.content_type(name).is_some_and(is_macro_type) {
                found.add(name.clone());
            }
        }
        let pages_and_masters = self.base_page_parts.iter().chain(self.base_master_parts.iter()).filter_map(Option::as_deref);
        for source in pages_and_masters.filter(|p| self.alive(p)) {
            let rows = match self.rels.get(&fold(source)) {
                Some(tree) => tree.rows(),
                None => match self.pkg.rels(source) {
                    Ok(rels) => rows_of(&rels),
                    Err(_) => continue,
                },
            };
            for row in rows.iter().filter(|r| !r.external) {
                if resolve(source, &row.target).is_some_and(|target| found.seen.contains(&fold(&target))) {
                    found.rows.push((source.to_owned(), row.id.clone()));
                }
            }
        }
        Ok(found)
    }

    /// Leaves the macro project out at the caller's choice: its relationships, its parts with their own relationships and types, and a warning in
    /// words that names the parts. The `Default` of `bin` stays, as every `Default` does.
    fn drop_macros(&mut self, found: MacroProject, target: Variant) -> R<()> {
        // Each source's rows go in one pass, and so do the parts: a package may hold tens of thousands of either.
        let mut sources: Vec<&str> = found.rows.iter().map(|(source, _)| source.as_str()).collect();
        sources.sort_unstable();
        sources.dedup();
        for source in sources {
            let ids: std::collections::HashSet<&str> = found.rows.iter().filter(|(s, _)| s == source).map(|(_, id)| id.as_str()).collect();
            self.rels_mut(source)?.remove_ids(&ids);
        }
        self.root_rels.retain(|r| r.ty != VBA_PROJECT);
        self.document_rels.retain(|r| r.ty != VBA_PROJECT);
        self.remove_parts(&found.parts);
        self.edited = true;
        // Only the names that are package structure are told (`part_label`: a part name can hold a person's words); the count says the rest.
        let n = found.parts.len();
        let shown: Vec<&str> = found.parts.iter().map(String::as_str).filter(|p| part_label("", p).as_ref() == *p).take(MACRO_NAMES_SHOWN).collect();
        let more = n.saturating_sub(shown.len());
        let names = match (shown.is_empty(), more > 0) {
            (_, false) => shown.join(", "),
            (true, true) => format!("{more} named by their owner"),
            (false, true) => format!("{} and {more} more", shown.join(", ")),
        };
        self.warnings.push(format!(
            "the macro project was left out of the new file, because a {} cannot hold one: {n} {} removed ({names})",
            target.kind_word(),
            if n == 1 { "part" } else { "parts" }
        ));
        self.macros_dropped = found.parts;
        Ok(())
    }

    /// A stencil written as a drawing or a template: a page row with no `Rel` gets a part, empty, with its relationship, so that no page of the
    /// new file is left without one (both schemas require the `Rel`, and only stencils are seen without it).
    fn parts_for_pages(&mut self) -> R<()> {
        if !self.leaving_stencil {
            return Ok(());
        }
        let Some(index) = self.pages_index.clone() else { return Ok(()) };
        let wanted: Vec<usize> = self
            .base
            .pages
            .iter()
            .enumerate()
            .filter(|(i, p)| p.rel_id.is_none() && self.base_page_parts.get(*i).is_some_and(Option::is_none))
            .map(|(i, _)| i)
            .collect();
        if wanted.is_empty() {
            return Ok(());
        }
        self.edited = true;
        self.rels_mut(&index)?;
        // The names and the ids of all the new parts, found in one pass each over what is there (a page at a time would try the names from the
        // first and collect the ids in use again for each, which is the square of the pages: the 1,000 the model takes at most were 500,500 tries).
        let names = self.fresh_names(folder_of(&index), "page", ".xml", wanted.len());
        let ids = self.rels.get(&fold(&index)).ok_or(WriteError::Mismatch("a relationships part was not kept"))?.next_ids(wanted.len());
        if names.len() < wanted.len() || ids.len() < wanted.len() {
            return Err(WriteError::Limit("no part name or relationship id was left for a page"));
        }
        let mut made: Vec<(usize, String, String)> = Vec::new();
        for ((place, part), id) in wanted.into_iter().zip(names).zip(ids) {
            self.reserved.insert(fold(&part));
            let rels = self.rels.get_mut(&fold(&index)).ok_or(WriteError::Mismatch("a relationships part was not kept"))?;
            rels.add(&id, &rel_type(VIS, "page"), &relative_target(&index, &part));
            made.push((place, id, part));
        }
        let (mut tree, _room) = build::open_tree(&index, self.bytes_of(&index), "Pages", "the pages part is not in the file")?;
        let sc = Scope::empty().enter(&tree.root);
        let rows: Vec<(usize, String)> = made.iter().map(|(place, id, _)| (*place, id.clone())).collect();
        patch::add_page_rels(&mut tree.root, &sc, &rows)?;
        let out = tree.bytes(&index)?;
        self.set_part(&index, out, None);
        for (place, _, part) in made {
            let content =
                new_content("PageContents", &ShapeList::default(), &Connects::default(), &diacraft_doc::Ext::<diacraft_doc::Kept>::default())?;
            self.set_part(&part, content.bytes(&part)?, Some(CT_PAGE));
            if let Some(slot) = self.base_page_parts.get_mut(place) {
                *slot = Some(part.clone());
            }
            if let Some(page) = self.base.pages.get(place) {
                self.page_part.insert(page.id, part);
            }
        }
        Ok(())
    }

    // --------------------------------------------------------------------------------------------------- document part

    /// The colour table, the font table, the styles and the document sheet of `visio/document.xml`.
    pub(super) fn document_part(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        // The unknown elements of the document, other than its Snap & Glue words, are written as the model has them (a change to them is the model's: a drawing another program
        // changed); the words alone are patched where they sit.
        let unknown = !self.new_file && !base.same_but_snap_words(doc);
        let changes = DocumentChanges {
            styles: base.styles != doc.styles,
            colors: base.colors != doc.colors,
            fonts: base.fonts != doc.fonts,
            sheet: base.sheet != doc.sheet,
            unknown,
            words: !unknown && base.snap_words() != doc.snap_words(),
        };
        if !changes.any() {
            return Ok(());
        }
        let name = self.document_part.clone();
        let bytes = self.bytes_of(&name);
        let (mut tree, _room) = build::open_tree(&name, bytes, "VisioDocument", "the document part is not in the file")?;
        // When only the words changed, the file's bytes are kept but for the text of the words (`settings::patch_bytes`).
        let original = changes.only_words().then(|| bytes.unwrap_or_default().to_vec());
        let sc = Scope::empty().enter(&tree.root);
        let before = original.as_ref().and_then(|_| settings::snapshot(&tree.root, &sc));
        let prefix = tree.root.prefix().to_owned();
        if !document::words(self, &mut tree, &sc, &prefix, doc, &changes)? {
            return Ok(());
        }
        if changes.unknown {
            document::unknown(&mut tree, &sc, doc)?;
        }
        if changes.colors {
            document::colors(&mut tree, &sc, &prefix, doc)?;
        }
        if changes.fonts {
            document::fonts(&mut tree, &sc, &prefix, doc)?;
        }
        if changes.styles {
            document::styles(&mut tree, &sc, &prefix, base, doc)?;
        }
        if changes.sheet {
            document::sheet(&mut tree, &sc, base, doc)?;
        }
        let kept = match (&original, &before) {
            (Some(bytes), Some(before)) => settings::patch_bytes(bytes, before, &sc, &doc.snap_words(), &tree.root),
            _ => None,
        };
        let out = match kept {
            Some(out) => out,
            None => tree.bytes(&name)?,
        };
        self.set_part(&name, out, None);
        self.edited = true;
        Ok(())
    }

    // --------------------------------------------------------------------------------------------------------- masters

    pub(super) fn masters(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let masters = Matched::by_id(base.masters.iter().map(|m| &**m), doc.masters.iter().map(|m| &**m), |m: &Master| m.id);
        let mut index_changed = masters.base.len() != masters.now.len();
        index_changed |= self.master_jobs(&masters)?;
        if index_changed {
            self.edited = true;
            self.masters_index_edit(&masters)?;
        }
        Ok(())
    }

    /// Makes an index part (`Pages` or `Masters`) that the file lacks: an empty one, the document's relationship to it, its type.
    pub(super) fn create_index(&mut self, folder: &str, stem: &'static str, root: &str, content_type: &str) -> R<String> {
        let dir = format!("{}{folder}/", folder_of(&self.document_part));
        let preferred = format!("{dir}{stem}.xml");
        // A part of the file may have the name with no relationship to it: it stays.
        let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
            preferred
        } else {
            self.fresh_names(&dir, stem, ".xml", 1).pop().ok_or(WriteError::Limit("no part name was left for an index"))?
        };
        let tree = Tree::new(skeleton::part_root(root, Vec::new()));
        let bytes = tree.bytes(&name)?;
        self.set_part(&name, bytes, Some(content_type));
        let document = self.document_part.clone();
        let rels = self.rels_mut(&document)?;
        let id = rels.next_id();
        rels.add(&id, &rel_type(VIS, folder), &relative_target(&document, &name));
        Ok(name)
    }

    /// Items of an index taken out, `(relationship Id, part)` each: their relationships, their parts, and what only they reached. **In one pass over each
    /// list**, however many items there are (a relationship removed, a part removed and a content type scanned for each of 1,000 pages is a million
    /// steps): the relationships by `Id` in one pass of the index's relationships, the parts and their types in one pass of the stream, and what the
    /// parts reached, a picture or an object, in a second pass for the ones nothing else reaches.
    pub(super) fn remove_items(&mut self, index: &str, items: &[(Option<String>, Option<String>)]) -> R<()> {
        let ids: std::collections::HashSet<&str> = items.iter().filter_map(|(id, _)| id.as_deref()).collect();
        if !ids.is_empty() {
            self.rels_mut(index)?.remove_ids(&ids);
        }
        // **A part that a row of the index still leads to stays**: two pages or two masters may name one part, and the one taken out takes its row and
        // leaves the part to the others, with what it reaches. The rows of the index are those left once the rows of the items taken out have gone, in one pass of them.
        let still_named: std::collections::HashSet<String> =
            self.rels_mut(index)?.rows().iter().filter(|r| !r.external).filter_map(|r| resolve(index, &r.target)).map(|t| fold(&t)).collect();
        // What their relationships reach, by kind: a picture or an embedded object may be dropped with them, but only when nothing else reaches it
        // A master, a page and every other target stay.
        let mut parts: Vec<String> = Vec::new();
        let mut candidates: Vec<String> = Vec::new();
        for part in items.iter().filter_map(|(_, part)| part.as_deref()).filter(|part| !still_named.contains(&fold(part))) {
            if self.alive(&rels_name(part)) {
                let tree = self.rels_mut(part)?;
                candidates.extend(
                    tree.rows()
                        .iter()
                        .filter(|r| !r.external && REMOVABLE_TARGETS.iter().any(|k| r.ty.ends_with(k)))
                        .filter_map(|r| resolve(part, &r.target)),
                );
            }
            parts.push(part.to_owned());
        }
        if parts.is_empty() {
            return Ok(());
        }
        self.remove_parts(&parts);
        if candidates.is_empty() {
            return Ok(());
        }
        let reached = self.all_targets()?;
        let mut seen = std::collections::HashSet::new();
        let unreached: Vec<String> =
            candidates.into_iter().filter(|t| !reached.contains(&fold(t)) && !self.keep.contains(&fold(t)) && seen.insert(fold(t))).collect();
        self.remove_parts(&unreached);
        Ok(())
    }

    /// Every part a relationship **of another part than `except`** reaches now, by folded name: what a part of DiaCraft's own may not be, if it is to be taken out.
    pub(super) fn targets_elsewhere(&mut self, except: &str) -> R<std::collections::HashSet<String>> {
        let own = fold(except);
        let names: Vec<String> = self.order.iter().filter(|n| self.alive(n) && is_rels_part(n)).cloned().collect();
        let mut out = std::collections::HashSet::new();
        for rels in names {
            let Some(source) = rels_source(&rels) else { continue };
            if fold(&source) == own {
                continue;
            }
            let rows = match self.rels.get(&fold(&source)) {
                Some(tree) => tree.rows(),
                None => match self.bytes_of(&rels) {
                    Some(bytes) => RelsTree::parse(&rels, bytes)?.rows(),
                    None => continue,
                },
            };
            out.extend(rows.iter().filter(|r| !r.external).filter_map(|r| resolve(&source, &r.target)).map(|t| fold(&t)));
        }
        Ok(out)
    }

    /// Every part some relationship reaches now, by folded name.
    pub(super) fn all_targets(&mut self) -> R<std::collections::HashSet<String>> {
        let names: Vec<String> = self.order.iter().filter(|n| self.alive(n) && is_rels_part(n)).cloned().collect();
        let mut out = std::collections::HashSet::new();
        for rels in names {
            let Some(source) = rels_source(&rels) else { continue };
            let rows = match self.rels.get(&fold(&source)) {
                Some(tree) => tree.rows(),
                None => match self.bytes_of(&rels) {
                    Some(bytes) => RelsTree::parse(&rels, bytes)?.rows(),
                    None => continue,
                },
            };
            out.extend(rows.iter().filter(|r| !r.external).filter_map(|r| resolve(&source, &r.target)).map(|t| fold(&t)));
        }
        Ok(out)
    }

    // ----------------------------------------------------------------------------------------------------------- pages

    pub(super) fn pages(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let pages = Matched::by_id(base.pages.iter().map(|p| &**p), doc.pages.iter().map(|p| &**p), |p: &Page| p.id);
        // **A page that went to another place among the pages the file has is a change of the index** (R52 when a Save As puts the background pages first): the rows of the pages
        // that stay are in the order of the model, and an index whose rows are all the same rows in another order is not the file's.
        let mut index_changed = pages.base.len() != pages.now.len() || pages_moved(&pages.places);
        let dressed = self.dress_pages(&pages)?;
        let (changed, touched) = self.page_jobs(&pages, &dressed)?;
        index_changed |= changed;
        if index_changed {
            self.edited = true;
            self.pages_index_edit(&pages.base, &pages.now, &pages.used)?;
        }
        for (part, before, now, back) in touched {
            self.sync_page_rels(&part, &before, &now, back)?;
        }
        self.sync_windows()
    }

    /// The pages index: rows added, taken out and changed, and the parts of the pages added.
    fn pages_index_edit(&mut self, b: &[&Page], n: &[&Page], used: &[bool]) -> R<()> {
        let doc = self.doc;
        let index = match self.pages_index.clone() {
            Some(index) => index,
            None if n.is_empty() => return Ok(()),
            None => {
                let name = self.create_index("pages", "pages", "Pages", CT_PAGES)?;
                self.pages_index = Some(name.clone());
                name
            }
        };
        self.rels_mut(&index)?;
        // **The rows of the pages that get a part of their own**: a row for every picture and object their shapes name, found before any page is taken out, so that a
        // copy whose source goes in this save keeps what it shows (`page_rows.rs`).
        let carried = self.carry_new_pages(n)?;
        // The pages taken out go in one pass: their relationships, their parts, their types and what only they reached.
        let gone: Vec<(Option<String>, Option<String>)> = used
            .iter()
            .enumerate()
            .filter(|(_, was_used)| !**was_used)
            .filter_map(|(i, _)| b.get(i).map(|old| (old.rel_id.as_deref().map(str::to_owned), self.base_page_parts.get(i).cloned().flatten())))
            .collect();
        self.remove_items(&index, &gone)?;
        let (mut tree, _room) = build::open_tree(&index, self.bytes_of(&index), "Pages", "the pages part is not in the file")?;
        let sc = Scope::empty().enter(&tree.root);
        let mut pending: Vec<(u32, String)> = Vec::new();
        // One walk up the names and one collection of the ids in use for all the pages made, as for masters.
        let mut names = NameWalk::new(folder_of(&index), "page", ".xml");
        let mut ids = self.rels_mut(&index)?.id_walk();
        let mut out_of_numbers = false;
        {
            let mut alloc = |p: &Page, is_new: bool| -> Option<String> {
                if !is_new && p.shapes.is_empty() && p.connects.is_empty() {
                    return None;
                }
                let (Some(part), Some(id)) = (self.next_name(&mut names), ids.next()) else {
                    out_of_numbers = true;
                    return None;
                };
                self.reserved.insert(fold(&part));
                let rels = self.rels.get_mut(&fold(&index))?;
                rels.add(&id, &rel_type(VIS, "page"), &relative_target(&index, &part));
                self.page_part.insert(p.id, part.clone());
                pending.push((p.id, part));
                Some(id)
            };
            patch::patch_pages(&mut tree.root, &sc, b, n, &mut alloc)?;
        }
        if out_of_numbers {
            return Err(WriteError::Limit("no part name or relationship id was left for a page"));
        }
        let out = tree.bytes(&index)?;
        self.set_part(&index, out, None);
        for (id, part) in &pending {
            let Some(page) = doc.page(*id) else { continue };
            let made = carried.get(id);
            let shapes = made.and_then(|c| c.shapes.as_ref()).unwrap_or(&page.shapes);
            let content = new_content("PageContents", shapes, &page.connects, &page.ext)?;
            self.set_part(part, content.bytes(part)?, Some(CT_PAGE));
            // The rows the shapes name come first, under the ids they name: the rows to the masters and the background are given ids of their own after them.
            if let Some(made) = made {
                self.write_carried(part, made)?;
            }
        }
        for (id, part) in &pending {
            let Some(page) = doc.page(*id) else { continue };
            let used: Vec<u32> = masters_used(&page.shapes).into_iter().collect();
            self.sync_page_rels(part, &[], &used, Some((None, page.back_page)))?;
        }
        Ok(())
    }

    /// The relationships of a page part that the model implies and the XML does not name:
    /// one to each master the page's shapes use, added for a master used now and not before and taken out for one used before and not now (the caller
    /// leaves out of `before` a master the page still names by `USE`); and the one to the background page.
    fn sync_page_rels(&mut self, part: &str, before: &[u32], now: &[u32], back: Background) -> R<()> {
        let master_ty = rel_type(VIS, "master");
        let page_ty = rel_type(VIS, "page");
        let mut wanted: Vec<(String, String, bool)> = Vec::new();
        for id in now {
            if !before.contains(id)
                && let Some(target) = self.master_part.get(id)
            {
                wanted.push((master_ty.clone(), target.clone(), true));
            }
        }
        for id in before {
            if !now.contains(id)
                && let Some(target) = self.master_part.get(id)
            {
                wanted.push((master_ty.clone(), target.clone(), false));
            }
        }
        if let Some((old, new)) = back {
            for (id, add) in [(old, false), (new, true)] {
                if let Some(target) = id.and_then(|id| self.page_part.get(&id)) {
                    wanted.push((page_ty.clone(), target.clone(), add));
                }
            }
        }
        if wanted.is_empty() {
            return Ok(());
        }
        let tree = self.rels_mut(part)?;
        for (ty, target, add) in wanted {
            let rows = tree.rows();
            let points = |r: &RelRow| r.ty == ty && !r.external && resolve(part, &r.target).is_some_and(|t| fold(&t) == fold(&target));
            if add {
                if !rows.iter().any(points) {
                    let id = tree.next_id();
                    tree.add(&id, &ty, &relative_target(part, &target));
                }
            } else {
                for row in rows.iter().filter(|r| points(r)) {
                    tree.remove(&row.id);
                }
            }
        }
        Ok(())
    }

    /// The windows part. A `Window` row that names a page or a master since taken out is dropped, and **the window settings the model holds
    /// are written into it**: each flag of the model's drawing window that the file's does not hold already is set where the file holds it,
    /// and nothing else of the part changes ([`diacraft_doc::WindowFlags::written`]; a part whose drawing window was dropped gains one, so the settings stay, and a part that held
    /// none, and so no settings, gains the model's drawing window). A drawing whose
    /// settings are those it was read with, and that was not cut, writes the part as it was: nothing is parsed. A model that holds no windows part sets nothing. A file
    /// with no windows part is given one, the model's, when the model holds one. A part that is not a `Windows` the writer can read keeps its bytes, and the save says so.
    fn sync_windows(&mut self) -> R<()> {
        let dropping = !(self.removed_pages.is_empty() && self.removed_masters.is_empty());
        if dropping {
            self.warnings.push("a page or master was removed; comments and published-page lists that name it are not edited".to_owned());
        }
        // The flags the model holds a value for. They are written where the model's differ from the file's as it was read, or where a cut may have taken the window that held them.
        let wanted = self.doc.window_flags().filter(|w| !w.is_empty());
        let setting = wanted.filter(|w| dropping || self.base.window_flags() != Some(*w));
        if !dropping && setting.is_none() {
            return Ok(());
        }
        let found =
            self.document_rels.iter().find(|r| r.ty == rel_type(VIS, "windows") && !r.external).and_then(|r| resolve(&self.document_part, &r.target));
        let Some(part) = found else { return self.add_windows(setting.is_some()) };
        let Some(bytes) = self.bytes_of(&part) else { return Ok(()) };
        let mut tree = match Tree::parse(&part, bytes) {
            Ok(tree) => tree,
            Err(e) if dropping => return Err(e),
            Err(_) => {
                self.warnings.push(
                    "the window's settings (grid, rulers, guides, connection points) were not saved: the file's windows part is not XML".to_owned(),
                );
                return Ok(());
            }
        };
        let mut changed = false;
        let (pages, masters) = (self.removed_pages.clone(), self.removed_masters.clone());
        let names = |el: &El, attr: &str, gone: &[u32]| el.attr(attr).and_then(|v| v.parse::<u32>().ok()).is_some_and(|id| gone.contains(&id));
        let cut = |w: &El| w.is("Window") && (names(w, "Page", &pages) || names(w, "Master", &masters));
        if dropping {
            let before = tree.root.children.len();
            tree.root.children.retain(|n| !matches!(n, Node::El(w) if cut(w)));
            changed = tree.root.children.len() != before;
        }
        if let Some(flags) = setting {
            if !tree.root.is("Windows") {
                self.warnings
                    .push("the window's settings (grid, rulers, guides, connection points) were not saved: the file's windows part has another root than Windows".to_owned());
            } else {
                let mut root = diacraft_sheetxml::passthrough::raw_element(&tree.root);
                // **A part that holds no drawing window** (it held no settings) is given the model's, the window of a new drawing's part that `window.settings.set` put in,
                // so that the file holds the window the model holds; but not one that names a page or a master taken out: its flags go into a window of their own.
                let model = self.doc.vsdx.as_ref().and_then(|v| v.windows.as_deref());
                let given = model
                    .and_then(|model| diacraft_doc::with_drawing_window(&root, model))
                    .filter(|given| !diacraft_sheetxml::passthrough::to_tree(given).children.iter().any(|n| matches!(n, Node::El(w) if cut(w))));
                let gained = given.is_some();
                if let Some(given) = given {
                    root = given;
                }
                let made = flags.written(&root);
                let set = made.is_some();
                if let Some(made) = made {
                    root = made;
                }
                if gained || set {
                    tree.root = diacraft_sheetxml::passthrough::to_tree(&root);
                    changed = true;
                    self.edited = true;
                }
            }
        }
        if changed {
            let out = tree.bytes(&part)?;
            self.set_part(&part, out, None);
        }
        Ok(())
    }

    /// A file with no windows part, whose model holds one with settings to write (`setting`): the model's part goes in, `windows.xml` beside the document part (or the next free
    /// name), with the document's relationship to it and its content type.
    fn add_windows(&mut self, setting: bool) -> R<()> {
        let held = self.doc.vsdx.as_ref().and_then(|v| v.windows.as_deref());
        let Some(held) = held.filter(|_| setting) else { return Ok(()) };
        let folder = folder_of(&self.document_part);
        let preferred = format!("{folder}windows.xml");
        let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
            preferred
        } else {
            self.fresh_names(folder, "windows", ".xml", 1).pop().ok_or(WriteError::Limit("no part name was left for the windows part"))?
        };
        self.reserved.insert(fold(&name));
        let bytes = Tree::new(diacraft_sheetxml::passthrough::to_tree(held)).bytes(&name)?;
        self.set_part(&name, bytes, Some(held::CT_WINDOWS));
        let document = self.document_part.clone();
        let target = relative_target(&document, &name);
        let rels = self.rels_mut(&document)?;
        let id = rels.next_id();
        rels.add(&id, &rel_type(VIS, "windows"), &target);
        self.edited = true;
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ page and master parts

    /// Patches the shapes and connects of a page or master part: `shapes` and `connects` are the (baseline, new) models.
    /// The patches of the parts of `jobs`, **made on up to [`Plan::threads`] threads** when there is more than one, and put in the plan in the order of the jobs: the first job that failed
    /// is the error, as it is when each is made as it is met. The trees of the parts in flight are held to `REWRITE_WINDOW`, each charged [`Rewrite::charge`] before it is made.
    fn rewrite_all(&mut self, jobs: Vec<Rewrite<'_>>) -> R<()> {
        const MISSING: WriteError = WriteError::Mismatch("a page or master part is not in the file");
        if self.threads <= 1 || jobs.len() < 2 {
            for job in jobs {
                let out = job.run(self.bytes_of(&job.part).ok_or(MISSING)?)?;
                self.put_patched(&job.part, out);
            }
            return Ok(());
        }
        let outs = {
            let mut work: Vec<(&Rewrite<'_>, &[u8])> = Vec::new();
            work.try_reserve_exact(jobs.len()).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))?;
            for job in &jobs {
                work.push((job, self.bytes_of(&job.part).ok_or(MISSING)?));
            }
            patch_together(self.threads, &work)?
        };
        for (job, out) in jobs.iter().zip(outs) {
            self.put_patched(&job.part, out);
        }
        Ok(())
    }

    /// A page or master part patched to `out`: **an edit when its bytes are not the part's**, and then written; a patch that changed nothing leaves the part as the file has it, and is
    /// no edit.
    fn put_patched(&mut self, part: &str, out: Vec<u8>) {
        if self.bytes_of(part).is_some_and(|held| held == out.as_slice()) {
            return;
        }
        self.edited = true;
        self.set_part(part, out, None);
    }

    // -------------------------------------------------------------------------------------------------------- properties

    pub(super) fn properties(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        // A change to a field of the properties is an edit like any other: the save stamps it.
        let fields_changed = !self.new_file && props_fields_differ(&base.props, &doc.props);
        // **So is a change to the custom properties, and it is known before the save decides what an edit does** (the thumbnail, the signature, the time of modification, the application's name):
        // the list to write is worked out here, and the writing of it is below.
        let custom = props::custom_to_write(&base.props, doc)?;
        if fields_changed || custom.is_some() {
            self.edited = true;
        }
        let root_part = |plan: &Plan<'_>, ty: String| {
            plan.root_rels.iter().find(|r| r.ty == ty && !r.external).and_then(|r| resolve("/", &r.target)).filter(|p| plan.alive(p))
        };
        // After an edit the thumbnail is stale. Both the part and its relationship go; its `Default` stays.
        if self.edited && !self.new_file {
            let ty = rel_type(PK, "thumbnail");
            if let Some(part) = root_part(self, ty.clone()) {
                let ids: Vec<String> = self.root_rels.iter().filter(|r| r.ty == ty).map(|r| r.id.clone()).collect();
                let rels = self.rels_mut("/")?;
                for id in ids {
                    rels.remove(&id);
                }
                self.remove_part(&part);
            }
        }
        // An edit makes a digital signature false. Its parts are kept, and the user is told.
        if self.edited && !self.new_file && self.root_rels.iter().any(|r| r.ty.ends_with("/digital-signature/origin")) {
            self.warnings.push("the file was digitally signed, and the signature no longer holds".to_owned());
        }
        self.patch_app_part(base, doc)?;
        self.patch_core_part(base, doc, fields_changed)?;
        self.write_custom(custom)?;
        Ok(())
    }

    /// The custom properties `list` names, written as the part's list: the part is made again from them, or made when the file has none (a part the model holds as bytes is not a list, and its
    /// list is empty on both sides, so it is not here).
    fn write_custom_list(&mut self, list: &[diacraft_doc::CustomProp]) -> R<()> {
        let list: Vec<&diacraft_doc::CustomProp> = list.iter().collect();
        let tree = {
            let _room = build::PartRoom::enter(0, 0);
            props::model_custom(&list, &props::CustomWrite { new_drawing: false, recalc: self.opts.recalc_document })?
        };
        match self.property_part(&rel_type(OD, "custom-properties"), CT_CUSTOM) {
            Some(part) => {
                if self.base.parts.iter().any(|held| held.format == Format::Vsdx && held.name.eq_ignore_ascii_case(&part)) {
                    return Err(WriteError::Mismatch("opaque custom properties cannot be replaced"));
                }
                let out = tree.bytes(&part)?;
                self.set_part(&part, out, None);
            }
            None => {
                self.add_property_part("custom", &rel_type(OD, "custom-properties"), CT_CUSTOM, tree)?;
            }
        }
        Ok(())
    }

    /// A property part of the kind `rel` names, made from `tree` under `/docProps/{stem}.xml`, or under a free name when the package holds a part of that name, with the package's
    /// relationship to it. **[`Plan::property_part`] does not find the part in this save** (it reads the relationships and content types the file had): a caller that needs it again has
    /// the tree it made.
    fn add_property_part(&mut self, stem: &'static str, rel: &str, content_type: &'static str, tree: Tree) -> R<()> {
        let preferred = format!("/docProps/{stem}.xml");
        let key = fold(&preferred);
        let part = if self.present.contains_key(&key) || self.reserved.contains(&key) {
            self.next_name(&mut NameWalk::new("/docProps/", stem, ".xml")).ok_or(WriteError::Limit("no name was left for a properties part"))?
        } else {
            preferred
        };
        let bytes = tree.bytes(&part)?;
        self.set_part(&part, bytes, Some(content_type));
        let rels = self.rels_mut("/")?;
        let id = rels.next_id();
        rels.add(&id, rel, part.trim_start_matches('/'));
        Ok(())
    }

    /// The property part of one kind (`props::property_part`, which the reader uses too): found through the package's relationships by its content type
    /// as well as by the relationship's type, so that an extended properties part hung under another properties relationship is the one that is named.
    fn property_part(&self, rel: &str, content_type: &str) -> Option<String> {
        let reached: Vec<(&str, String)> = self
            .root_rels
            .iter()
            .filter(|r| !r.external)
            .filter_map(|r| Some((r.ty.as_str(), resolve("/", &r.target)?)))
            .filter(|(_, part)| self.alive(part))
            .collect();
        let names: Vec<(&str, &str)> = reached.iter().map(|(ty, part)| (*ty, part.as_str())).collect();
        crate::parts::props::property_part(&names, rel, content_type, |part| self.pkg.content_type(part)).map(str::to_owned)
    }

    /// A property part's tree, to edit. A part that is not well-formed XML, or whose root is not `root`, is **not edited and not dropped**: the reader
    /// opens such a file (a warning, `properties_unreadable`), so the save must not refuse it, and replacing a part this crate cannot read would lose
    /// what it holds. The part stays as it was, and the save says so in words (its `Application` is then not this writer's).
    fn property_tree(&mut self, part: &str, root: &str) -> R<Option<Tree>> {
        let bytes = self.bytes_of(part).ok_or(WriteError::Mismatch("a property part is not in the file"))?;
        let why = match Tree::parse(part, bytes) {
            Ok(tree) if tree.root.is(root) => return Ok(Some(tree)),
            Ok(_) => "its root is not the one a property part has".to_owned(),
            Err(WriteError::Original(VsdxError::Xml { error, .. })) => format!("it is not usable XML ({})", error.class()),
            Err(e) => return Err(e),
        };
        // The name is told only when it is package structure (`part_label`): the part may be named by a person.
        self.warnings.push(format!("{} was kept as it was: {}", part_label("a property part", part), why));
        Ok(None)
    }

    // --------------------------------------------------------------------------------------------------------- the file

    pub(super) fn finish(mut self, limits: &Limits) -> R<Written> {
        self.write_edited_rels()?;
        let names: Vec<String> = self.order.iter().filter(|n| self.alive(n)).cloned().collect();
        let types_bytes = self.type_untyped_parts(&names)?;
        let out = self.write_package(&types_bytes, &names)?;
        let crate::read::ReadBack { doc: document, report: read_back, names: got } = self.baseline_of(&out, limits)?;
        // The names of the parts the check read (`ReadBack::names`, folded): the package is read once, and not a second time for its names.
        let mut wanted: Vec<String> = names.iter().map(|n| fold(n)).collect();
        let mut got = got;
        wanted.sort();
        got.sort();
        if wanted != got {
            return Err(WriteError::SelfCheck("the parts of the file are not the parts that were written".to_owned()));
        }
        let kept = names.iter().filter(|n| !matches!(self.bodies.get(&fold(n)), Some(Body::New(_) | Body::Shared(_)))).count();
        Ok(Written {
            bytes: out,
            document,
            read_back,
            warnings: self.warnings,
            rewritten: self.rewritten,
            added: self.added,
            removed: self.removed,
            kept,
            macros_dropped: self.macros_dropped,
            carried: self.carried_report,
            natively: self.natively_parts,
            unread_data_left_out: !self.unread_left.is_empty(),
            as_written: None,
        })
    }
}

/// What a drawing or a template saved as a stencil should be told: its pages stay in the file, and a stencil with no masters has
/// nothing to offer.
pub(super) fn stencil_notes(doc: &Document) -> Vec<String> {
    let mut notes = Vec::new();
    let with_shapes = doc.pages.iter().filter(|p| !p.shapes.is_empty()).count();
    if with_shapes > 0 {
        let (page, stays) = if with_shapes == 1 { ("page", "stays") } else { ("pages", "stay") };
        notes.push(format!(
            "saved as a stencil: the {with_shapes} {page} with shapes {stays} in the file, but a stencil offers its masters to other drawings, not its pages"
        ));
    }
    if doc.masters.is_empty() {
        notes.push("the stencil has no masters, so it offers no shapes to other drawings".to_owned());
    }
    notes
}

/// The error a check of the file just made gives: **a read that ran out of memory says so, in the words of a save** (the file was made, and what is left of the memory does not hold the check of it: the file
/// is not kept), and not that the file does not read, which it was never found not to. Any other failure is a file that does not read back.
pub(crate) fn read_back_failed(e: VsdxError) -> WriteError {
    match e {
        // The reader's budget, and the memory of the process running out while a part of the file is inflated (the container's `try_reserve`): both are a check the memory left does not hold.
        VsdxError::Limit { kind: crate::error::LimitKind::Memory, .. } | VsdxError::Package(diacraft_opc::OpcError::OutOfMemory { .. }) => {
            WriteError::Limit(
                "there is not enough memory left to check the file just made (it is as large as the parts and pictures it holds), so it was not kept",
            )
        }
        other => WriteError::SelfCheck(other.to_string()),
    }
}

pub(super) fn run(doc: &Document, bytes: &[u8], baseline: Option<&Document>, options: &WriteOptions, new_file: bool, threads: usize) -> R<Written> {
    let limits = Limits::default();
    // **The parts the model holds as bytes are the model's**: the file's entry of such a part, when it holds those bytes (its size and checksum), is not inflated into a
    // copy beside them, and the part the save writes is the model's bytes, which are the file's. The model holds every part it does not rebuild, so a copy of each, here
    // and in the check of the file made (`finish`), would hold every embedded object two or three times over where the save before it held it once.
    let known = Known::of(doc);
    let pkg = known.package(bytes, &limits.opc).map_err(|e| WriteError::Original(VsdxError::Package(e)))?;
    let owned;
    let base: &Document = match baseline {
        Some(b) => b,
        None => {
            let mut read_back = crate::read::read_back(bytes, &limits, &known).map_err(WriteError::Original)?.doc;
            if new_file {
                // The skeleton's font table is the model's table and the faces its cells name (`skeleton.rs`). What it holds beyond the model's
                // own is the writer's, not an edit of the caller's: the baseline says the table is the caller's, so that the table is not
                // rewritten to the caller's (shorter) one.
                read_back.fonts = doc.fonts.clone();
            }
            owned = read_back;
            &owned
        }
    };
    // (A drawing that was never saved and holds unknown elements of its document is the model writer's, `held::wanted`; the skeleton holds only the Snap & Glue words.)
    // **The page names are the ones the program that opens the file keeps** (`page_names.rs`): a page the file holds under its names is left as it is, and a page that is new or
    // renamed has the names that program would give, said in the save's warnings.
    let kept = crate::pages::names::keep_page_names(doc, Some(base));
    let doc = kept.as_ref().map_or(doc, |k| &k.doc);
    // **A language cell is written as the files hold one** (`plain_languages.rs`): a cell the file holds as it is stands, and one the edit wrote is the tag alone.
    let plain = crate::pages::plain_languages::plain_languages(doc, Some(base));
    let doc = plain.as_ref().map_or(doc, |p| p);
    // **The text of a `User` or `Field` row that DiaCraft made says `STR`** (`string_units.rs`): a cell the file holds with no unit stays so, whoever wrote the file,
    // so another program's cells are the same after every save. A drawing never saved was given the unit by `write_new`.
    let strung = (!new_file).then(|| crate::read::string_units::string_units_in_file(doc, base)).flatten();
    let doc = strung.as_ref().map_or(doc, |fitted| &fitted.doc);
    // The themes of a drawing that was never saved are added to the skeleton like any other (`themes.rs`).
    let mut plan = Plan::new(pkg, base, doc, options, new_file)?;
    if let Some(words) = kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::pages::names::KeptNames::words) {
        plan.warnings.push(words);
    }
    plan.threads = threads;
    plan.layout()?;
    plan.variant()?;
    plan.document_part()?;
    plan.themes()?;
    plan.comments()?;
    plan.validation()?;
    plan.masters()?;
    plan.parts_for_pages()?;
    let loose = plan.objects_back()?;
    plan.pages()?;
    plan.objects_gone(loose)?;
    plan.data_sets()?;
    plan.diacraft()?;
    plan.shape_data_sets()?;
    plan.properties()?;
    let mut written = plan.finish(&limits)?;
    // The forms above are what a save into a file wrote; a file made from a skeleton is a drawing written from the model alone, which asked for them itself.
    written.as_written = (!new_file && (kept.is_some() || plain.is_some() || strung.is_some())).then(|| doc.clone());
    Ok(written)
}

pub(super) fn rows_of(rels: &diacraft_opc::Rels) -> Vec<RelRow> {
    rels.items
        .iter()
        .map(|r| RelRow {
            id: r.id.clone(),
            ty: r.ty.clone(),
            target: r.target.clone().unwrap_or_else(|| r.target_raw.clone()),
            external: r.mode == diacraft_opc::TargetMode::External,
        })
        .collect()
}

/// The first internal relationship of `ty`: its target part.
fn first_target(rels: &diacraft_opc::Rels, ty: &str) -> Option<String> {
    rels.items.iter().find(|r| r.ty == ty && r.target.is_some()).and_then(|r| r.target.clone())
}

/// Whether the fields of the properties that the file's property parts say differ: all but the two times (a save stamps them) and the custom properties (their own list).
fn props_fields_differ(a: &diacraft_doc::DocProps, b: &diacraft_doc::DocProps) -> bool {
    let fields = |p: &diacraft_doc::DocProps| diacraft_doc::DocProps { created: None, modified: None, custom: Vec::new(), ..p.clone() };
    fields(a) != fields(b)
}

/// The unknown elements of the document part made the model's: every child that is none of the four the model types goes, and the model's own are put back after as many of the typed ones as they
/// followed. A part that has its words patched is not here (the words are in the model's `DocumentSettings`).
fn replace_unknown(root: &mut El, sc: &Scope, doc: &Document) -> R<()> {
    // What the model keeps is taken from the room of the part before it is made: a model that keeps more than a part may hold is refused in words.
    build::take_kept(&[&doc.passthrough])?;
    let (mut colors, mut fonts, mut styles, mut sheet) = (false, false, false, false);
    let mut typed: Vec<Node> = Vec::new();
    for node in std::mem::take(&mut root.children) {
        let Node::El(child) = &node else { continue };
        let csc = sc.enter(child);
        let seen = if csc.is(child, "Colors") {
            &mut colors
        } else if csc.is(child, "FaceNames") {
            &mut fonts
        } else if csc.is(child, "StyleSheets") {
            &mut styles
        } else if csc.is(child, "DocumentSheet") {
            &mut sheet
        } else {
            continue;
        };
        if !*seen {
            *seen = true;
            typed.push(node);
        }
    }
    root.children = diacraft_sheetxml::build::weave(typed, &[&doc.passthrough]);
    Ok(())
}

/// A page or master part for a page or master the edit added: the shapes and the connects, in the standard root, **with what the item keeps of its part** (its slot's entries for the root,
/// the `Shapes` and the `Connects`: the nodes beside the shapes and the rows, and the prefixes the root declared for them), as the model writer writes them (`model.rs`). A master brought from a
/// stencil keeps those (`Master::leave_package`), and a part written without them would lose them; an item with none is the part it always was.
fn new_content<T: Default + Clone + PartialEq>(root: &str, shapes: &ShapeList, connects: &Connects, ext: &Ext<T>) -> R<Tree> {
    // A derived record is never written.
    let connects = &connects.written();
    let _room = build::PartRoom::enter(0, 0);
    let (root_kept, shapes_kept, connects_kept) = (rest_of(ext, root), rest_of(ext, "Shapes"), rest_of(ext, "Connects"));
    let _r = build::ForeignR::enter(root_kept);
    let mut children = Vec::new();
    if !shapes.is_empty() || shapes_kept.is_some() {
        children.push(Node::El(build::shapes_el_with(shapes, 0, shapes_kept)?));
    }
    if !connects.is_empty() || connects_kept.is_some() {
        children.push(Node::El(build::connects_el_with(connects, connects_kept)?));
    }
    Ok(Tree::new(model::root_el(root, true, children, root_kept)?))
}

/// The `ID` of each master the shapes of a part use, nested shapes too.
pub(super) fn masters_used(list: &ShapeList) -> BTreeSet<u32> {
    list.walk().filter_map(|(shape, _)| shape.master).collect()
}

/// Whether the pages that stay are in another order than the file has them: `matched[j]` is the place in the baseline of the `j`th page of the model, when it had one. True when a page that
/// stays comes after one that stood after it in the file (`matched` is not rising); a page that is new or gone says nothing of the order of the others.
pub(super) fn pages_moved(matched: &[Option<usize>]) -> bool {
    let mut reached = 0usize;
    for place in matched.iter().flatten() {
        if *place < reached {
            return true;
        }
        reached = *place;
    }
    false
}
