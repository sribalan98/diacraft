//! The model writer: an `.odg` written from the model alone, [`super::write_with`] with no original.
//!
//! A drawing that has no file (one made new, or read from a `.diacraft`, or from a file of the other format) is written by the splice writer run on a
//! package made for it; [`write()`] gives the steps. The folder `model/` makes the plan, the package and its parts, and the sheets, text and objects as
//! the splice takes them. This file holds what they share: the words of the refusals, the bounds of the kept markup a part may take ([`bounded`],
//! [`MAX_DEPTH`]), and the roots' declarations and version ([`ensure_declarations`], [`set_version`]).

mod containers;
mod document;
mod forms;
mod layer_set;
mod manifest;
pub(super) mod meta;
mod objects;
mod package;
mod plan;
pub(crate) mod runs_model;
mod settings;
pub(crate) mod shapes_as_read;
pub(super) mod sheets;
pub(crate) mod text_model;
mod write_phases;

pub(super) use self::document::slot_pages;

pub(crate) use sheets::style_group_of_cells;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, RawElement, RawNode};

use super::{Form, OriginalPackage, WriteError, WriteOptions, WriteWork, Written};
use crate::write::elements;
use crate::{Limits, OdgError};

/// The words of a refusal of a flat document: a drawing with no file is a package.
pub(crate) const WORDS_FLAT: &str = "a drawing that has no file yet written as a flat document (it is written as a package, .odg or .otg)";

/// The words of a refusal of data that XML cannot hold.
pub(crate) const WORDS_NAMES: &str = "a name or a value that XML cannot hold (a control character, a name that is not an XML name, an attribute written twice) in the data the document keeps for a part of the package";

/// The words of a refusal of a small part that would pass what the reader reads of one.
pub(crate) const WORDS_SMALL_PART: &str =
    "a meta.xml or settings.xml larger than the reader reads as fields (the cap of a small part): it would not read back as it is written";

/// The words of a refusal of the document's container data larger than a part is read with.
pub(crate) const WORDS_KEPT: &str = "markup kept from the document's containers (office:scripts and the like) larger than the reader reads of a part";

/// The words of a refusal of a root that binds a prefix this writer's own names need to another namespace.
pub(crate) const WORDS_PREFIX: &str =
    "a part's root that binds a prefix the writer's own names need (office, meta, dc, manifest or config) to another namespace";

/// The deepest tree the writer makes of kept markup: the depth the reader parses a native part at.
pub(crate) const MAX_DEPTH: usize = diacraft_container::limits::XML_DEPTH_CEILING;

/// The prefixes a root binds, each with its namespace, in the order the root declares them.
#[derive(Debug)]
pub(crate) struct Declared(Vec<(String, String)>);

impl Declared {
    /// The prefixes bound to `uri`.
    pub(crate) fn bound(&self, uri: &str) -> Vec<&str> {
        self.0.iter().filter(|(_, u)| u == uri).map(|(p, _)| p.as_str()).collect()
    }
}

/// The attributes of the root of the part `part`: the ones the model holds (`OdfDoc::roots`, as the file had them), or, for a model with none, `office:version`.
pub(crate) fn root_of(roots: Option<&[(std::sync::Arc<str>, RawAttrs)]>, part: &str, version: &str) -> Vec<(String, String)> {
    match roots.and_then(|list| list.iter().find(|(name, _)| &**name == part)) {
        Some((_, attrs)) => attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect(),
        None => vec![("office:version".to_owned(), version.to_owned())],
    }
}

