//! The rows of a page or master part a save makes new: a `ForeignData`'s `Rel` names a row of the part its shape
//! is in, so a new part (a page added, a copy of a page, a master of a drawing that came from no VSDX file) needs a row for every picture, embedded
//! object and other part its shapes name, or the shapes lose them.
//!
//! Both writers make them through [`carry`] and [`Leads`]: the save into a file for pages and masters, the model writer for pages (it makes a master's
//! rows itself, in `from_model/model.rs`). A shape's row leads where the row of the page it came from leads (the page that holds the same
//! `ForeignData`, by allocation, else the part the shape says, else by id, picture and attributes: `led.rs`), so two pages reach one part and nothing is copied; a shape whose source is
//! not found or not known, and a picture that names no relationship, get a row to a part that holds the picture ([`Leads::picture`]). The ids are unique
//! in the part ([`row_for`]). Every row put in a map and every look is counted with the writers' other rows (`work::rels`, `work::model_row`), so that a copy of
//! `n` shapes naming `n` rows is `n` looks and not `n * n / 2`.

mod carried;
mod gone_rows;
mod ids;
mod kept;
mod lead;
mod led;
mod model_leads;
mod sources;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::ns::IMAGE;
use crate::write::from_model::held::{self, Book, plausible};
use crate::write::from_model::model::{attrs_of, picture_content_type, picture_type, shown};
use crate::write::trees::build::rest_of;
use crate::write::trees::parts::{folder_of, relative_target};
use crate::write::trees::patch::{ShapeKey, shape_key};
use crate::write::{NameWalk, Plan, R, WriteError};
pub(in crate::write) use carried::Carried;
use diacraft_doc::{Document, Ext, ForeignData, MAX_SHAPE_DEPTH, Master, Media, Page, Passthrough, Shape, ShapeList};
use diacraft_opc::name::fold;
use ids::{Asked, Ids};
pub(in crate::write) use lead::Lead;
pub(in crate::write) use led::Led;
pub(in crate::write) use model_leads::ModelLeads;
pub(in crate::write) use sources::{Sources, SpliceRows};

/// Where an object frame an `.odg` made leads once it is written as an embedding (`objects.rs`): the row to its object part, and the attributes its `ForeignData` is written with.
pub(in crate::write) struct ObjectLead {
    pub lead: Lead,
    pub attrs: diacraft_doc::RawAttrs,
}

/// What a writer knows of where the relationships of the shapes of a new part lead.
pub(in crate::write) trait Leads {
    /// The pages the shapes may have come from.
    fn sources(&mut self) -> &mut Sources;
    /// Whether the part `part`, which a shape says its ids belong to, is there with its rows: the part of a page, or of one taken out whose rows are still held.
    fn has_source(&mut self, part: &str) -> bool;
    /// Where the row of `Id` `id` of the part `part` of one of those pages leads, when there is one and it leads outside or to a part the package holds.
    fn row(&mut self, part: &str, id: &str) -> R<Option<Lead>>;
    /// [`Leads::row`] for an id in the kept markup of a shape (`kept.rs`).
    fn kept_row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        self.row(part, id)
    }
    /// Where the rows of `Id` `id` of the pages taken out before the save lead, of those that lead to what shows the picture `shown`, when such pages are not among the sources.
    fn gone(&mut self, _id: &str, _shown: &Media) -> Led {
        Led::Nowhere
    }
    /// A row to a part that holds the picture: one the package has, or one made for it.
    fn picture(&mut self, media: &Arc<Media>) -> R<Option<Lead>>;
    /// The row to the object part of a shape that is an object frame carried back, which the writer has written as an embedding, and the attributes of its `ForeignData`: **the fallback picture hangs
    /// off the object part, so the page has a row to the object and none to the picture**.
    fn object(&mut self, shape: &Arc<Shape>) -> R<Option<ObjectLead>>;
    /// The drawing written, whose stand-ins say what a picture shows.
    fn doc(&self) -> &Document;
}

// ------------------------------------------------------------------------------------------------------------- the pages shapes came from

