//! The memory a save holds for the trees the document file's writer makes: each tree's is taken from the save's room ([`WriteWork::hold`]) **before** the tree is made, and all of it is given back together once the file's bytes are made.

use super::body::{self};
use super::names::Gone;
use super::section_order;
use crate::delmarkers::Markers;
use crate::ext::connects::KeptGlue;
use crate::ext::docfile::MAX_THEMES;
use crate::ext::docfile::MOST_BYTES;
use crate::ext::docfile::Native;
use crate::ext::docfile::Steps;
use crate::ext::docfile::WORDS_MEMORY;
use crate::ext::docfile::WORDS_MORE_THAN_THE_FILE_HOLDS;
use crate::ext::docfile::WORDS_STEPS;
use crate::ext::docfile::el;
use crate::ext::docfile::small;
use crate::given::Given;
use crate::write::{WriteError, WriteWork};
use diacraft_container::xml::{El, Node};
use diacraft_doc::cells_of;
use diacraft_doc::{Document, Sheet, SnapWords};
use diacraft_sheetxml::model::BlobId;
use diacraft_sheetxml::model::MemBlobs;
use diacraft_sheetxml::sheet_delta;
use diacraft_sort::SharedSort as _;
use std::sync::Arc;

/// The memory a save holds for the trees the document file's writer makes: each tree's is taken from the save's room ([`WriteWork::hold`]) **before** the tree is made, and
/// all of it is given back together once the file's bytes are made. A comparison of two models by the elements they would make holds nothing, since it saves nothing
/// ([`Gate::comparing`]).
pub(super) struct Gate<'w> {
    pub(super) work: Option<&'w mut WriteWork>,
    pub(super) taken: u64,
    /// The comparison of two models ([`Gate::comparing`]) takes the sections of a sheet in the order of their names, which no sheet's meaning depends on.
    pub(super) by_name: bool,
    /// For a flat drawing, the turned or flipped groups of the page whose face says their text block: their block cells are the markup's and no data.
    pub(super) face_said: std::collections::HashSet<u32>,
    /// The entries are made for the check of a flat drawing ([`flat_group_data`]): a frame or pose cell that holds a formula is then no data, since a flat drawing keeps none.
    pub(super) flat_check: bool,
    /// The groups the save puts an `ID` on in their entries, by the page's `ID` and the group's (`WriteWork::stamped_groups`): an entry is made for each, with `nth` where its name is not its own.
    pub(super) stamped: std::collections::HashSet<(u32, u32)>,
    /// The deleted-member markers taken out of the drawing whose entries are made, and those of the file read again, for the entries made of it ([`Gate::of_base`]).
    pub(super) markers: Arc<Markers>,
    pub(super) base_markers: Arc<Markers>,
    /// The groups the file is to hold under another name than their own, and those the file read again holds so, for the entries made of it.
    pub(super) given: Arc<Given>,
    pub(super) base_given: Arc<Given>,
    /// The connections no element says as they are (`ext::connects`), of the drawing and of the file read again.
    pub(super) glue: Arc<KeptGlue>,
    pub(super) base_glue: Arc<KeptGlue>,
    /// The pictures the markers show, which go in the file's list of pictures before the masters'.
    pub(super) blobs: MemBlobs,
}

impl<'w> Gate<'w> {
    pub(super) fn new(work: &'w mut WriteWork) -> Gate<'w> {
        let (markers, base_markers) = (Arc::clone(&work.del_markers), Arc::clone(&work.base_del_markers));
        let (given, base_given) = (Arc::clone(&work.given), Arc::clone(&work.base_given));
        let (glue, base_glue) = (Arc::clone(&work.kept_glue), work.base_kept_glue.clone().unwrap_or_default());
        Gate { work: Some(work), markers, base_markers, given, base_given, glue, base_glue, ..Gate::empty() }
    }

    /// A gate that holds nothing, of drawings with no marker.
    pub(super) fn empty() -> Gate<'static> {
        Gate {
            work: None,
            taken: 0,
            by_name: false,
            face_said: Default::default(),
            flat_check: false,
            stamped: Default::default(),
            markers: Arc::default(),
            base_markers: Arc::default(),
            given: Arc::default(),
            base_given: Arc::default(),
            glue: Arc::default(),
            base_glue: Arc::default(),
            blobs: MemBlobs::new(),
        }
    }