/// Says `version` as the root's `<prefix>:version`, where the prefix is one the root binds to `uri` (the first): the attribute is replaced where it is and put last where it is not. **Every part
/// this writer makes says the version it writes** (`office:version="1.4"`; the manifest's `manifest:version` and its root row's too), whatever version the file the model was read from said:
/// the package is written whole, and a package whose parts and manifest state two versions is one LibreOffice refuses to load (measured: a root row of 1.3 over parts of 1.4).
pub(crate) fn set_version(attrs: &mut Vec<(String, String)>, declared: &Declared, uri: &str, version: &str) {
    let prefixes = declared.bound(uri);
    let Some(first) = prefixes.first() else { return };
    let names: Vec<String> = prefixes.iter().map(|p| format!("{p}:version")).collect();
    match attrs.iter_mut().find(|(k, _)| names.contains(k)) {
        Some(slot) => slot.1 = version.to_owned(),
        None => attrs.push((format!("{first}:version"), version.to_owned())),
    }
}

/// Makes sure the root `attrs` declares each of `needed` (prefix, namespace): a missing declaration is put in front, and one that binds the prefix to another namespace is refused
/// in words. Gives the prefixes the root binds.
pub(crate) fn ensure_declarations(attrs: &mut Vec<(String, String)>, needed: &[(&str, &str)]) -> Result<Declared, WriteError> {
    // A root that binds a needed prefix to another namespace is refused first, so that a root that is refused is never changed.
    let mut missing: Vec<(String, &str)> = Vec::new();
    for (prefix, uri) in needed {
        let name = format!("xmlns:{prefix}");
        match attrs.iter().find(|(k, _)| *k == name) {
            Some((_, bound)) if bound == uri => {}
            Some(_) => return Err(WriteError::Unsupported(WORDS_PREFIX)),
            None => missing.push((name, uri)),
        }
    }
    for (name, uri) in missing.into_iter().rev() {
        attrs.insert(0, (name, uri.to_owned()));
    }
    let bound = attrs.iter().filter_map(|(k, v)| k.strip_prefix("xmlns:").map(|p| (p.to_owned(), v.clone()))).collect();
    Ok(Declared(bound))
}

/// Whether the nodes come to at most `cap` bytes of markup, and nest no deeper than [`MAX_DEPTH`]: see [`walk`]. The nodes are collected first, so a list of more nodes than the cap is
/// refused before it is.
pub(crate) fn bounded<'a>(nodes: impl Iterator<Item = &'a RawNode>, cap: usize) -> bool {
    let mut stack: Vec<(&RawNode, usize)> = Vec::new();
    for node in nodes {
        // Each node costs at least a byte, so a list of more nodes than the cap is past it.
        if stack.len() >= cap {
            return false;
        }
        stack.push((node, 1));
    }
    walk(stack, cap)
}

/// The bytes one node costs to write, as an estimate that never undercounts (a name, an attribute, a text, with a few bytes for the punctuation of each, and **at least a byte**): the node's
/// children are pushed on `stack`, one level deeper than the node.
fn node_cost<'a>(node: &'a RawNode, depth: usize, stack: &mut Vec<(&'a RawNode, usize)>) -> usize {
    let cost = match node {
        RawNode::Element(el) => {
            stack.extend(el.children.iter().map(|c| (c, depth.saturating_add(1))));
            element_cost(el)
        }
        RawNode::Text(t) => t.len(),
        RawNode::Comment(c) => c.len().saturating_add(7),
        RawNode::Pi { target, data } => target.len().saturating_add(data.len()).saturating_add(5),
    };
    cost.max(1)
}

/// The bytes an element costs to write beside its children: its name twice, its attributes and the punctuation.
fn element_cost(el: &RawElement) -> usize {
    let attrs = el.attrs.iter().fold(0usize, |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()).saturating_add(4));
    el.name.len().saturating_mul(2).saturating_add(5).saturating_add(attrs)
}

/// Walks `stack` of (node, depth) with a stack of its own, taking each node's cost from `left`: `false` as soon as the sum is past what there is, or a node is deeper than [`MAX_DEPTH`]. A
/// tree of any size or depth is bounded by the cap and never walked whole: each node costs at least a byte, so the nodes walked and the nodes waiting are at most `left`.
fn walk(mut stack: Vec<(&RawNode, usize)>, mut left: usize) -> bool {
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_DEPTH {
            return false;
        }
        let cost = node_cost(node, depth, &mut stack);
        left = match left.checked_sub(cost) {
            Some(left) => left,
            None => return false,
        };
        if stack.len() > left {
            return false;
        }
    }
    true
}