impl Plan<'_> {
    /// The part a picture new to this save was written in, by the picture's allocation.
    pub(in crate::write) fn new_picture_part(&self, media: &Arc<Media>) -> Option<String> {
        self.new_rows.pictures.get(&(Arc::as_ptr(media) as usize)).cloned()
    }

    /// The rows of the pages of `now` that get a part of their own in this save (those with none yet), by `ID`, the first page of an `ID` winning: planned **before any page is taken out**,
    /// and every part they reach is kept by the removals that follow (`keep`), so that a copy whose source is taken out in the same save keeps what it shows.
    pub(in crate::write) fn carry_new_pages(&mut self, now: &[&Page]) -> R<HashMap<u32, Carried>> {
        let mut out: HashMap<u32, Carried> = HashMap::new();
        for page in now {
            if self.page_part.contains_key(&page.id) || out.contains_key(&page.id) || !holds_foreign(&page.shapes) {
                continue;
            }
            let carried = carry("PageContents", &page.ext, &page.shapes, self)?;
            self.keep.extend(carried.reached());
            self.warnings.extend(carried.words("page", &page.name));
            out.insert(page.id, carried);
        }
        Ok(out)
    }

    /// The rows of the masters of `made`, each given a part of its own in this save, by `ID`, the first master of an `ID` winning. Planned **before any master is taken
    /// out**, and every part they reach is kept by the removals that follow (`keep`), as for the pages. A master has no row to a master or to a background page: that is a page's.
    pub(in crate::write) fn carry_new_masters(&mut self, made: &[&Master]) -> R<HashMap<u32, Carried>> {
        let mut out: HashMap<u32, Carried> = HashMap::new();
        // A shape that names a relationship is looked for on the pages (`Plan::sources`). The pages of the drawing are not among them until `pages` has given them their parts, which comes
        // after the masters: what is made of them for the masters is not kept for the pages.
        let made_before = self.new_rows.sources.is_some();
        for master in made {
            if out.contains_key(&master.id) || !holds_foreign(&master.shapes) {
                continue;
            }
            let carried = carry("MasterContents", &master.ext, &master.shapes, self)?;
            self.keep.extend(carried.reached());
            self.warnings.extend(carried.words("master", master.name.as_deref().unwrap_or_default()));
            out.insert(master.id, carried);
        }
        if !made_before {
            self.new_rows.sources = None;
        }
        Ok(out)
    }

    /// The row of `Id` `id` of the part `part` in the file. The part's rows are read and mapped by `Id` the first time it is asked about, each row looked at once (`work::rels`), and every
    /// look after is one more.
    pub(super) fn file_row(&mut self, part: &str, id: &str) -> Option<diacraft_opc::Rel> {
        let key = fold(part);
        if !self.new_rows.rels.contains_key(&key) {
            let mut by_id: HashMap<String, diacraft_opc::Rel> = HashMap::new();
            // Relationships that do not read lead nowhere: the shapes are given their pictures.
            if let Ok(rels) = self.pkg.rels(part) {
                crate::work::rels(rels.items.len());
                for row in rels.items {
                    by_id.entry(row.id.clone()).or_insert(row);
                }
            }
            self.new_rows.rels.insert(key.clone(), by_id);
        }
        crate::work::rels(1);
        self.new_rows.rels.get(&key).and_then(|rows| rows.get(id)).cloned()
    }

    /// The `Rel`s of a new page part, written: each row from the part.
    pub(in crate::write) fn write_carried(&mut self, part: &str, carried: &Carried) -> R<()> {
        if carried.rows.is_empty() {
            return Ok(());
        }
        let tree = self.rels_mut(part)?;
        for (id, lead) in &carried.rows {
            tree.add_row(&lead.row(id, part));
        }
        Ok(())
    }
}

impl Plan<'_> {
    /// Where the row of `Id` `id` of the part `source` in the file leads.
    fn file_lead(&mut self, source: &str, id: &str) -> Option<Lead> {
        let row = self.file_row(source, id)?;
        if row.mode == diacraft_opc::TargetMode::External {
            return Some(Lead { ty: row.ty, target: row.target_raw, external: true });
        }
        // A row that leads to a part the file does not have leads nowhere: the shape is given its picture instead.
        row.target.filter(|t| self.alive(t)).map(|target| Lead { ty: row.ty, target, external: false })
    }
}

