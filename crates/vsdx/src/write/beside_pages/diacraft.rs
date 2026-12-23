//! The DiaCraft solution part in a save: `Document::diacraft` is its `Data` element, and the data of the
//! other format rides beside it (`carry.rs`).
//!
//! A save writes the part when what the model holds differs from what the file carried. A file that has the part gets the model's `Data` in the place
//! of its own, and everything else of the part stays; a file that has none gets the part, its `Solution` row, and the index when it has none (the
//! table). A part left with no data is taken out with its relationship, its content type and its row. The bytes of the other format go into
//! parts of DiaCraft's own, `/diacraft/blob<n>.<ext>`, each linked from the solution part. Another writer's solutions are never read or changed:
//! the index gains a row and nothing else, and is written from its tree. A part the writer cannot use is kept as it is, with a warning, and never
//! fails the save (`Plan::diacraft` lists the cases). The part is written with no XML declaration, here and in `from_model/model.rs`.

mod ownership;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};

use crate::carry::{BLOB_REL_TYPE, Built, PicturePlace, SolutionFacts};
use crate::report::Variant;

use crate::limits::Limits;
use crate::ns::{Scope, ScopeExt, VIS, rel_type};
use crate::write::trees::build::element;
use crate::write::trees::parts::{CT_SOLUTION, CT_SOLUTIONS, Tree, folder_of, relative_target};
use crate::write::{Plan, R, WriteError};
use ownership::Ownership;

/// What the file holds of a solution: DiaCraft's, or the shape data sets'.
pub(in crate::write) enum Held {
    /// A part the writer can use: the index and the relationship that reach it, and its name.
    Part { index: String, rel_id: String, part: String },
    /// The file has a solutions package or a `Solution` of the name that the writer cannot use, and why.
    Unusable(String),
    /// No `Solution` of the name; the index to put the row in when the file has a usable one, else none (it is made).
    None(Option<String>),
}