/// The bytes the element comes to as the bound counts them (its own and every node under it, each at least a byte), or `None` when that is past `cap` or the element nests deeper
/// than [`MAX_DEPTH`]: the walk of [`bounded_element`], which also says how much it took.
pub(crate) fn element_total(el: &RawElement, cap: usize) -> Option<usize> {
    let mut left = cap.checked_sub(element_cost(el))?;
    if el.children.len() > left {
        return None;
    }
    let mut stack: Vec<(&RawNode, usize)> = el.children.iter().map(|c| (c, 2)).collect();
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_DEPTH {
            return None;
        }
        let cost = node_cost(node, depth, &mut stack);
        left = left.checked_sub(cost)?;
        if stack.len() > left {
            return None;
        }
    }
    Some(cap.saturating_sub(left))
}

/// The bytes the node comes to as the bound counts them (itself and every node under it, each at least a byte, the node at depth 1 as [`bounded`] puts it), or `None` when that is past
/// `cap` or it nests deeper than [`MAX_DEPTH`]: what a caller that takes each of several nodes from one budget takes for this one.
pub(crate) fn node_total(node: &RawNode, cap: usize) -> Option<usize> {
    let mut left = cap;
    let mut stack: Vec<(&RawNode, usize)> = vec![(node, 1)];
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_DEPTH {
            return None;
        }
        let cost = node_cost(node, depth, &mut stack);
        left = left.checked_sub(cost)?;
        if stack.len() > left {
            return None;
        }
    }
    Some(cap.saturating_sub(left))
}

/// The bytes an element of the name `name` and the attributes `attrs` comes to beside its children, as [`element_total`] counts an element's own (its name twice, each attribute and
/// its quotes, the punctuation), or `None` past `cap`: an element made of pieces the model holds apart (a page's name and its kept attributes), charged before it is made.
pub(crate) fn head_total<'a>(name: &str, attrs: impl Iterator<Item = (&'a str, &'a str)>, cap: usize) -> Option<usize> {
    let mut total = name.len().saturating_mul(2).saturating_add(5);
    for (k, v) in attrs {
        total = total.saturating_add(k.len()).saturating_add(v.len()).saturating_add(4);
        if total > cap {
            return None;
        }
    }
    (total <= cap).then_some(total)
}

/// Whether the element comes to at most `cap` bytes of markup and nests no deeper than [`MAX_DEPTH`].
pub(crate) fn bounded_element(el: &RawElement, cap: usize) -> bool {
    match cap.checked_sub(element_cost(el)) {
        Some(left) if el.children.len() <= left => walk(el.children.iter().map(|c| (c, 2)).collect(), left),
        _ => false,
    }
}

/// What a refusal of the base the model writer made reads as: the reader's own words for a cap, the save's fault for anything else.
fn made_error(e: OdgError) -> WriteError {
    match e {
        OdgError::Limit { kind, max } => WriteError::Limit { what: kind.what(), max },
        OdgError::TooComplex { what, max } => WriteError::Limit { what, max },
        other => WriteError::SelfCheck(format!("the package made to write the drawing onto does not read: {other} ({})", other.class())),
    }
}

