//! The embedded objects of a save into a file follow the drawing: the ones it let go are taken out of the package, and the ones an undo gave back are put in again.
//!
//! **Let go** ([`Plan::objects_gone`]). Convert to Group turns an object into shapes and lets its part go. An embedding the file's drawing held and
//! the drawing holds no more goes with its relationships, its type and every row that led to it, and so does a picture that only it reached. A drawing that still holds the part, as after a plain
//! Delete of its shape, keeps it.
//!
//! **Given back** ([`Plan::objects_back`]). An embedding the drawing holds and the file lacks, to which a page or a master of the file has a row in the drawing, is written with its relationships
//! and that row. The row keeps the `Id` the shape names: a row the file gave that `Id` since belongs to something the undo took away, and goes. This runs before the pages are written, so that a
//! picture new to the page is not given the `Id` either. A part that this save took out, and a part of a macro project, is never given back.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Format, Media, Part, PartRole, Rel, is_macro_part};
use diacraft_opc::name::{fold, is_rels_part, rels_source, resolve};

use super::page_rows::Leads;
use crate::ns::REMOVABLE_TARGETS;
use crate::parts::macro_type::is_macro_type;
use crate::write::trees::parts::{RelRow, RelsTree, relative_target, rels_name};
use crate::write::{Plan, R, VBA_PROJECT};

impl<'a> Plan<'a> {
    /// Writes the embeddings the drawing holds and the file lacks. → the parts that a row taken away for one of them reached, for [`Plan::objects_gone`] to look at.
    pub(in crate::write) fn objects_back(&mut self) -> R<Vec<String>> {
        let doc = self.doc;
        let Some(held) = doc.vsdx.as_deref() else { return Ok(Vec::new()) };
        // What this save took out on purpose is in the file as it was read, and is not lacking.
        let mut lacking: HashMap<String, &'a Arc<Part>> =
            doc.parts.iter().filter(|p| is_embedding(p)).map(|p| (fold(&p.name), p)).filter(|(key, _)| !self.present.contains_key(key)).collect();
        if lacking.is_empty() {
            return Ok(Vec::new());
        }
        let macros = macro_names(doc);
        lacking.retain(|key, _| !macros.contains(key));
        crate::work::rels(held.rels.len());
        let mut back: HashSet<String> = HashSet::new();
        let mut rows: Vec<&'a Rel> = Vec::new();
        for row in held.rels.iter().filter(|row| !row.external && self.alive(&row.source)) {
            if let Some(target) = resolve(&row.source, &row.target).map(|t| fold(&t)).filter(|t| lacking.contains_key(t)) {
                back.insert(target);
                rows.push(row);
            }
        }
        if back.is_empty() {
            return Ok(Vec::new());
        }
        let pictures = self.pictures_by_part();
        // In the order the drawing holds them, so that a save is the same bytes each time.
        for part in doc.parts.iter().filter(|p| back.contains(&fold(&p.name))) {
            self.write_embedding(part, &pictures, &back)?;
        }
        let loose = self.give_rows(&rows)?;
        self.edited = true;
        Ok(loose)
    }