impl Plan<'_> {
    /// Whether the type this save writes allows a macro project: the type asked for, else the type the file has.
    fn target_macros(&self) -> bool {
        let current = self.pkg.content_type(&self.document_part).and_then(Variant::from_content_type);
        self.opts.variant.or(current).is_some_and(|v| v.macro_enabled)
    }

    /// Writes the DiaCraft data of the model, and the data of the other format that it carries, when either differs from what the file carried.
    ///
    /// **What the writer cannot use is kept as it is, with a warning, and the save never fails for it**; the options the model holds are then not
    /// saved. That is a solutions index that is not XML, has another root, or whose relationships do not read; a `Solution` named `DiaCraft` not in
    /// the form of R27; a part over the size the reader reads; a part whose own relationships do not read; another part's relationships that do not
    /// read, which the reader takes to name a part of DiaCraft's (the part is then patched as it is, gets no items, and no part of DiaCraft's own is
    /// taken out); and a part whose `Data` the reader did not keep (no `version`, or the document could not afford its items: the model has none to
    /// compare, so the writer does not replace what it did not read).
    ///
    /// **The other format's items are written when the part holds nothing but the `Data` and the relationships to DiaCraft's own parts**: the part
    /// is DiaCraft's then, and is made again as a whole whenever what it carries differs from what the file carried. A part that holds anything else
    /// (another program's content beside the `Data`) is patched as before, gets no items, and the save says so. A save with no data of either kind
    /// left takes the part, its parts and its row out.
    ///
    /// **No XML declaration**: the solution parts of the files the VSDX application writes have none,
    /// and it logs an invalid parameter for one that starts with a declaration. A part that has one loses it when a save writes the part
    /// again; what else stands before the root, a byte order mark or a comment, stays. A save with nothing of DiaCraft's data to write leaves the
    /// part's bytes as they are. The reader takes the part with the declaration or without it.
    pub(in crate::write) fn diacraft(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        // What rides: the items and the bytes of the model, and of the model the file was read as. The part is written when either differs.
        let natively = self.natively();
        self.natively_parts = natively.part_names(doc);
        let rule = crate::carry::MacroRule::of(self.target_macros(), self.opts.drop_macros);
        let mut now = crate::carry::build(doc, rule, &natively)?;
        self.warnings.append(&mut now.warnings);
        self.macros_dropped.append(&mut now.macros_dropped);
        let writable = doc.diacraft.as_deref().is_none_or(|d| crate::carry::data_version(d) == Some(diacraft_doc::DIACRAFT_VERSION));
        if !now.items.is_empty() && !writable {
            self.warnings.push("data of the other format that this drawing carries was not saved: the file's DiaCraft data is of a version this build does not read, and is kept as it is".to_owned());
            now = Built::default();
        }
        self.carried_report = crate::write::Carried { items: now.items.len(), parts: now.blobs.len(), macros: now.macros, objects: now.objects };
        let mut before = crate::carry::build(base, crate::carry::MacroRule::Carry, &crate::carry::Natively::default()).unwrap_or_default();
        // A picture new to this save has its PNG in the part made for it, and every other shows the part the file's shape of that place shows, whatever name the drawing's
        // picture was read with (a picture new to an earlier save keeps the name it came with): the items are named so before they are compared.
        if now.has_pictures() || before.has_pictures() {
            let held = picture_parts(base);
            now.name_pictures(|place, media| self.new_picture_part(media).or_else(|| held.get(&place).cloned()));
            before.name_pictures(|place, _| held.get(&place).cloned());
        }
        if base.diacraft == doc.diacraft && crate::carry::same(&now, &before) {
            return Ok(());
        }
        self.edited = true;
        match self.held_solution("DiaCraft") {
            Held::Part { index, rel_id, part } => self.patch_diacraft(&index, &rel_id, &part, now),
            Held::None(index) => {
                if doc.diacraft.is_none() && now.items.is_empty() {
                    return Ok(());
                }
                self.add_diacraft(index, now)
            }
            Held::Unusable(why) => {
                if doc.diacraft.is_some() || !now.items.is_empty() {
                    self.not_saved(&why);
                }
                Ok(())
            }
        }
    }

    /// Says in a warning that the model's DiaCraft data was not written, and why.
    fn not_saved(&mut self, why: &str) {
        self.warnings.push(format!("DiaCraft's own settings (the Snap and Glue options with no flag in the file) were not saved: {why}"));
    }

    /// Says in a warning that the data of the other format was not carried, and why.
    fn items_not_carried(&mut self, built: &Built, why: &str) {
        if !built.items.is_empty() {
            self.warnings.push(format!("data of the other format that this drawing carries was not saved: {why}"));
        }
    }

    /// The solutions index of the file, if it has one that is there, or the one this save made.
    fn solutions_index(&self) -> Option<String> {
        if let Some(made) = self.solutions_made.as_ref().filter(|made| self.alive(made)) {
            return Some(made.clone());
        }
        let ty = rel_type(VIS, "solutions");
        self.document_rels.iter().find(|r| r.ty == ty && !r.external).map(|r| r.target.clone()).filter(|t| self.alive(t))
    }

    /// The part of the `Solution` named `name`, through the index's relationships. Nothing here fails: a package the writer cannot read is `Unusable`.
    pub(in crate::write) fn held_solution(&mut self, name: &str) -> Held {
        let unusable = |why: &str| Held::Unusable(why.to_owned());
        let Some(index) = self.solutions_index() else { return Held::None(None) };
        let Some(bytes) = self.bytes_of(&index) else { return Held::None(None) };
        let Ok(tree) = Tree::parse(&index, bytes) else { return unusable("the file's solutions index is not XML") };
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Solutions") {
            return unusable("the file's solutions index has another root than Solutions");
        }
        let row = tree.root.elements().find(|e| sc.enter(e).is(e, "Solution") && e.attr("Name") == Some(name));
        let rel_id = row.and_then(|row| {
            let rsc = sc.enter(row);
            row.elements().find_map(|e| rsc.enter(e).rel_id(e)).map(str::to_owned)
        });
        // The relationships of the index must read for a row to be added to it or followed.
        let Ok(rels) = self.rels_mut(&index) else { return unusable("the relationships of the file's solutions index do not read") };
        let rows = rels.rows();
        match (row, rel_id) {
            (None, _) => Held::None(Some(index)),
            (Some(_), None) => Held::Unusable(format!("the file's solution named {name} has no relationship")),
            (Some(_), Some(rel_id)) => {
                let part = rows.iter().find(|r| r.id == rel_id && !r.external).and_then(|r| resolve(&index, &r.target));
                match part {
                    Some(part) if self.alive(&part) => Held::Part { index, rel_id, part },
                    _ => Held::Unusable(format!("the file's solution named {name} leads to no part")),
                }
            }
        }
    }

    /// The names a fresh part of DiaCraft's own may take: `/diacraft/blob<n>.<ext>` for the least `n` after `walk` that no part has and none has reserved.
    fn blob_name(&mut self, walk: &mut u32, ext: &str) -> R<String> {
        loop {
            *walk = walk.checked_add(1).ok_or(WriteError::Limit("no part name was left"))?;
            let name = format!("{}blob{}.{ext}", crate::carry::BLOB_DIR, walk);
            crate::work::name_probe();
            let key = fold(&name);
            if !self.present.contains_key(&key) && !self.reserved.contains(&key) {
                self.reserved.insert(key);
                return Ok(name);
            }
        }
    }

    /// Makes the parts of DiaCraft's own that the solution part `part` names, one for each byte string `built` carries, with the relationships from `part` to them: the `Id` of each is the one
    /// the document item names it by. The bytes are the model's, shared and not copied.
    fn add_blobs(&mut self, part: &str, built: &mut Built) -> R<Vec<String>> {
        if built.blobs.is_empty() {
            return Ok(Vec::new());
        }
        let ids = self.rels_mut(part)?.next_ids(built.blobs.len());
        if ids.len() < built.blobs.len() {
            return Err(WriteError::Limit("no relationship id was left for a part of the data of the other format"));
        }
        let mut walk = 0u32;
        for (blob, id) in built.blobs.iter().zip(&ids) {
            let ext = diacraft_sheetxml::model::blob_extension(&blob.media_type);
            let name = self.blob_name(&mut walk, ext)?;
            self.rels_mut(part)?.add(id, BLOB_REL_TYPE, &relative_target(part, &name));
            self.set_shared_part(&name, Arc::clone(&blob.bytes), Some(crate::carry::content_type_of(&blob.media_type)));
            self.carried_blobs.push((name, Arc::clone(&blob.bytes)));
        }
        built.name_blobs(&ids);
        Ok(ids)
    }

    /// Replaces the `Data` element of the part `part` (`None` takes it out, and a part left holding nothing goes with its row).
    fn patch_diacraft(&mut self, index: &str, rel_id: &str, part: &str, mut built: Built) -> R<()> {
        let limit = Limits::default().max_solution_part_bytes;
        let doc = self.doc;
        let wanted = doc.diacraft.is_some() || !built.items.is_empty();
        // The reader reads no part over this size, so the model holds nothing of one; the writer does not replace what the reader did not read.
        let Some(mut tree) = self.diacraft_tree(part, limit, wanted)? else { return Ok(()) };
        let sc = Scope::empty().enter(&tree.root);
        let at = tree.root.children.iter().position(|n| is_data(&sc, n));
        // The part is DiaCraft's when it holds nothing but the `Data` and the relationships to the parts of DiaCraft's own: then the items ride in it, and it is made again whole.
        let only_data = tree.root.elements().count() == 1 && at.is_some();
        // The relationships of the part, which a package may hold in a form that does not read (another root: the reader holds such a part as the bytes it is, and says so). **A part whose
        // relationships do not read is left as it is, in words, as a part that is not XML is** (the save was refused as `Mismatch` for a file that opened).
        // **A relationship of the type of DiaCraft's parts is DiaCraft's only when it leads to a part under `/diacraft/` that no other relationship of the package names**: a row that leads to
        // a page, a master or the document (or to a part a page also names) is not, and the part it leads to is never taken out by this save.
        // The relationships of every other part are read to know what else names a part of DiaCraft's own. **One that does not read may name any of them**: no part is taken out then, and the
        // part is patched as it is, with no items, and the save says why.
        let Some(ownership) = self.diacraft_ours(part, only_data, wanted) else { return Ok(()) };
        // A `Data` of the file that the model does not hold, with settings in it, was not kept by the reader (it has no `version`, or the document could not afford it): it is not ours
        // to replace or to take out. A `Data` of items alone is held as none: the items are the carrier's.
        if self.unread_settings(&tree, at, &sc, wanted) {
            return Ok(());
        }
        self.diacraft_parts(part, &ownership, &mut built)?;
        let (data, _) = crate::carry::data_element(doc.diacraft.as_deref(), &built)?;
        let wanted = data.is_some();
        match (at, data) {
            (Some(at), Some(data)) => {
                if let Some(slot) = tree.root.children.get_mut(at) {
                    *slot = Node::El(data);
                }
            }
            (Some(at), None) => {
                tree.root.children.remove(at);
            }
            (None, Some(data)) => tree.root.children.push(Node::El(data)),
            (None, None) => return Ok(()),
        }
        if !wanted && holds_nothing(&tree.root) {
            return self.remove_solution(index, rel_id, part, "DiaCraft");
        }
        // The part is written with no XML declaration, as the solution parts of the files the VSDX application writes are; one the file had loses it here, since the part is written again.
        tree.drop_declaration();
        let out = tree.bytes(part)?;
        if out.len() as u64 > limit {
            return Err(WriteError::Limit("the DiaCraft data would make a part larger than DiaCraft reads"));
        }
        self.diacraft_written = true;
        self.set_part(part, out, None);
        Ok(())
    }

    /// The part's tree, parsed and checked to be a `SolutionXML` named `DiaCraft`, or `None` when the part is over the size read, not XML or another root (and the save says so).
    fn diacraft_tree(&mut self, part: &str, limit: u64, wanted: bool) -> R<Option<Tree>> {
        let Some(bytes) = self.bytes_of(part) else { return Err(WriteError::Mismatch("the DiaCraft part is not in the file")) };
        if bytes.len() as u64 > limit {
            if wanted {
                self.not_saved("the file's DiaCraft part is larger than DiaCraft reads");
            }
            return Ok(None);
        }
        let Ok(tree) = Tree::parse(part, bytes) else {
            if wanted {
                self.not_saved("the file's DiaCraft part is not XML");
            }
            return Ok(None);
        };
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "SolutionXML") || tree.root.attr("Name") != Some("DiaCraft") {
            if wanted {
                self.not_saved("the file's solution named DiaCraft is not a SolutionXML named DiaCraft");
            }
            return Ok(None);
        }
        Ok(Some(tree))
    }

    /// The part's relationship rows, whether the part is DiaCraft's, and whether another relationships part that does not read may name a part of DiaCraft's. `None` when the part's own
    /// relationships do not read (and the save says so).
    fn diacraft_ours(&mut self, part: &str, only_data: bool, wanted: bool) -> Option<Ownership> {
        let rows = match self.rels_mut(part) {
            Ok(tree_rels) => tree_rels.rows(),
            Err(_) => {
                if wanted {
                    self.not_saved("the relationships of the file's DiaCraft part do not read");
                }
                return None;
            }
        };
        let targets: Vec<Option<String>> = rows.iter().map(|r| resolve(part, &r.target)).collect();
        let well_formed = rows
            .iter()
            .zip(&targets)
            .all(|(r, t)| r.ty == crate::carry::BLOB_REL_TYPE && !r.external && t.as_deref().is_some_and(crate::carry::is_blob_target));
        let mut others_unreadable = false;
        let named_elsewhere = only_data
            && well_formed
            && !rows.is_empty()
            && match self.targets_elsewhere(part) {
                Ok(elsewhere) => targets.iter().flatten().any(|t| elsewhere.contains(&fold(t))),
                Err(_) => {
                    others_unreadable = true;
                    true
                }
            };
        let ours = crate::carry::solution_is_ours(SolutionFacts { only_data, well_formed, no_rows: rows.is_empty(), named_elsewhere });
        Some(Ownership { rows, ours, others_unreadable })
    }

    /// Whether a `Data` of the part that the model does not hold states settings, so that the part is left as it is (and the save says so).
    fn unread_settings(&mut self, tree: &Tree, at: Option<usize>, sc: &Scope, wanted: bool) -> bool {
        if let Some(at) = at
            && self.base.diacraft.is_none()
        {
            let settings = match tree.root.children.get(at) {
                Some(Node::El(data)) => {
                    let dsc = sc.enter(data);
                    let known: std::collections::HashSet<usize> = crate::carry::known_items(data, &dsc).iter().map(|(i, _)| *i).collect();
                    data.attr_local("version") != Some(diacraft_doc::DIACRAFT_VERSION)
                        || data.children.iter().enumerate().any(|(i, n)| !known.contains(&i) && matches!(n, Node::El(_)))
                }
                _ => false,
            };
            if settings {
                if wanted {
                    self.not_saved("the file's DiaCraft data was not read (it states no version, or is too large to keep), and is left as it is");
                }
                return true;
            }
        }
        false
    }

    /// Replaces the parts of DiaCraft's own that the file had with the model's, or leaves the part as it is and says why.
    fn diacraft_parts(&mut self, part: &str, ownership: &Ownership, built: &mut Built) -> R<()> {
        if !ownership.ours {
            let why = if ownership.others_unreadable {
                "a relationships part of the file does not read, and it may name a part of DiaCraft's"
            } else {
                "the file's DiaCraft part holds more than DiaCraft's data"
            };
            self.items_not_carried(built, why);
            *built = Built::default();
            return Ok(());
        }
        // The parts of DiaCraft's own the file had go, and the model's are made: the part is whole again.
        let old: Vec<(Option<String>, Option<String>)> = ownership.rows.iter().map(|r| (Some(r.id.clone()), resolve(part, &r.target))).collect();
        if !old.is_empty() {
            self.remove_items(part, &old, &Default::default())?;
        }
        self.add_blobs(part, built)?;
        if built.blobs.is_empty() && self.rels_mut(part)?.rows().is_empty() {
            // No relationship is left: the part has no relationships part.
            self.rels.remove(&fold(part));
            self.remove_part(&crate::write::rels_name(part));
        }
        Ok(())
    }

    /// Takes the part of the solution named `name` out: its relationship, its content type, its row in the index, and the index with the document's relationship to it when no row is
    /// left (another writer's rows, if there are any, stay).
    pub(in crate::write) fn remove_solution(&mut self, index: &str, rel_id: &str, part: &str, name: &str) -> R<()> {
        let bytes = self.bytes_of(index).ok_or(WriteError::Mismatch("the solutions index is not in the file"))?;
        let mut tree = Tree::parse(index, bytes)?;
        let sc = Scope::empty().enter(&tree.root);
        let ours = tree.root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, "Solution") && e.attr("Name") == Some(name)));
        // A `Solution` row that stays and names the same relationship keeps it, and so the part.
        let others = tree.root.children.iter().enumerate().filter(|(at, _)| Some(*at) != ours).filter_map(|(_, node)| match node {
            Node::El(e) if sc.enter(e).is(e, "Solution") => Some(e),
            _ => None,
        });
        let staying = others.filter_map(|row| row.elements().find_map(|e| sc.enter(row).enter(e).rel_id(e))).collect();
        // The part, its relationships part and its `Override` go through the writer's own removal, which edits the content types stream at those
        // rows and nowhere else.
        // A relationships part that does not read may name the part, and a solution never makes a save fail (`Plan::diacraft`): the part then stays.
        let part = self.targets_elsewhere(index).is_ok().then(|| part.to_owned());
        self.remove_items(index, &[(Some(rel_id.to_owned()), part)], &staying)?;
        if let Some(at) = ours {
            tree.root.children.remove(at);
        }
        // The index goes only when it holds **nothing** else: no other `Solution` row, no other element, comment or instruction of another writer, and no
        // relationship left (it went when no other `Solution` row was left, with whatever else it held).
        let relationships_left = !self.rels_mut(index)?.rows().is_empty();
        if relationships_left || !holds_nothing(&tree.root) {
            let out = tree.bytes(index)?;
            self.set_part(index, out, None);
            return Ok(());
        }
        // Nothing is left: the index goes, and the relationship the document had to it.
        let ty = rel_type(VIS, "solutions");
        let id = self.document_rels.iter().find(|r| r.ty == ty && !r.external).map(|r| r.id.clone());
        self.remove_part(index);
        if let Some(id) = id {
            let document = self.document_part.clone();
            self.rels_mut(&document)?.remove(&id);
        }
        Ok(())
    }

    /// Makes the part: the solutions index if the file has none, the row for DiaCraft in it, and the part with its relationship and its type, and the parts of DiaCraft's own it names.
    fn add_diacraft(&mut self, index: Option<String>, mut built: Built) -> R<()> {
        // The part first, so that one too large is refused before the index is touched. The relationships of a part made new are numbered from `rId1`, in the order of the blobs.
        let provisional: Vec<String> = (1..=built.blobs.len()).map(|n| format!("rId{n}")).collect();
        built.name_blobs(&provisional);
        let (data, _) = crate::carry::data_element(self.doc.diacraft.as_deref(), &built)?;
        let Some(data) = data else { return Ok(()) };
        let part_root = element("SolutionXML", vec![("Name".to_owned(), "DiaCraft".to_owned())], vec![Node::El(data)]);
        let part_bytes = Tree::bare(part_root).bytes("the DiaCraft part")?;
        if part_bytes.len() as u64 > Limits::default().max_solution_part_bytes {
            return Err(WriteError::Limit("the DiaCraft data would make a part larger than DiaCraft reads"));
        }
        // The name first, so that a file whose numbers have run out gets no index with no row.
        let Some(part) = self.solution_part_name(index.as_deref()) else {
            self.not_saved("the file has no free name for the part");
            return Ok(());
        };
        let (index, rel_id) = self.link_solution(index, &part)?;
        // The parts of DiaCraft's own, with the relationships from the new part: the `Id`s are the ones the data names.
        let ids = self.add_blobs(&part, &mut built)?;
        if ids != provisional {
            return Err(WriteError::Mismatch("the relationships of the new DiaCraft part were not numbered as planned"));
        }
        self.add_solution_row(&index, rel_id, "DiaCraft")?;
        // The part: `SolutionXML Name="DiaCraft"` in no namespace.
        self.diacraft_written = true;
        self.set_part(&part, part_bytes, Some(CT_SOLUTION));
        Ok(())
    }

    /// The next free name of a solution part, in the folder of the index, or of the one the file would get.
    pub(in crate::write) fn solution_part_name(&self, index: Option<&str>) -> Option<String> {
        let dir = match index {
            Some(index) => folder_of(index).to_owned(),
            None => format!("{}solutions/", folder_of(&self.document_part)),
        };
        self.fresh_names(&dir, "solution", ".xml", 1).into_iter().next()
    }

    /// The relationship from the solutions index (made when the file has none) to the new part `part`: → the index and the relationship's `Id`.
    pub(in crate::write) fn link_solution(&mut self, index: Option<String>, part: &str) -> R<(String, String)> {
        // The index (when the file has none), the part and their types are made by the writer's own calls (`create_index`, `set_part`), which add the rows to
        // the content types stream after the file's own rows and leave every other byte of it as it was.
        let index = match index {
            Some(index) => index,
            None => {
                let made = self.create_index("solutions", "solutions", "Solutions", CT_SOLUTIONS)?;
                self.solutions_made = Some(made.clone());
                made
            }
        };
        self.reserved.insert(fold(part));
        let rels = self.rels_mut(&index)?;
        let id = rels.next_id();
        rels.add(&id, &rel_type(VIS, "solution"), &relative_target(&index, part));
        Ok((index, id))
    }

    /// Adds the `Solution` row named `name`, whose relationship is `rel_id`, to the index as it is now.
    pub(in crate::write) fn add_solution_row(&mut self, index: &str, rel_id: String, name: &str) -> R<()> {
        let bytes = self.bytes_of(index).ok_or(WriteError::Mismatch("the solutions index is not in the file"))?;
        let mut tree = Tree::parse(index, bytes)?;
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Solutions") {
            return Err(WriteError::Mismatch("the solutions index has another root"));
        }
        super::solution_rows::add_row(&mut tree, name, rel_id);
        let out = tree.bytes(index)?;
        self.set_part(index, out, None);
        Ok(())
    }
}