/// **What the model writer refuses of a drawing before it writes a byte, and what a save across to a VSDX type of a drawing that holds an `.odg`'s data refuses too** (the crossing
/// refuses what the plain visit refuses, **by this one rule, which both call**, so that the two cannot drift again): **a picture the drawing shows whose bytes are in no format the `.odg` reader
/// holds** (PNG, JPEG, GIF, BMP, EMF, SVG and WebP, by their first bytes: `super::elements::picture::media_type_of`; WMF, TIFF and bytes of no kind are none), on a page, in a group or not. A save of such a drawing as an `.odg` writes every picture as a new
/// one and refuses it (`super::elements::picture::WORDS_NOT_DRAWN`, which `picture_text` says of the frame it is writing too). An evidence run found that the crossing finished where the plain visit refused, and
/// lost what it could not say: a table, an embedded object (whose replacement picture LibreOffice writes in its own metafile format) or a picture of another format went through a VSDX file as a
/// plain rectangle with its data in DiaCraft's, so the `.odg` written at the end of the trip had fewer frames, images, tables and objects, and lost the paragraphs of the tables' cells, with no word.
/// → the words of the refusal, `None` when the drawing holds no such picture. The walk is one look at each shape of each page, with a stack of its own for the members of groups (no recursion).
pub fn model_refusal(doc: &Document) -> Option<&'static str> {
    let mut stack: Vec<&diacraft_doc::ShapeList> = doc.pages.iter().map(|page| &page.shapes).collect();
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            if !shape.children.is_empty() {
                stack.push(&shape.children);
                continue;
            }
            let undrawn = super::elements::shapes::is_new_picture(shape)
                && shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|media| elements::picture::media_type_of(media).is_none());
            if undrawn {
                return Some(super::elements::picture::WORDS_NOT_DRAWN);
            }
        }
    }
    None
}

/// **The drawing as the file the model writer wrote holds the VSDX data that rides in it**: `doc` without the VSDX parts that the model writer takes out of what rides when it writes a
/// carried object as an object frame (the embedding is the file's `Object N`), and without the relationships that named them. `None` when the drawing holds no carried object. A caller that saves into
/// a file this writer wrote gives the splice writer the drawing this way: it is given the drawing the file was written from, and the embedding the file does not carry is no edit. Bounded by the
/// cap of steps a save takes (a walk of the drawing's shapes, each a step).
///
/// # Errors
/// [`WriteError::Limit`] when the walk is past the cap of steps a save takes.
pub fn without_carried_objects(doc: &Document) -> Result<Option<Document>, WriteError> {
    objects::without_carried(doc, &mut WriteWork::default())
}