/// **A picture new to a page part the file has** (refused before: "a picture new to a page the file already has"): a picture inserted from a file into a drawing saved as a VSDX
/// type, which the next Save refused. It is given what a new page's picture is given: **a row of the page part's relationships to a part that holds the picture** (one of the file's
/// that holds its bytes, else one made from the model's bytes, shared: [`Leads::picture`]), and its `ForeignData` names the row and says the `CompressionType` of its type, as the model writer
/// writes it. The shapes a picture is given to are the ones `patch_shapes` makes new: a shape of a list whose key (`ID`, type and master) no shape of the file's list at that place has, and the
/// members of one. A shape that holds data of another format (an `.odg`'s frame, an object) is left as it is, and refused there as before; so is a picture of a master. Two shapes of the page that
/// show one picture name one row.
impl Plan<'_> {
    /// `now`, the shapes the page part `part` is patched to from `base`, with each picture new to the part given a row: `None` when there is none (and no walk but one look at each shape).
    /// **The rows' ids are taken in one walk of the part's ids** (`RelsTree::next_ids`): the new pictures are found first, each once, and then given their ids and parts, so a page
    /// of many new pictures costs the rows there and the rows made, and not a walk of the part's ids for each.
    pub(in crate::write) fn dress_new_pictures(&mut self, part: &str, base: &ShapeList, now: &ShapeList) -> R<Option<ShapeList>> {
        if !holds_new_picture(now, 0) {
            return Ok(None);
        }
        let mut found: Vec<Arc<Media>> = Vec::new();
        let mut seen: HashSet<usize> = HashSet::new();
        new_pictures(Some(base), now, &mut found, &mut seen, 0)?;
        if found.is_empty() {
            return Ok(None);
        }
        let ids = self.rels_mut(part)?.next_ids(found.len());
        if ids.len() < found.len() || ids.iter().any(String::is_empty) {
            return Err(WriteError::Limit("no relationship id was left for a picture new to a page"));
        }
        let mut rows: HashMap<usize, String> = HashMap::with_capacity(found.len());
        for (media, id) in found.iter().zip(ids) {
            let Some(lead) = Leads::picture(self, media)? else { return Err(WriteError::Mismatch("a picture new to a page has no part")) };
            self.rels_mut(part)?.add(&id, IMAGE, &relative_target(part, &lead.target));
            rows.insert(Arc::as_ptr(media).addr(), id);
        }
        dressed(self.doc, Some(base), now, &rows, 0)
    }
}

// ------------------------------------------------------------------------------------------------------------------------ the model writer

impl<'a> Book<'a> {
    /// The rows of the pages written in a part of their own that had none (`Page::part_name`: a page added, a copy of a page), and the shapes written in place of theirs: planned **before the
    /// parts no row reaches are left out** (`orphans`), so that an object a copy names stays when the page it was copied from is gone.
    pub(in crate::write) fn carry_new_pages(&mut self) -> R<()> {
        let doc: &'a Document = self.doc;
        let new: Vec<(usize, String)> = self
            .entries
            .iter()
            .filter_map(|e| match e.body {
                held::Body::Page(at) => doc.pages.get(at).filter(|p| p.part_name.is_none() && holds_foreign(&p.shapes)).map(|_| (at, e.name.clone())),
                _ => None,
            })
            .collect();
        if new.is_empty() {
            return Ok(());
        }
        let mut sources = Sources::default();
        sources.add(doc.pages.iter().filter_map(|p| p.part_name.as_deref().map(|part| (&**p, part))));
        let written: HashSet<String> = self.entries.iter().map(|e| fold(&e.name)).collect();
        let mut made: Vec<(usize, String, Carried)> = Vec::new();
        {
            let mut leads = ModelLeads { book: self, sources, written, held_by_id: HashMap::new(), gone: None };
            for (at, part) in new {
                let Some(page) = doc.pages.get(at) else { continue };
                let carried = carry("PageContents", &page.ext, &page.shapes, &mut leads)?;
                made.push((at, part, carried));
            }
        }
        for (at, part, carried) in made {
            self.warnings.extend(doc.pages.get(at).and_then(|page| carried.words("page", &page.name)));
            let rows = self.rows.entry(fold(&part)).or_default();
            for (id, lead) in &carried.rows {
                rows.push(lead.row(id, &part));
            }
            if let Some(shapes) = carried.shapes {
                self.carried_shapes.insert(at, shapes);
            }
        }
        Ok(())
    }
}