/// Whether an element is the `Data` of DiaCraft: that local name, in DiaCraft's URN. The save replaces it, where it is, with the model's.
pub(in crate::write) fn is_data(sc: &Scope, node: &Node) -> bool {
    matches!(node, Node::El(e) if e.name.rsplit(':').next() == Some("Data") && sc.enter(e).uri_of_element(e).as_deref() == Some(diacraft_doc::DIACRAFT_URN))
}

/// The part each shape of a page or master of `doc` shows a picture of, by the shape's place: the file's own parts, for the model it was read as.
fn picture_parts(doc: &diacraft_doc::Document) -> HashMap<PicturePlace, String> {
    let mut out = HashMap::new();
    let pages = doc.pages.iter().map(|p| (false, p.id, &p.shapes));
    for (master, of, list) in pages.chain(doc.masters.iter().map(|m| (true, m.id, &m.shapes))) {
        // List by list: of the shapes of a part that share an `ID`, the last met this way gives the name.
        for (shape, _) in list.walk().list_by_list().to_depth(diacraft_doc::MAX_SHAPE_DEPTH) {
            if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                out.insert((master, of, shape.id), media.part.to_string());
            }
        }
    }
    out
}

/// Whether a `SolutionXML` holds nothing: no element, comment or instruction, and no text but blanks.
pub(in crate::write) fn holds_nothing(root: &El) -> bool {
    root.children.iter().all(|n| matches!(n, Node::Text(t) if t.trim().is_empty()))
}
