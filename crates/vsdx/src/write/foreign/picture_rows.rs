//! The rows of a page or master part to pictures: the row that the last shape naming it takes with it, and the row an undo needs again.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Media, Shape, ShapeList};
use diacraft_opc::name::resolve;

use super::page_rows::Leads;
use crate::ns::IMAGE;
use crate::write::from_model::model::shown;
use crate::write::trees::parts::{RelRow, Tree, relative_target};
use crate::write::{Plan, R};

/// What the shapes of a list ask of the row with one `Id`.
#[derive(Default)]
struct Wanted<'a> {
    /// The pictures they show by it, in the order of the shapes, each allocation once.
    pictures: Vec<&'a Arc<Media>>,
    seen: HashSet<usize>,
    /// Whether one of them showed its picture by this `Id` before.
    showed: bool,
}

impl Plan<'_> {
    /// Before `out` replaces the bytes of the page or master part `part`: each image row that the part named and `out` does not name goes. Its picture is looked at
    /// with the other parts that may be loose (`Plan::objects_gone`), which keeps one that something else reaches or the drawing shows.
    pub(in crate::write) fn drop_unnamed_pictures(&mut self, part: &str, out: &[u8]) -> R<()> {
        let images: Vec<RelRow> = self.rels_mut(part)?.rows().into_iter().filter(|r| !r.external && r.ty.ends_with("/image")).collect();
        if images.is_empty() {
            return Ok(());
        }
        let after = named(part, out, &images)?;
        let mut gone: Vec<&RelRow> = images.iter().filter(|r| !after.contains(r.id.as_str())).collect();
        if gone.is_empty() {
            return Ok(());
        }
        let Some(held) = self.bytes_of(part) else { return Ok(()) };
        let before = named(part, held, &images)?;
        gone.retain(|r| before.contains(r.id.as_str()));
        self.new_rows.loose.extend(gone.iter().filter_map(|r| resolve(part, &r.target)));
        self.rels_mut(part)?.remove_ids(&gone.iter().map(|r| r.id.as_str()).collect());
        Ok(())
    }

    /// The rows that the shapes of `now` name and the part `part` has no longer, or that lead to a picture none of them shows: made under their `Id`s, to a part that holds
    /// the picture the shape shows. An undo brings such a shape back after the save that took its row out, and perhaps gave its `Id` to another picture. A shape that
    /// showed the same picture by the same `Id` in `base` keeps the row that the file has. → whether a row was made.
    pub(in crate::write) fn restore_picture_rows(&mut self, part: &str, base: &ShapeList, now: &ShapeList) -> R<bool> {
        let wanted = wanted_pictures(base, now);
        if wanted.is_empty() {
            return Ok(false);
        }
        let rows: HashMap<String, RelRow> = self.rels_mut(part)?.rows().into_iter().map(|r| (r.id.clone(), r)).collect();
        let doc = self.doc;
        let mut made = false;
        for (id, Wanted { pictures, showed, .. }) in wanted {
            let Some(&first) = pictures.first() else { continue };
            let there = match rows.get(id) {
                None => false,
                Some(row) if showed || row.external || !row.ty.ends_with("/image") => true,
                Some(row) => resolve(part, &row.target)
                    .and_then(|target| self.bytes_of(&target))
                    .is_some_and(|held| pictures.iter().any(|media| held == &media.bytes[..] || held == &shown(doc, media).bytes[..])),
            };
            if there {
                continue;
            }
            let Some(lead) = Leads::picture(self, first)? else { continue };
            let tree = self.rels_mut(part)?;
            tree.remove(id);
            tree.add(id, IMAGE, &relative_target(part, &lead.target));
            made = true;
        }
        Ok(made)
    }
}

/// The pictures the shapes of `now` show, by the `Id` of the row each names.
fn wanted_pictures<'a>(base: &'a ShapeList, now: &'a ShapeList) -> BTreeMap<&'a str, Wanted<'a>> {
    let before: HashMap<u32, (&str, &Arc<Media>)> = base.walk().filter_map(|(shape, _)| Some((shape.id, shown_by(shape)?))).collect();
    let mut wanted: BTreeMap<&str, Wanted<'_>> = BTreeMap::new();
    for (shape, _) in now.walk() {
        let Some((id, media)) = shown_by(shape) else { continue };
        let entry = wanted.entry(id).or_default();
        entry.showed |= before.get(&shape.id).is_some_and(|&(was_id, was)| was_id == id && was.bytes == media.bytes);
        if entry.seen.insert(Arc::as_ptr(media).addr()) {
            entry.pictures.push(media);
        }
    }
    wanted
}

/// The `Id` and the picture of a shape that shows a picture through a row: not an embedded object.
fn shown_by(shape: &Shape) -> Option<(&str, &Arc<Media>)> {
    let foreign = shape.foreign.as_ref().filter(|f| !matches!(f.attr("ForeignType"), Some("Object" | "Ink")))?;
    Some((foreign.rel_id.as_deref()?, foreign.picture.as_ref()?))
}

/// The ids of `rows` that an attribute of an element of the part `bytes` has for its value: what may name a relationship. A text never does.
fn named<'a>(part: &str, bytes: &[u8], rows: &'a [RelRow]) -> R<HashSet<&'a str>> {
    let tree = Tree::parse(part, bytes)?;
    let ids: HashSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut found = HashSet::new();
    let mut open = vec![&tree.root];
    while let Some(element) = open.pop() {
        found.extend(element.attrs.iter().filter_map(|(_, value)| ids.get(value.as_str()).copied()));
        open.extend(element.elements());
    }
    Ok(found)
}