impl Leads for Plan<'_> {
    fn sources(&mut self) -> &mut Sources {
        let (doc, base) = (self.doc, self.base);
        let (page_part, base_parts) = (&self.page_part, &self.base_page_parts);
        self.new_rows.sources.get_or_insert_with(|| {
            let mut sources = Sources::default();
            // The pages of the drawing that have a part in the file (their shapes are the ones a copy shares), then the pages the file was read as (a page taken out since).
            sources.add(doc.pages.iter().filter_map(|p| page_part.get(&p.id).map(|part| (&**p, part.as_str()))));
            sources.add(base.pages.iter().zip(base_parts).filter_map(|(p, part)| part.as_deref().map(|part| (&**p, part))));
            sources
        })
    }

    fn has_source(&mut self, part: &str) -> bool {
        self.sources().says(part).unwrap_or_else(|| self.alive(part))
    }

    fn row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        Ok(self.file_lead(part, id))
    }

    fn doc(&self) -> &Document {
        self.doc
    }

    fn picture(&mut self, media: &Arc<Media>) -> R<Option<Lead>> {
        let ptr = Arc::as_ptr(media) as usize;
        if let Some(name) = self.new_rows.pictures.get(&ptr) {
            return Ok(Some(Lead::picture(name)));
        }
        // The part is the one the picture shows: a stand-in's for an SVG or WebP picture.
        let doc = self.doc;
        let media = shown(doc, media);
        // A part of the file that holds the picture under the picture's own name is that picture: its row leads there, and nothing is copied.
        let name = if plausible(&media.part) && self.alive(&media.part) && self.bytes_of(&media.part) == Some(&media.bytes[..]) {
            media.part.to_string()
        } else {
            let (extension, _) = picture_type(media);
            let dir = format!("{}media/", folder_of(&self.document_part));
            let mut walk = self.new_rows.walks.remove(extension).unwrap_or_else(|| NameWalk::new(&dir, "image", extension));
            let name = self.next_name(&mut walk);
            self.new_rows.walks.insert(extension, walk);
            let Some(name) = name else { return Err(WriteError::Limit("no part name was left for a picture")) };
            let ct = picture_content_type(media);
            // The bytes are the model's, shared with it, and the check of the file shares them too (`finish`).
            self.reserved.insert(fold(&name));
            self.set_shared_part(&name, Arc::clone(&media.bytes), Some(&ct));
            self.carried_blobs.push((name.clone(), Arc::clone(&media.bytes)));
            name
        };
        self.new_rows.pictures.insert(ptr, name.clone());
        Ok(Some(Lead::picture(&name)))
    }

    fn object(&mut self, shape: &Arc<Shape>) -> R<Option<ObjectLead>> {
        self.object_lead(shape)
    }
}

/// The rows of the new part of a page or master whose shapes are `shapes`, and the shapes with `Rel`s that name them. The prefixes the part's root (`root`: `PageContents` or `MasterContents`) and its
/// `Shapes` declare, as `ext` keeps them, are in force around the shapes. The rows a page has beside these (to its masters and its background page) are
/// made after them, with ids of their own.
pub(in crate::write) fn carry<T: Default + Clone + PartialEq>(root: &str, ext: &Ext<T>, shapes: &ShapeList, leads: &mut impl Leads) -> R<Carried> {
    let mut ids = Ids::default();
    for element in [root, "Shapes"] {
        if let Some(kept) = rest_of(ext, element) {
            ids.bindings = kept::Frame::enter(&ids.bindings, &kept.raw);
        }
    }
    let mut rows = Vec::new();
    let shapes = walk(shapes, leads, &mut ids, &mut rows, 0)?;
    Ok(Carried { rows, shapes, unclear: ids.unclear })
}