    /// What `run` makes of the file read again: the entries it makes hold that drawing's markers and connections and the names its groups were given.
    pub(super) fn of_base<T>(&mut self, run: impl FnOnce(&mut Self) -> T) -> T {
        std::mem::swap(&mut self.markers, &mut self.base_markers);
        std::mem::swap(&mut self.given, &mut self.base_given);
        std::mem::swap(&mut self.glue, &mut self.base_glue);
        let out = run(self);
        std::mem::swap(&mut self.markers, &mut self.base_markers);
        std::mem::swap(&mut self.given, &mut self.base_given);
        std::mem::swap(&mut self.glue, &mut self.base_glue);
        out
    }

    /// The gate of the comparison of two models by the elements they would make (`same`): it holds nothing, and **it takes a sheet's sections in the order of their names**:
    /// a sheet is matched by section key and never by place, and the order of the sections of a sheet is the file's own (a VSDX file's page sheet with a `User` section before its `Layer` section, which
    /// the reader of the `.odg` the save wrote gives back with the `Layer` section first). Compared in the order each model has them, an unedited save of such a drawing would be an edit.
    pub(super) fn comparing() -> Gate<'static> {
        Gate { by_name: true, ..Gate::empty() }
    }

    /// The two gates of the comparison of the drawing of a save with the file read again ([`Gate::comparing`]), each with what was taken out of the two.
    pub(super) fn of_both(work: &WriteWork) -> (Gate<'static>, Gate<'static>) {
        let gate = || Gate {
            markers: Arc::clone(&work.del_markers),
            base_markers: Arc::clone(&work.base_del_markers),
            given: Arc::clone(&work.given),
            base_given: Arc::clone(&work.base_given),
            glue: Arc::clone(&work.kept_glue),
            base_glue: work.base_kept_glue.clone().unwrap_or_default(),
            ..Gate::comparing()
        };
        let (now, mut then) = (gate(), gate());
        std::mem::swap(&mut then.markers, &mut then.base_markers);
        std::mem::swap(&mut then.given, &mut then.base_given);
        std::mem::swap(&mut then.glue, &mut then.base_glue);
        (now, then)
    }

    /// Takes `bytes` of the room a save has left, or refuses the save in words.
    pub(super) fn take(&mut self, bytes: u64) -> Result<(), WriteError> {
        if let Some(work) = self.work.as_deref_mut() {
            work.hold(bytes, WORDS_MEMORY)?;
            self.taken = self.taken.saturating_add(bytes);
            work.docfile_held = work.docfile_held.max(self.taken);
        }
        Ok(())
    }

    /// Whether the caller chose to leave out the macro projects of the other formats (`WriteOptions::drop_macros`).
    pub(super) fn drop_macros(&self) -> bool {
        self.work.as_deref().is_some_and(|w| w.drop_macros)
    }

    /// Whether the save is the model writer's (a drawing with no file of its own, written from the model alone).
    pub(super) fn model_path(&self) -> bool {
        self.work.as_deref().is_some_and(|w| w.model_path)
    }

    /// What the model writer made of the whole model's data, when the model this save is given is one it took that data out of.
    fn built(&self) -> Option<Arc<super::super::items::Built>> {
        self.work.as_deref().and_then(|w| w.built.clone())
    }

    /// Keeps the entries the document file's items name, for the save to put in the package.
    fn carried(&mut self, blobs: Vec<super::super::items::Blob>, built: &super::super::items::Built) {
        if let Some(work) = self.work.as_deref_mut() {
            work.carried = blobs;
            work.carried_classes = built.classes.clone();
            work.carried_macros = built.macros;
            work.carried_objects = built.objects;
            work.macros_dropped.clone_from(&built.macros_dropped);
        }
    }

    /// One more tree of a master was made.
    pub(super) fn made(&mut self) {
        if let Some(work) = self.work.as_deref_mut() {
            work.docfile_trees = work.docfile_trees.saturating_add(1);
        }
    }

    /// Gives back what was taken.
    pub(super) fn release(self) {
        if let Some(work) = self.work {
            work.release(self.taken);
        }
    }
}