/// Writes the drawing `doc` from the model alone: **the splice writer run on a package made for the occasion**, in three steps.
///
/// 1. **The plan** ([`plan::of`]): what the model asks of the package, and what it cannot say. The first page that is not a background gives the size
///    the package is made for, the kind (a drawing or a template) is the one asked for or the model's own, and the parts the model holds are put in
///    order. What an `.odg` cannot say rides in DiaCraft's own folder and document file, and what is still refused is refused in words ([`plan`]).
/// 2. **The package** ([`package::build`]): [`crate::package::base::parts`] gives `content.xml` and `styles.xml` of one page and the layers;
///    `meta.xml` ([`meta`]), `settings.xml` and the manifest ([`manifest`]) are written from what the model holds in their place; the model's own
///    package entries (`Basic/`, `Scripts/`, the folders of embedded objects and their replacement pictures, `Configurations2/`, embedded fonts,
///    signatures, `manifest.rdf`, the thumbnail, any other) are put in as they are, each with its row. This is the package at document and package
///    level: what a splice would call the file as it was read.
/// 3. **The splice**: the package is read, as a file the drawing was opened from is, and [`super::write_counted`]'s splice is given it as the
///    original. Every page of the model but the one the package was made for is a new page, every shape a new shape, and what the model holds of the
///    document that the package lacks is DiaCraft's document file's, as for any save. A shape the splice writer cannot write as a new one is refused
///    in its words, and [`SaveNote::NewShapeUnwritten`](crate::SaveNote::NewShapeUnwritten) says what a new shape held that was not written; a
///    shape's text is written from the model by [`text_model`].
///
/// **Content stamp** ([`WriteOptions::content_unchanged`](crate::WriteOptions::content_unchanged)): with it, `meta.xml`'s generator and
/// the thumbnail are written as the model holds them (the splice writes neither); without it, the generator is DiaCraft's and the thumbnail is the
/// one passed, as an edited save writes them. A package with a signature gets the stale-signature note every time: the parts a signature covers
/// always differ after a trip (§4.4).
///
/// **Determinism** (§1.6): the same model and options give the same bytes. Nothing here reads a clock or iterates a hash; the entries are in one
/// order, and [`diacraft_container`]'s writer writes a fixed time.
///
/// **Cost and memory.** A part's bytes are the model's (`Arc`), and the package made holds them once more, the read of it a third time, and the
/// package the splice makes a fourth: the plan refuses a model whose parts would pass [`Limits::max_write_memory`] that way before anything is made
/// (from the lengths the parts state), in the splice's own words ([`WriteError::Limit`], "bytes of memory a save holds"), and every buffer the
/// package takes is made by `try_reserve` ([`diacraft_container::zip::ArchiveWriter`]).
pub(super) fn write(doc: &Document, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    // The pages in the order a file reads them, the background pages after the others, which the index this save gives is in.
    let ordered = crate::write::changes::structure::file_order(doc);
    let doc = ordered.as_ref().unwrap_or(doc);
    // The drawing as the caller gave it: what the index this save gives holds as the pages saved (`ShapeIndex::hold_pages_of`), whatever copy of it the splice below is handed.
    let given = doc;
    let limits: &Limits = &options.limits;
    write_phases::prepare_save(doc, options, work)?;
    let write_phases::CarriedDocs { carried, stripped, rels: carried_rels } = write_phases::carry_and_strip(doc, work)?;
    let doc = stripped.as_ref().or_else(|| carried.as_ref().map(|c| &c.doc)).unwrap_or(doc);
    let (plan, built) = write_phases::plan_and_build(doc, options, &carried_rels, work)?;
    let base = built.bytes;
    let mut index = write_phases::read_package(&base, limits)?;
    write_phases::set_package_page(&mut index, doc, &plan);
    let original = OriginalPackage { bytes: &base, index: &index };
    let write_phases::Splice { model, stamped, splice, first_work, spliced } = write_phases::splice_model(doc, &plan, options, &original, work)?;
    let mut spliced = spliced;
    write_phases::stamp_carried_texts(&mut spliced, &model, limits, &splice, first_work, work, &original);
    work.formats = std::collections::HashMap::new();
    work.keep_meta = false;
    work.model_path = false;
    let written = spliced?;
    drop(base);
    Ok(write_phases::finish_written(written, given, doc, built.left, plan.signed, stamped, work))
}

/// The fingerprint of the formatting of the text of each shape of the package `bytes` that carries its text, or the rows of it, in DiaCraft's data, as a read of it gives (`fingerprint::format_fp`),
/// by the place of the shape's page in `model` and the shape's `ID`. `None` when the package is too large to read beside what a save holds, or does not read (the save keeps the file it has). The read
/// is charged to the bytes the save may scan before it starts, and it is not started when the files it inflates beside its parts are past the memory it may hold.
pub(super) fn formats_of(
    bytes: &[u8],
    model: &Document,
    limits: &Limits,
    work: &mut WriteWork,
) -> Option<std::collections::HashMap<(usize, u32), crate::ext::fingerprint::Fp>> {
    if crate::fault::refuse_next_formats() {
        return None;
    }
    // The read holds the file's model beside the save's: the figure the plan's gate holds a package to.
    if u64::try_from(bytes.len()).ok()?.saturating_mul(5) > limits.max_write_memory {
        return None;
    }
    work.charge_scan(bytes.len(), limits).ok()?;
    // A read inflates every picture the drawing names before it looks at its media budget: they must fit the memory the read may hold at the sizes the package states.
    if Form::of(bytes) != Form::Flat && crate::package::open(bytes, limits, &mut work.package).ok()?.media_inflated() > limits.max_write_memory {
        return None;
    }
    work.format_reads = work.format_reads.saturating_add(1);
    let (result, report) = crate::read::read_partial(bytes, limits);
    work.reread_inflated = work.reread_inflated.saturating_add(report.work.package.inflated);
    result.ok()?;
    let mut out = std::collections::HashMap::new();
    for at in 0..report.index.pages() {
        let page = report.index.page(at)?;
        let Some(id) = page.page_id() else { continue };
        let Some(place) = model.pages.iter().position(|p| p.id == id) else { continue };
        for (shape, fp) in page.formats() {
            out.insert((place, shape), fp);
        }
    }
    Some(out)
}