fn walk(list: &ShapeList, leads: &mut impl Leads, ids: &mut Ids, rows: &mut Vec<(String, Lead)>, depth: usize) -> R<Option<ShapeList>> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("levels of nested shapes"));
    }
    let mut changed: Vec<(usize, Arc<Shape>)> = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        let mut out: Option<Shape> = None;
        let mut unclear = false;
        if let Some(foreign) = &shape.foreign
            && let Some(object) = leads.object(shape)?
        {
            // An object frame: the row leads to the object part, shared by the frames of this part that lead to the same one; the shape says `Object` with its attributes.
            let id = row_for(ids, rows, foreign.rel_id.as_deref(), object.lead)?;
            let mut given = ForeignData::clone(foreign);
            given.attrs = object.attrs;
            given.rel_id = Some(Arc::from(id));
            let mut copy = Shape::clone(shape);
            copy.foreign = Some(Arc::new(given));
            out = Some(copy);
        } else if let Some(foreign) = &shape.foreign
            && let Some(id) = row_of(foreign, shape.rel_source(), leads, ids, rows, &mut unclear)?
            && foreign.rel_id.as_deref() != Some(id.as_str())
        {
            let mut given = ForeignData::clone(foreign);
            // A picture that named no relationship is written as a picture of the format: its `CompressionType` says what it is, as the model writer gives it.
            if given.rel_id.is_none()
                && let Some(media) = &given.picture
            {
                given.attrs = attrs_of(leads.doc(), &given.attrs, media);
            }
            given.rel_id = Some(Arc::from(id));
            let mut copy = Shape::clone(shape);
            copy.foreign = Some(Arc::new(given));
            out = Some(copy);
        }
        // Kept markup that names a relationship, such as a `ForeignData` on a shape whose `Type` is not `Foreign`: its rows too (`kept.rs`).
        let outer = std::rc::Rc::clone(&ids.bindings);
        ids.bindings = kept::Frame::enter(&outer, &shape.raw);
        if let Some(passthrough) = kept_rows(shape, leads, ids, rows, &mut unclear)? {
            out.get_or_insert_with(|| Shape::clone(shape)).passthrough = passthrough;
        }
        if let Some(members) = rest_of(&shape.ext, "Shapes") {
            ids.bindings = kept::Frame::enter(&ids.bindings, &members.raw);
        }
        if !shape.children.is_empty()
            && let Some(kids) = walk(&shape.children, leads, ids, rows, depth.saturating_add(1))?
        {
            out.get_or_insert_with(|| Shape::clone(shape)).children = kids;
        }
        ids.bindings = outer;
        ids.unclear = ids.unclear.saturating_add(usize::from(unclear));
        if let Some(out) = out {
            changed.push((at, Arc::new(out)));
        }
    }
    if changed.is_empty() {
        return Ok(None);
    }
    let mut out = list.clone();
    for (at, shape) in changed {
        out.set(at, shape).map_err(|_| WriteError::Mismatch("a shape of the list went away"))?;
    }
    Ok(Some(out))
}

/// The id of the row the shape's `Rel` names in the new part, made when needed. `None` for a shape whose relationship leads nowhere that is found and that shows no picture. `unclear` is set for a
/// shape that is written without what its relationship leads to, since that is not known.
fn row_of(
    foreign: &Arc<ForeignData>,
    said: Option<&str>,
    leads: &mut impl Leads,
    ids: &mut Ids,
    rows: &mut Vec<(String, Lead)>,
    unclear: &mut bool,
) -> R<Option<String>> {
    // The shapes that share one `ForeignData` (a picture copied many times over) ask where it leads once.
    let ptr = Arc::as_ptr(foreign) as usize;
    let (lead, lost) = match ids.leads.get(&ptr).filter(|asked| asked.said.as_deref() == said) {
        Some(asked) => asked.found.clone(),
        None => {
            let found = lead_of(foreign, said, leads)?;
            ids.leads.insert(ptr, Asked { said: said.map(str::to_owned), found: found.clone() });
            found
        }
    };
    *unclear |= lost;
    let Some(lead) = lead else { return Ok(None) };
    row_for(ids, rows, foreign.rel_id.as_deref(), lead).map(Some)
}