    /// The pictures the shapes of the pages and the masters show, by the folded name of the part each came from.
    fn pictures_by_part(&self) -> HashMap<String, &'a Arc<Media>> {
        let doc = self.doc;
        let mut found = HashMap::new();
        let lists = doc.pages.iter().map(|p| &p.shapes).chain(doc.masters.iter().map(|m| &m.shapes));
        // The last list first, and list by list in each: the first picture met this way under a part name is the one kept.
        for (shape, _) in lists.rev().flat_map(|shapes| shapes.walk().list_by_list()) {
            if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                found.entry(fold(&media.part)).or_insert(media);
            }
        }
        found
    }

    /// Writes one embedding from the model's bytes, with the rows that lead somewhere: to a picture the drawing shows, whatever part holds it now, and to a part that is here or comes back too.
    fn write_embedding(&mut self, part: &Part, pictures: &HashMap<String, &'a Arc<Media>>, back: &HashSet<String>) -> R<()> {
        self.reserved.insert(fold(&part.name));
        self.set_shared_part(&part.name, Arc::clone(&part.bytes), Some(&part.media_type));
        self.carried_blobs.push((part.name.to_string(), Arc::clone(&part.bytes)));
        for row in part.rels.iter() {
            let mut target = row.target.to_string();
            if !row.external {
                let Some(name) = resolve(&part.name, &row.target) else { continue };
                if let Some(media) = pictures.get(&fold(&name)) {
                    let Some(lead) = Leads::picture(self, media)? else { continue };
                    if fold(&lead.target) != fold(&name) {
                        target = relative_target(&part.name, &lead.target);
                    }
                } else if !self.alive(&name) && !back.contains(&fold(&name)) {
                    continue;
                }
            }
            self.rels_mut(&part.name)?.add_row(&RelRow { id: row.id.to_string(), ty: row.kind.to_string(), target, external: row.external });
        }
        Ok(())
    }

    /// Gives the pages and the masters their rows to the embeddings again, each under its own `Id`. → the parts that the rows which had those `Id`s reached.
    fn give_rows(&mut self, rows: &[&Rel]) -> R<Vec<String>> {
        let mut by_source: Vec<(&str, Vec<&Rel>)> = Vec::new();
        let mut places: HashMap<String, usize> = HashMap::new();
        for row in rows {
            let at = *places.entry(fold(&row.source)).or_insert_with(|| {
                by_source.push((&row.source, Vec::new()));
                by_source.len() - 1
            });
            if let Some((_, list)) = by_source.get_mut(at) {
                list.push(row);
            }
        }
        let mut loose = Vec::new();
        for (source, rows) in by_source {
            let ids: HashSet<&str> = rows.iter().map(|row| &*row.id).collect();
            let tree = self.rels_mut(source)?;
            loose.extend(tree.rows().iter().filter(|r| ids.contains(r.id.as_str()) && is_removable(r)).filter_map(|r| resolve(source, &r.target)));
            tree.remove_ids(&ids);
            for row in rows {
                tree.add(&row.id, &row.kind, &row.target);
            }
        }
        Ok(loose)
    }

    /// Takes out the embeddings the drawing let go, and the parts among `loose` that nothing reaches.
    pub(in crate::write) fn objects_gone(&mut self, loose: Vec<String>) -> R<()> {
        let now: HashSet<String> = self.doc.parts.iter().map(|p| fold(&p.name)).collect();
        // The object of a frame the drawing holds is not let go, though the drawing holds its file under an `.odg`'s name.
        let held = self.held_frames().embeddings;
        let gone: Vec<String> = self
            .base
            .parts
            .iter()
            .filter(|p| is_embedding(p) && !now.contains(&fold(&p.name)) && !held.contains(&fold(&p.name)) && self.alive(&p.name))
            .map(|p| p.name.to_string())
            .collect();
        let mut candidates = loose;
        candidates.append(&mut self.new_rows.loose);
        if !gone.is_empty() {
            self.drop_rows_to(&gone.iter().map(|name| fold(name)).collect())?;
            // What the embeddings reach is read before their relationships go.
            for part in &gone {
                if self.alive(&rels_name(part)) {
                    candidates.extend(self.rels_mut(part)?.rows().iter().filter(|r| is_removable(r)).filter_map(|r| resolve(part, &r.target)));
                }
            }
            self.remove_parts(&gone);
            self.edited = true;
        }
        if candidates.is_empty() {
            return Ok(());
        }
        let reached = self.all_targets()?;
        let shown = self.pictures_by_part();
        let mut seen = HashSet::new();
        // A part the drawing holds or shows stays: the next save would look for it.
        let unreached: Vec<String> = candidates
            .into_iter()
            .filter(|name| {
                let key = fold(name);
                !reached.contains(&key) && !self.keep.contains(&key) && !now.contains(&key) && !shown.contains_key(&key) && seen.insert(key)
            })
            .collect();
        self.remove_parts(&unreached);
        Ok(())
    }

    /// Takes out every row of the package, from any part, that leads to one of the parts `keys` names (folded).
    fn drop_rows_to(&mut self, keys: &HashSet<String>) -> R<()> {
        let names: Vec<String> = self.order.iter().filter(|n| self.alive(n) && is_rels_part(n)).cloned().collect();
        for rels in names {
            let Some(source) = rels_source(&rels).filter(|source| !keys.contains(&fold(source))) else { continue };
            let rows = match self.rels.get(&fold(&source)) {
                Some(tree) => tree.rows(),
                None => match self.bytes_of(&rels) {
                    Some(bytes) => RelsTree::parse(&rels, bytes)?.rows(),
                    None => continue,
                },
            };
            let ids: HashSet<&str> = rows
                .iter()
                .filter(|r| !r.external && resolve(&source, &r.target).is_some_and(|t| keys.contains(&fold(&t))))
                .map(|r| r.id.as_str())
                .collect();
            if !ids.is_empty() {
                self.rels_mut(&source)?.remove_ids(&ids);
            }
        }
        Ok(())
    }
}

/// Whether a part is an embedding of a VSDX package.
fn is_embedding(part: &Part) -> bool {
    part.format == Format::Vsdx && part.role == PartRole::Embedding
}

/// The folded names of the parts that are a macro project or a signature of one, by their role, name or type, or by a row that says so. A page can name such a part as its object: it is macro content
/// all the same, and only the person's choice about macros says whether a file holds it.
fn macro_names(doc: &Document) -> HashSet<String> {
    let typed = |part: &Part| is_macro_part(part) || is_macro_type(&part.media_type);
    let mut names: HashSet<String> = doc.parts.iter().filter(|p| typed(p)).map(|p| fold(&p.name)).collect();
    let rows = doc.vsdx.iter().flat_map(|held| held.rels.iter()).chain(doc.parts.iter().flat_map(|p| p.rels.iter()));
    for row in rows.filter(|row| !row.external && (&*row.kind == VBA_PROJECT || row.kind.contains("/vbaProjectSignature"))) {
        names.extend(resolve(&row.source, &row.target).map(|name| fold(&name)));
    }
    names
}

/// Whether a relationship leads to a part of the package of a kind that goes with the last row that reaches it.
fn is_removable(row: &RelRow) -> bool {
    !row.external && REMOVABLE_TARGETS.iter().any(|kind| row.ty.ends_with(kind))
}