/// The model with what the document file and the `DiaCraft/` entries carry of the VSDX data taken out of the document, its pages and its styles: the elements and attributes no ODF
/// markup says, the slots' `vsdx` and `native` sides, the relationship and the part of each page. **The shapes keep theirs**: their own styles carry them (tier 2).
fn strip_carried(mut doc: Document) -> Document {
    // Only the Snap & Glue words of the document's unknown nodes stay: they are `settings.xml`'s.
    let words = doc.snap_words();
    doc.passthrough = diacraft_doc::Passthrough::new();
    doc.set_snap_words(&words);
    fn slot<T: Default + Clone + PartialEq>(ext: &mut diacraft_doc::Ext<T>) {
        if !ext.is_empty() {
            let side = ext.make_mut();
            side.vsdx = diacraft_doc::VsdxRest::default();
            side.native = diacraft_doc::Kept::default();
            ext.tidy();
        }
    }
    fn sheet(sheet: &mut Arc<diacraft_doc::Sheet>) {
        if !sheet.raw.is_empty() || !sheet.passthrough.is_empty() || !sheet.ext.is_empty() {
            let s = Arc::make_mut(sheet);
            s.raw = RawAttrs::new();
            s.passthrough = diacraft_doc::Passthrough::new();
            slot(&mut s.ext);
        }
    }
    slot(&mut doc.ext);
    sheet(&mut doc.sheet);
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let holds = !page.raw.is_empty()
            || !page.passthrough.is_empty()
            || page.rel_id.is_some()
            || page.part_name.is_some()
            || !page.ext.is_empty()
            || !page.sheet.raw.is_empty()
            || !page.sheet.passthrough.is_empty()
            || !page.sheet.ext.is_empty();
        if !holds {
            continue;
        }
        if let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) {
            page.raw = RawAttrs::new();
            page.passthrough = diacraft_doc::Passthrough::new();
            page.rel_id = None;
            page.part_name = None;
            slot(&mut page.ext);
            sheet(&mut page.sheet);
        }
    }
    for at in 0..doc.styles.len() {
        let Some(style) = doc.styles.get(at) else { continue };
        if style.raw.is_empty()
            && style.passthrough.is_empty()
            && style.ext.is_empty()
            && style.sheet.raw.is_empty()
            && style.sheet.passthrough.is_empty()
            && style.sheet.ext.is_empty()
        {
            continue;
        }
        if let Some(style) = doc.styles.get_mut(at).map(Arc::make_mut) {
            style.raw = RawAttrs::new();
            style.passthrough = diacraft_doc::Passthrough::new();
            slot(&mut style.ext);
            sheet(&mut style.sheet);
        }
    }
    doc
}

/// The names of the entries the writer makes itself, which no part of the model may take.
pub(crate) fn reserved(name: &str) -> bool {
    matches!(name, "mimetype" | "content.xml" | "styles.xml" | "META-INF/manifest.xml") || name == crate::ext::docfile::PATH
}

/// Names that are in `names` twice, for the refusal of a model whose parts are named alike.
pub(crate) fn repeated<'a>(names: impl Iterator<Item = &'a str>) -> bool {
    let mut seen: HashSet<&str> = HashSet::new();
    names.into_iter().any(|name| !seen.insert(name))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/write/model/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/write/model/kani_proofs.rs"]
mod kani_proofs;