/// The id of the row of a part that leads to `lead`: the id the shape names (`own`) when no row of the part has it or the row it names leads to the same place, the row of an earlier shape that leads to
/// the same place, or a new one. Keeping its own id, a shape says in the file what the model says, and the next save has nothing to write for it.
fn row_for(ids: &mut Ids, rows: &mut Vec<(String, Lead)>, own: Option<&str>, lead: Lead) -> R<String> {
    let key = lead.key();
    if let Some(own) = own {
        match ids.by_id.get(&own.to_ascii_lowercase()) {
            None => {
                give(ids, rows, own.to_owned(), key, lead);
                return Ok(own.to_owned());
            }
            Some(there) if *there == key => return Ok(own.to_owned()),
            Some(_) => {}
        }
    }
    if let Some(id) = ids.by_lead.get(&key) {
        return Ok(id.clone());
    }
    let id = ids.fresh().ok_or(WriteError::Limit("no relationship id was left for a picture"))?;
    give(ids, rows, id.clone(), key, lead);
    Ok(id)
}

/// The rows the relationship ids of a shape's kept markup name in the new part, each id kept where it may be (as [`row_for`] keeps a `Rel`'s), and the kept nodes written with the ids the part
/// gives where they differ (`kept.rs`). `None` when the kept nodes are written as they are. An id whose row is not found gets no row: the markup names what it named.
fn kept_rows(shape: &Shape, leads: &mut impl Leads, ids: &mut Ids, rows: &mut Vec<(String, Lead)>, unclear: &mut bool) -> R<Option<Passthrough>> {
    let Some(list) = shape.passthrough.shared_list() else { return Ok(None) };
    let named = kept::ids_of(&shape.passthrough, &ids.bindings);
    if named.is_empty() {
        return Ok(None);
    }
    let (ptr, said) = (Arc::as_ptr(list) as usize, shape.rel_source());
    let mut renames: kept::Renames = HashMap::new();
    for kept::KeptId { at, id } in named {
        let asked = (ptr, at, Arc::clone(&id));
        let led = match ids.kept_leads.get(&asked).filter(|before| before.said.as_deref() == said) {
            Some(before) => before.found.clone(),
            None => {
                let found = led::of_kept(leads, list, at, &id, said)?;
                ids.kept_leads.insert(asked, Asked { said: said.map(str::to_owned), found: found.clone() });
                found
            }
        };
        *unclear |= matches!(led, Led::Unclear);
        let Led::To(lead) = led else { continue };
        let given = row_for(ids, rows, Some(&id), lead)?;
        if *given != *id {
            renames.entry(at).or_default().insert(id, Arc::from(given));
        }
    }
    Ok((!renames.is_empty()).then(|| kept::renamed(&shape.passthrough, &renames, &ids.bindings)))
}

/// Where the shape's `Rel` leads: where the row of the page it came from does, else to its picture. And whether the shape loses what its relationship leads to because that is not known: a shape
/// that is a picture loses nothing by a row to it.
fn lead_of(foreign: &Arc<ForeignData>, said: Option<&str>, leads: &mut impl Leads) -> R<(Option<Lead>, bool)> {
    let led = led::of_foreign(leads, foreign, said)?;
    let unclear = matches!(led, Led::Unclear) && (foreign.picture.is_none() || !foreign.is_picture());
    let lead = match (led, &foreign.picture) {
        (Led::To(lead), _) => Some(lead),
        (_, Some(media)) => leads.picture(media)?,
        (_, None) => None,
    };
    Ok((lead, unclear))
}

fn give(ids: &mut Ids, rows: &mut Vec<(String, Lead)>, id: String, key: (String, String, bool), lead: Lead) {
    ids.by_id.insert(id.to_ascii_lowercase(), key.clone());
    ids.by_lead.entry(key).or_insert_with(|| id.clone());
    rows.push((id, lead));
}