/// The element that holds what `model` has that `native` lacks, under `attrs`, or `None` when it holds nothing and `attrs` say nothing.
pub(super) fn delta_el(
    name: &str,
    mut attrs: Vec<(String, String)>,
    model: &Sheet,
    native: &Sheet,
    gate: &mut Gate<'_>,
) -> Result<Option<El>, WriteError> {
    let d = sheet_delta(model, native);
    let mut gone: Vec<Gone> = d.cells.removed.iter().map(|n| Gone::Cell(n.as_str().to_owned())).collect();
    gone.extend(d.removed_sections.iter().cloned().map(Gone::Section));
    gone.shared_sort_by_cached_key(Gone::token);
    gone.dedup();
    let cells = cells_of(d.cells.changed.iter().map(|(n, c)| ((*n).clone(), (*c).clone())));
    let changed = d.sections.iter().map(|s| Arc::new(s.section.clone())).collect();
    let mut sections: Vec<Arc<diacraft_doc::Section>> = crate::ext::section_twins::with_twins(changed, &model.sections);
    if gate.by_name {
        // (A stable sort: two sections of one key keep the order they have, which is how they are told apart.)
        sections.shared_sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()).then(a.ix.cmp(&b.ix)));
    }
    if cells.is_empty() && sections.is_empty() && gone.is_empty() && attrs.is_empty() {
        return Ok(None);
    }
    if !gone.is_empty() {
        attrs.push(("gone".to_owned(), gone.iter().map(Gone::token).collect::<Vec<_>>().join(" ")));
    }
    let mut children = Vec::new();
    if !cells.is_empty() || !sections.is_empty() {
        let delta = Sheet { cells, sections, ..Sheet::default() };
        // The tree of the sheet is held before it is made: its cells and sections, and its own element.
        gate.take(body::tree_bytes(&crate::figures::of_sheet(&delta), 1))?;
        children.push(Node::El(body::sheet_node(&delta)?));
    }
    Ok(Some(el(name, attrs, children)))
}

/// What the document file holds of `doc`, as the children of the root in the order written, given the native markup `native`. `Err` for what the file
/// cannot hold, in words. **The memory of each tree is held before the tree is made** ([`Gate`]): the masters' from the figures of their models, a sheet's from its own.
pub(super) fn children(doc: &Document, native: &Native, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<El>, WriteError> {
    if doc.themes.len() > MAX_THEMES {
        return Err(WriteError::Unsupported("more themes than DiaCraft's document file holds (256, the most the VSDX reader keeps)"));
    }
    check_counts(doc)?;
    let mut out: Vec<El> = Vec::new();
    if let Some(data) = &doc.diacraft {
        out.push(el("data", Vec::new(), vec![Node::El(diacraft_sheetxml::passthrough::to_tree(data))]));
    }
    push_windows(doc, &mut out);
    out.extend(words_el(&doc.snap_words()));
    push_small_entries(doc, native, steps, gate, &mut out)?;
    push_items(doc, gate, &mut out)?;
    let mut pictures = master_pictures(doc, steps, gate)?;
    let (masters, written) = master_trees(doc, &mut pictures, gate)?;
    check_pictures(&pictures, written)?;
    out.extend(body::blob_els(&pictures));
    out.extend(masters);
    for theme in doc.themes.iter() {
        out.push(el("theme", vec![("part".to_owned(), theme.part.to_string())], vec![Node::Text(body::base64_text(&theme.bytes))]));
    }
    if !doc.colors.is_empty() {
        let rows = doc
            .colors
            .iter()
            .map(|c| Node::El(el("color", vec![("ix".to_owned(), c.ix.to_string()), ("rgb".to_owned(), c.rgb.to_string())], Vec::new())));
        out.push(el("colors", Vec::new(), rows.collect()));
    }
    Ok(out)
}

/// The counts the reader refuses a file for (`apply`), said before a tree of the file is made: a model of more masters or colours than a drawing holds is no file.
fn check_counts(doc: &Document) -> Result<(), WriteError> {
    if doc.masters.len() > diacraft_doc::MAX_MASTERS {
        return Err(WriteError::Limit {
            what: "masters in DiaCraft's document file (the most a drawing holds, and the most the reader reads)",
            max: diacraft_doc::MAX_MASTERS as u64,
        });
    }
    if doc.colors.len() > diacraft_doc::MAX_COLOR_ENTRIES {
        return Err(WriteError::Limit {
            what: "colours in DiaCraft's document file (the most a drawing holds, and the most the reader reads)",
            max: diacraft_doc::MAX_COLOR_ENTRIES as u64,
        });
    }
    Ok(())
}

/// The window settings: the windows part the model holds them in, whole, as `data` holds DiaCraft's own data. No item of `settings.xml` is read for
/// them yet (leaves `GridIsVisible` to a later task), so this file is their place in an `.odg`.
fn push_windows(doc: &Document, out: &mut Vec<El>) {
    if let Some(windows) = doc.vsdx.as_ref().and_then(|held| held.windows.as_deref()) {
        out.push(el("windows", Vec::new(), vec![Node::El(diacraft_sheetxml::passthrough::to_tree(windows))]));
    }
}

/// The pictures of the markers are listed with the masters', from a list of this file alone.
fn push_small_entries(doc: &Document, native: &Native, steps: &mut Steps, gate: &mut Gate<'_>, out: &mut Vec<El>) -> Result<(), WriteError> {
    gate.blobs = MemBlobs::new();
    out.extend(small(doc, native, steps, gate)?);
    out.extend(style_entries(doc, native, gate)?);
    Ok(())
}

/// The VSDX data an `.odg` has no place for, as items, and the entries of its bytes.
fn push_items(doc: &Document, gate: &mut Gate<'_>, out: &mut Vec<El>) -> Result<(), WriteError> {
    let mut built = match gate.built() {
        Some(done) => (*done).clone(),
        None => super::super::items::build(doc, gate.drop_macros())?,
    };
    out.append(&mut built.elements);
    let blobs = std::mem::take(&mut built.blobs);
    gate.carried(blobs, &built);
    Ok(())
}

/// The masters: their pictures first, as a list of the file's own, and then each master as the codec's element. The trees of all of them are held at once, so the
/// memory of all of them is held before the first is made.
fn master_pictures(doc: &Document, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<MemBlobs, WriteError> {
    let figures = crate::figures::of_masters(doc.masters.iter());
    if !steps.take(figures.steps) {
        return Err(WriteError::Unsupported(WORDS_STEPS));
    }
    gate.take(body::tree_bytes(&figures, doc.masters.len() as u64))?;
    Ok(std::mem::take(&mut gate.blobs))
}

/// What the trees made will be as bytes is counted as each is made, and the loop stops at the cap of the file: a file past it is refused, so the trees of the masters
/// after the one that took it past are never made (a model of 12 masters of 100 MB each would make 12 trees before the file is refused).
fn master_trees(doc: &Document, pictures: &mut MemBlobs, gate: &mut Gate<'_>) -> Result<(Vec<El>, u64), WriteError> {
    let mut masters: Vec<El> = Vec::new();
    let mut written = 0u64;
    for master in doc.masters.iter() {
        let tree = body::master_el(master, pictures)?;
        written = written.saturating_add(el_bytes(&tree));
        if written > MOST_BYTES as u64 {
            return Err(WriteError::Unsupported(WORDS_MORE_THAN_THE_FILE_HOLDS));
        }
        masters.push(tree);
        gate.made();
    }
    Ok((masters, written))
}

/// The pictures are base64 text in the file, once each: their size is known before the text is made.
fn check_pictures(pictures: &MemBlobs, written: u64) -> Result<(), WriteError> {
    let picture_bytes = (0..pictures.len())
        .filter_map(|at| pictures.entry(BlobId(u32::try_from(at).ok()?)))
        .fold(0u64, |sum, (bytes, _)| sum.saturating_add((bytes.len() as u64).div_ceil(3).saturating_mul(4)));
    if written.saturating_add(picture_bytes) > MOST_BYTES as u64 {
        return Err(WriteError::Unsupported(WORDS_MORE_THAN_THE_FILE_HOLDS));
    }
    Ok(())
}

/// The element that holds the Snap & Glue words of `DocumentSettings`: an attribute for each word the document has, one for its isometric angles when it has any, and no
/// element when it has none of them.
fn words_el(words: &SnapWords) -> Option<El> {
    let mut attrs: Vec<(String, String)> =
        [("glue", &words.glue), ("snap", &words.snap), ("extensions", &words.extensions), ("dynamic-grid", &words.dynamic_grid)]
            .into_iter()
            .filter_map(|(name, word)| word.as_ref().map(|w| (name.to_owned(), w.to_string())))
            .collect();
    if !words.angles.is_empty() {
        // The texts apart by one blank: a text of blanks is no angle, and one with a blank in it is two.
        attrs.push(("angles".to_owned(), words.angles.iter().map(|a| &**a).collect::<Vec<_>>().join(" ")));
    }
    (!attrs.is_empty()).then(|| el("words", attrs, Vec::new()))
}

/// The entries for the style sheets whose sheet differs from the one the file's own markup gives: the cells and sections that differ, whole, and the names of
/// those the model lacks. A style is keyed by the name the file holds it by, and gives its `NameU` (`name-u`) and the name it is shown by (`display`) when the markup gives another, or says in `gone`
/// that it has none. **The root is keyed by `root="1"`** (the model
/// writer carries the root's sheet and names, since the package it makes holds the root the reader makes of the file's defaults), and **a style whose links are not the ones the markup gives** (a
/// style whose three links name different style sheets, which an OpenDocument style cannot say) says its own in `line-style`, `fill-style` and `text-style` (`-` for none, else the number).
/// **A style whose `ID` is not its place says its `ID` in `id`**: the file numbers the style sheets by their places, and the links of the model (the entry's own, a shape's, a
/// style's) are `ID`s, which the reader gives back. **A style whose sections stand in another order than the reader would put them in says it in `order`** ([`section_order`]).
fn style_entries(doc: &Document, native: &Native, gate: &mut Gate<'_>) -> Result<Vec<El>, WriteError> {
    let mut out: Vec<El> = Vec::new();
    for (at, style) in doc.styles.iter().enumerate() {
        let Some(n) = native.styles.get(at) else { continue };
        let root = at == 0;
        let mut attrs: Vec<(String, String)> = Vec::new();
        let mut entry = false;
        if root {
            // The root has no style element: it is keyed by its place.
            attrs.push(("root".to_owned(), "1".to_owned()));
        } else {
            let Some(name) = n.name_u.as_deref() else { continue };
            attrs.push(("name".to_owned(), name.to_owned()));
        }
        // The names the markup does not give, and those it gives a sheet that has none (every common style has a name).
        let mut lacks: Vec<String> = Vec::new();
        for (key, now, then, none) in [("name-u", &style.name_u, &n.name_u, Gone::NameU), ("display", &style.name, &n.name, Gone::Name)] {
            if now == then {
                continue;
            }
            entry = true;
            match now {
                Some(now) => attrs.push((key.to_owned(), now.to_string())),
                None => lacks.push(none.token()),
            }
        }
        // The `ID` of a style sheet that is not at the place the file numbers it by: the reader gives the style at place *p* the `ID` *p*, and this is the `ID` it had.
        if !root && u32::try_from(at).ok() != Some(style.id) {
            attrs.push(("id".to_owned(), style.id.to_string()));
            entry = true;
        }
        // The links the markup does not give (the root's are none, and the reader's root holds none).
        for (key, now, then) in [
            ("line-style", style.sheet.links.line, n.sheet.links.line),
            ("fill-style", style.sheet.links.fill, n.sheet.links.fill),
            ("text-style", style.sheet.links.text, n.sheet.links.text),
        ] {
            if now != then {
                attrs.push((key.to_owned(), now.map_or_else(|| "-".to_owned(), |link| link.to_string())));
                entry = true;
            }
        }
        // The order of its sections, where the reader would put them in another. (A comparison takes them by their names, whatever their order: [`Gate::comparing`].)
        if !gate.by_name
            && let Some(order) = section_order::said(&style.sheet, &n.sheet)
        {
            gate.take(order.len() as u64)?;
            attrs.push(("order".to_owned(), order));
            entry = true;
        }
        // What the style held in an earlier ODF version's form, which the file says in 1.4's (`odf14`): the source's form, for a read to give back.
        // (Only the model writer writes a style in 1.4's form: a save into the file writes its styles as the file has them.)
        let model_path = gate.work.as_ref().is_some_and(|w| w.model_path);
        let form = match (gate.work.as_deref(), style.ext.get()) {
            (Some(work), Some(data)) if model_path && !root => super::super::odf14::cached(work, at, &data.odf),
            _ => None,
        };
        let older = form.as_ref().map(|f| &f.older);
        entry |= older.is_some_and(|o| !o.is_empty());
        // A size of 0 is written as the least the file takes (`runs::LEAST_FONT_SIZE`), which the markup then gives: the style's `Character` rows ride, with the 0.
        let mut native_sheet = Arc::clone(&n.sheet);
        if model_path && crate::write::paragraphs::runs::holds_zero_size(&style.sheet) {
            Arc::make_mut(&mut native_sheet).sections.retain(|s| s.name.as_str() != "Character");
        }
        if let Some(mut e) = delta_el("style", attrs, &style.sheet, &native_sheet, gate)?
            && (entry || e.children.iter().any(|c| matches!(c, Node::El(_))) || e.attr("gone").is_some())
        {
            put_gone(&mut e, lacks);
            if let Some(older) = older {
                e.children.extend(older_els(older).into_iter().map(Node::El));
            }
            out.push(e);
        }
    }
    Ok(out)
}

/// Puts `tokens` in the entry's `gone` list, after those it holds.
fn put_gone(entry: &mut El, tokens: Vec<String>) {
    if tokens.is_empty() {
        return;
    }
    let tokens = tokens.join(" ");
    match entry.attrs.iter_mut().find(|(key, _)| key == "gone") {
        Some((_, list)) => {
            list.push(' ');
            list.push_str(&tokens);
        }
        None => entry.attrs.push(("gone".to_owned(), tokens)),
    }
}

/// The `older` children of a style's entry: one for each property left out (`key`, `value`), each list style named (`named`), and each label width brought to 0 (`list`, `level`, `width`).
fn older_els(older: &super::super::odf14::Older) -> Vec<El> {
    let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    let mut out: Vec<El> = older.dropped.iter().map(|(k, v)| el("older", vec![pair("key", k), pair("value", v)], Vec::new())).collect();
    out.extend(older.named.iter().map(|n| el("older", vec![pair("named", n)], Vec::new())));
    out.extend(older.labels.iter().map(|(l, lv, w)| el("older", vec![pair("list", l), pair("level", lv), pair("width", w)], Vec::new())));
    out
}

/// What the element `root` is as bytes in the file, at the least: the names, the attributes' names and values and the text in it, and the marks round them, walked with a stack
/// of its own. It is a bound for a loop that stops when the file would be past [`MOST_BYTES`], not the file's exact size (which [`written`] makes and checks).
fn el_bytes(root: &El) -> u64 {
    let mut bytes = 0u64;
    let mut stack: Vec<&El> = vec![root];
    while let Some(e) = stack.pop() {
        // `<name` and `/>`, and a space, `=""` and the quotes for each attribute.
        bytes = bytes.saturating_add(e.name.len() as u64 + 3);
        for (k, v) in &e.attrs {
            bytes = bytes.saturating_add(k.len() as u64 + v.len() as u64 + 4);
        }
        for n in &e.children {
            match n {
                Node::El(child) => stack.push(child),
                Node::Text(t) | Node::CData(t) | Node::Comment(t) => bytes = bytes.saturating_add(t.len() as u64),
                Node::Pi { target, data } => bytes = bytes.saturating_add(target.len() as u64 + data.len() as u64),
            }
        }
    }
    bytes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/gate/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/gate/fixtures.rs"]
mod fixtures;