/// The shapes of `base` by their key; none for a list that has no counterpart (the members of a shape new to the list).
fn keyed(base: Option<&ShapeList>) -> HashMap<ShapeKey, &Arc<Shape>> {
    base.map(|list| list.iter().map(|s| (shape_key(s), s)).collect()).unwrap_or_default()
}

/// The pictures of the shapes of `now` new to the list `base` (and of their members), each once by its allocation, in the order met.
fn new_pictures(base: Option<&ShapeList>, now: &ShapeList, found: &mut Vec<Arc<Media>>, seen: &mut HashSet<usize>, depth: usize) -> R<()> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
    }
    let held = keyed(base);
    for shape in now.iter() {
        let matched = held.get(&shape_key(shape)).copied();
        if matched.is_none()
            && let Some(foreign) = &shape.foreign
            && let Some(media) = &foreign.picture
            && is_new_picture(shape, foreign)
            && seen.insert(Arc::as_ptr(media).addr())
        {
            found.push(Arc::clone(media));
        }
        if !shape.children.is_empty() {
            new_pictures(matched.map(|m| &m.children), &shape.children, found, seen, depth.saturating_add(1))?;
        }
    }
    Ok(())
}

/// `now` with each new picture naming its row (`rows`, by the allocation of the picture), and the `CompressionType` of its type; `None` when no shape changed.
fn dressed(doc: &Document, base: Option<&ShapeList>, now: &ShapeList, rows: &HashMap<usize, String>, depth: usize) -> R<Option<ShapeList>> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
    }
    let held = keyed(base);
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(now.len());
    let mut changed = false;
    for shape in now.iter() {
        let matched = held.get(&shape_key(shape)).copied();
        let mut own: Option<Shape> = None;
        if matched.is_none()
            && let Some(foreign) = &shape.foreign
            && let Some(media) = &foreign.picture
            && is_new_picture(shape, foreign)
            && let Some(id) = rows.get(&Arc::as_ptr(media).addr())
        {
            let mut data = ForeignData::clone(foreign);
            data.attrs = attrs_of(doc, &data.attrs, media);
            data.rel_id = Some(Arc::from(id.as_str()));
            let mut copy = Shape::clone(shape);
            copy.foreign = Some(Arc::new(data));
            own = Some(copy);
        }
        if !shape.children.is_empty()
            && let Some(members) = dressed(doc, matched.map(|m| &m.children), &shape.children, rows, depth.saturating_add(1))?
        {
            own.get_or_insert_with(|| Shape::clone(shape)).children = members;
        }
        match own {
            Some(own) => {
                changed = true;
                out.push(Arc::new(own));
            }
            None => out.push(Arc::clone(shape)),
        }
    }
    Ok(changed.then(|| ShapeList::from_vec(out)))
}

/// Whether a shape shows a picture that no relationship names and that is the drawing's own: no data of another format (an `.odg`'s frame keeps its markup there) and no embedded object.
fn is_new_picture(shape: &Shape, foreign: &ForeignData) -> bool {
    foreign.rel_id.is_none()
        && foreign.picture.is_some()
        && shape.ext.get().is_none()
        && foreign.ext.get().is_none()
        && !matches!(foreign.attr("ForeignType"), Some("Object" | "Ink"))
}

/// Whether the list, or a member of one, holds a shape with a new picture ([`is_new_picture`]): one look at each shape, held to the model's depth.
fn holds_new_picture(list: &ShapeList, depth: usize) -> bool {
    depth < MAX_SHAPE_DEPTH
        && list.iter().any(|shape| {
            shape.foreign.as_ref().is_some_and(|f| is_new_picture(shape, f)) || holds_new_picture(&shape.children, depth.saturating_add(1))
        })
}

/// Whether a shape of the list, or a member of one, has a `ForeignData`, or kept markup, which may name a relationship (a `ForeignData` the reader did not read is kept markup).
fn holds_foreign(list: &ShapeList) -> bool {
    list.walk().any(|(shape, _)| shape.foreign.is_some() || !shape.passthrough.is_empty())
}
