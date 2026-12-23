//! The phases of splitting one XML part: building the scan's list of what it is asked for, scanning, placing the pages, writing the master pages, markers and styles, and making the part's bytes.

use std::collections::{BTreeSet, HashSet};

use crate::index::{PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::write::elements::frame::Editor;
use crate::write::paragraphs::text::TextStyles;
use crate::write::splice::Splicer;
use crate::write::splice::styles::markers::Def;
use crate::write::{
    Ask, Fam, HrefAt, LenUnit, PageDiff, PageOutputs, PartCtx, PartKind, PartOut, PartSplice, SaveNote, WriteError, WriteWork, auto_styles_at,
    changes::plan, changes::structure, elements::shapes, other_names, place_written,
};
use crate::write::{changes, markup, markup::scan, model, styling};

/// What the scan of the part is asked for and the names the splice of the part holds.
struct Plan {
    ask: Ask,
    content: bool,
    structural: bool,
    puts_styles: bool,
    wants_book: bool,
    others: Vec<(Fam, String)>,
    common_names: Vec<String>,
}

/// The state of one part's splice as its phases run.
struct PartState<'a, 'p> {
    part_ctx: &'a PartCtx<'p>,
    held: &'a ShapeIndex,
    pages: &'a [&'a PageDiff],
    kind: PartKind,
    content: bool,
    structural: bool,
    puts_styles: bool,
    wants_book: bool,
    others: Vec<(Fam, String)>,
    common_names: Vec<String>,
    flat: bool,
    scan_pages: Vec<scan::ScanPage>,
    scopes: scan::Scopes,
    hrefs: Vec<HrefAt>,
    defs: Vec<scan::StyleDef>,
    layouts: Vec<scan::LayoutDef>,
    kids: Vec<scan::Kid>,
    max_id: u64,
    body: Option<scan::BodyAt>,
    drawing_scope: Option<u32>,
    version: Option<String>,
    common: Option<scan::CommonStyles>,
    held_markers: Vec<scan::MarkerDef>,
    common_styles: Vec<scan::CommonStyleDef>,
    marker_refs: BTreeSet<Def>,
    faces: Vec<scan::FaceDef>,
    fonts: Option<scan::FaceDecls>,
    children: [Option<scan::RootChild>; 8],
    master_styles: Option<scan::CommonStyles>,
    layer_set: Option<scan::CommonStyles>,
    doc_layers: Vec<scan::LayerTag>,
    auto: Option<scan::AutoStyles>,
    office: Option<String>,
    fonts_at: Option<usize>,
    book: Option<styling::styles::StyleBook>,
    out: PageOutputs,
    ord_map: Vec<usize>,
    masters_inserted: Vec<usize>,
    masters_removed: Vec<usize>,
    wrote_markers: BTreeSet<Def>,
    written_markers: BTreeSet<Def>,
    removed_markers: BTreeSet<Def>,
}

/// Splices one part: loads its bytes, runs each phase and returns the part made with what the checks read of it.
pub(in crate::write) fn run<'a, 's, 'o, 'p>(args: PartSplice<'a, 's, 'o, 'p>) -> Result<(Vec<u8>, PartOut), WriteError> {
    let mut args = args;
    let mut part = {
        let source = &mut *args.source;
        let work = &mut *args.work;
        source.part(args.name, work)?.ok_or(WriteError::Mismatch("the part a change reaches is not in the package"))?
    };
    if diacraft_container::xml_scan::is_utf16(&part) {
        return Err(WriteError::Unsupported("a change to a part written in UTF-16"));
    }
    let plan = build_ask(&mut args)?;
    let mut scan = markup::scan::scan_part_asking(&part, args.kind, &plan.ask, args.limits, &mut *args.work)?;
    // The hyperlinks a change reaches into are divided first, and the save is made on the part that holds them so.
    if let Some(divided) = markup::links::divide(&part, &mut scan, args.pages, args.limits, &mut *args.work)? {
        scan = markup::scan::scan_part_asking(&divided, args.kind, &plan.ask, args.limits, &mut *args.work)?;
        part = divided.into();
    }
    let bytes: &[u8] = &part;
    let mut state = part_state(&args, scan, plan);
    anchors(&mut state, bytes, args.limits, &mut *args.work)?;
    let PartSplice { kind, part_ctx, pictures, limits, work, notes, .. } = args;
    let mut editor = Editor {
        bytes,
        splicer: Splicer::new(bytes),
        scopes: std::mem::take(&mut state.scopes),
        work,
        limits,
        notes,
        height: 0.0,
        unit: LenUnit::Cm,
        book: state.book.take(),
        kids: std::mem::take(&mut state.kids),
        kid_edits: Vec::new(),
        renamed: std::collections::BTreeMap::new(),
        inserted: Vec::new(),
        zero: Vec::new(),
        tier2_edited: Vec::new(),
        max_id: state.max_id,
        legacy: scan::is_legacy(state.version.as_deref()),
        markers: BTreeSet::new(),
        texts: TextStyles::new(std::mem::take(&mut state.faces)),
        fonts: state.fonts.take(),
        fonts_at: state.fonts_at,
        part: kind,
        flat: state.flat,
        office: state.office.take(),
        pictures,
        style_names: &part_ctx.styles.names,
        paragraph_sheets: &part_ctx.styles.paragraph,
        common_text: String::new(),
        kept: shapes::KeptMarkup::default(),
        doc: part_ctx.doc,
        resolver: diacraft_doc::Resolver::new(part_ctx.doc),
        declared_layers: None,
        commons: state.common_names.iter().chain(state.common_styles.iter().map(|d| &d.name)).cloned().collect(),
        rich: None,
        part_names: None,
        picture_names: None,
        onto_targets: HashSet::new(),
    };
    apply_places(&mut state, &mut editor)?;
    masters(&mut state, &mut editor)?;
    markers_and_styles(&mut state, &mut editor)?;
    finish_editor(&state, &mut editor)?;
    finish_part(&mut state, editor)
}

/// Builds the scan's ask: the styles it looks at, the held names, the other part's common names, markers, moved pages, layer flags, comments and kept bindings.
///
/// The styles of the part are looked at when a shape is restyled, and when a shape is taken out: its styles may be left with no one to name them. A retext of a custom shape
/// writes into its style too (`draw:auto-grow-height`), so the styles are looked at for one. A flipped picture's mirror is in its own style.
/// **A connector of the file glued to a shape is numbered by the shape's style** (`diacraft:glue="own"` says the shape's glue ids start at its own points):
/// the styles of the part are looked at for it, and none is written.
/// **The names the file's shapes held for their automatic styles**: the model writer writes a style under the name its shape held while the shape's style
/// is as it was, so no style the save makes anew takes such a name.
/// **The names the file's paragraphs and runs held for their automatic styles**: the model writer writes a style under the name its paragraph held while
/// the row it rests on is as it was, so no new style of this save may take such a name.
/// The names of the common styles of the other part (`styles.xml`, when this is `content.xml`), which no new automatic style takes: a reader that
/// looks a name up among the common styles as well would find two styles of it. The part's own common styles (a flat drawing's, a master page's in `styles.xml`) are
/// avoided by the scan of its own bytes (`styles::count_refs`: a name some attribute holds, whatever it names).
/// What a shape glued to anew holds says how its points are named (`flip::Editor::placed_glue`).
/// The styles of `styles.xml` are looked at for the markers they name when a marker may be taken out. (Only the splice of `styles.xml` is given any:
/// `content.xml` is spliced first, and what it orphans is known when it has been.)
/// A page that moves, is renamed or is added is looked at by its name, its master page and its place: the styles are asked for as for the names of a page.
/// The pages whose own layer set has flags to write: its layers are noted.
/// The pages whose annotation children a save takes out: those whose comments it rewrites.
/// A save that writes a page's comments asks for the prefixes the pages' holder binds to the namespaces an annotation is in.
/// A save that puts a new callout, dimension line or 3-D scene, or a new shape in a hyperlink, writes the markup it kept against the bindings of the element that holds the pages.
fn build_ask(args: &mut PartSplice<'_, '_, '_, '_>) -> Result<Plan, WriteError> {
    let source = &mut *args.source;
    let kind = args.kind;
    let pages = args.pages;
    let part_ctx = args.part_ctx;
    let limits = args.limits;
    let work = &mut *args.work;
    let content = kind == PartKind::Content;
    let structural = content && part_ctx.structure.any();
    let backing = &part_ctx.plans.back;
    let restyled = pages.iter().any(|p| {
        let mirrored = |s: &changes::compare::ShapeDiff| s.flip.as_ref().is_some_and(|f| f.changed() || f.now != (false, false));
        p.shapes.iter().any(|s| s.style.is_some() || s.text.is_some() || s.tier2.is_some() || mirrored(s)) || !p.new.is_empty() || !p.faces.is_empty()
    }) || (content && part_ctx.added.iter().any(|p| !p.new.is_empty()))
        || (!content && backing.masters.iter().any(|m| m.contents.as_ref().is_some_and(|d| !d.new.is_empty())));
    let puts_styles = restyled
        || pages.iter().any(|p| !p.deleted.is_empty())
        || (content && !part_ctx.structure.deleted.is_empty())
        || (!content && !backing.removed.is_empty());
    let wants_book = puts_styles || pages.iter().any(|p| p.glue.iter().any(|g| g.to.is_some()));
    let mut others: Vec<(Fam, String)> = part_ctx.taken.to_vec();
    if work.model_path {
        if content {
            others.extend(shapes::held_graphic_names(part_ctx.doc, work)?);
        }
        // The texts of a master page are written in `styles.xml`, under the names they hold.
        others.extend(model::text_model::held_names(part_ctx.doc, work)?);
    }
    let mut common_names: Vec<String> = Vec::new();
    if restyled {
        let (autos, commons) = other_names(source, kind, limits, work)?;
        others.extend(autos);
        common_names = commons;
    }
    let inside: HashSet<(usize, u32)> = pages
        .iter()
        .flat_map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            p.shapes
                .iter()
                .filter(|s| {
                    s.text.is_some() || s.geo.is_some() || s.alt.is_some() || s.glue_rows.is_some() || s.flip.is_some() || s.extrusion.is_some()
                })
                .map(move |s| (at, s.ord))
                .chain(p.survivors.iter().filter(|(id, _)| p.target_flips.contains_key(id)).map(move |(_, ord)| (at, *ord)))
        })
        .collect();
    let looks_for_orphans = !part_ctx.orphans.is_empty();
    let page_layers: HashSet<usize> = pages
        .iter()
        .filter(|p| !p.layer_flags.is_empty())
        .map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            at
        })
        .collect();
    let annotation_pages: HashSet<usize> = if content {
        pages
            .iter()
            .filter(|p| p.held_at.is_some() && p.comments.as_ref().is_some_and(|c| !c.remove.is_empty()))
            .map(|p| {
                let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
                at
            })
            .collect()
    } else {
        HashSet::new()
    };
    let writes_comments = |p: &&PageDiff| p.comments.as_ref().is_some_and(|c| !c.list.is_empty());
    let holder_names = content && (pages.iter().any(writes_comments) || part_ctx.added.iter().any(writes_comments));
    let writes_objects = |p: &&PageDiff| p.new.iter().any(|n| shapes::writes_kept_markup(&n.shape) || shapes::stands_in_link(&n.shape));
    let holder = content && (pages.iter().any(writes_objects) || part_ctx.added.iter().any(writes_objects));
    let ask = Ask {
        styles: wants_book || !part_ctx.plans.plans.is_empty() || part_ctx.plans.back.any() || looks_for_orphans || structural,
        inside,
        page_layers,
        annotation_pages,
        holder_names,
        holder,
    };
    Ok(Plan { ask, content, structural, puts_styles, wants_book, others, common_names })
}

/// The scan's results and the plan's flags as the phase state.
fn part_state<'a, 'p>(args: &PartSplice<'a, '_, '_, 'p>, scan: scan::Scan, plan: Plan) -> PartState<'a, 'p> {
    let flat = args.source.is_flat();
    let scan::Scan {
        pages: scan_pages,
        scopes,
        hrefs,
        defs,
        auto,
        layouts,
        kids,
        max_id,
        body,
        drawing_scope,
        version,
        common,
        markers: held_markers,
        common_styles,
        marker_refs,
        faces,
        fonts,
        children,
        master_styles,
        layer_set,
        doc_layers,
        ..
    } = scan;
    PartState {
        part_ctx: args.part_ctx,
        held: args.held,
        pages: args.pages,
        kind: args.kind,
        content: plan.content,
        structural: plan.structural,
        puts_styles: plan.puts_styles,
        wants_book: plan.wants_book,
        others: plan.others,
        common_names: plan.common_names,
        flat,
        scan_pages,
        scopes,
        hrefs,
        defs,
        layouts,
        kids,
        max_id,
        body,
        drawing_scope,
        version,
        common,
        held_markers,
        common_styles,
        marker_refs,
        faces,
        fonts,
        children,
        master_styles,
        layer_set,
        doc_layers,
        auto,
        office: None,
        fonts_at: None,
        book: None,
        out: PageOutputs::default(),
        ord_map: Vec::new(),
        masters_inserted: Vec::new(),
        masters_removed: Vec::new(),
        wrote_markers: BTreeSet::new(),
        written_markers: BTreeSet::new(),
        removed_markers: BTreeSet::new(),
    }
}

/// Finds the anchors of `office:automatic-styles` and `office:font-face-decls` and builds the style book when the save edits styles.
fn anchors(state: &mut PartState<'_, '_>, bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    // A `content.xml` with no `office:automatic-styles` gets the element, before `office:body` where the schema puts it, when a style is put in it (the scan finds
    // `office:body` in `content.xml` only).
    // A flat drawing puts it at its place in the order: before the first of `office:master-styles` and `office:body`.
    let flat = state.flat;
    let child_at = |which: &[crate::package::flat::Child]| {
        which.iter().filter_map(|c| state.children.get(c.rank()).and_then(Option::as_ref)).min_by_key(|c| c.start).cloned()
    };
    let anchor = if flat {
        child_at(&[crate::package::flat::Child::MasterStyles, crate::package::flat::Child::Body])
    } else {
        state.body.as_ref().map(|b| scan::RootChild { start: b.start, scope: b.scope, qname: b.qname.clone(), declares: b.declares })
    };
    let auto = auto_styles_at(state.auto.take(), anchor, state.puts_styles)?;
    let office = if flat {
        state
            .children
            .get(crate::package::flat::Child::Body.rank())
            .and_then(Option::as_ref)
            .and_then(|c| c.qname.split_once(':'))
            .map(|(p, _)| p.to_owned())
    } else {
        None
    };
    // Where `office:font-face-decls` is made when the document has none (it is asked for then and no other time): a flat drawing's is before the first of its styles
    // children, which R30 puts after it.
    let fonts_at = if flat {
        child_at(&[
            crate::package::flat::Child::Styles,
            crate::package::flat::Child::AutomaticStyles,
            crate::package::flat::Child::MasterStyles,
            crate::package::flat::Child::Body,
        ])
        .map(|c| c.start)
    } else {
        None
    };
    let mut defs = std::mem::take(&mut state.defs);
    let mut auto = auto;
    if work.model_path
        && let Some(auto) = auto.as_mut()
    {
        before_the_repeats(state, &mut defs, auto, work);
    }
    let book = if state.wants_book {
        Some(styling::styles::StyleBook::build(bytes, defs, auto, (&state.others, &state.common_names), limits, work)?)
    } else {
        None
    };
    state.book = book;
    state.office = office;
    state.fonts_at = fonts_at;
    Ok(())
}

/// The styles that repeat a name are the last of the part the model writer made ([`WriteWork::written_styles`]): the styles of the shapes go before the first of them, so that a reference finds the
/// style of the shape, and no name finds a repeat (the names stay taken).
fn before_the_repeats(state: &mut PartState<'_, '_>, defs: &mut Vec<scan::StyleDef>, auto: &mut scan::AutoStyles, work: &WriteWork) {
    let repeats = work.written_styles.repeats.iter().filter(|(part, _, _)| *part == state.kind).count();
    let first = defs.len().saturating_sub(repeats);
    if let Some(at) = defs.get(first).map(|def| def.lead) {
        auto.close_start = at;
        state.others.extend(defs.drain(first..).map(|def| (def.family, def.name)));
    }
}

/// Applies the pages' changes after the save's own places, and rewrites the part's structure when its pages changed.
fn apply_places(state: &mut PartState<'_, '_>, editor: &mut Editor<'_, '_>) -> Result<(), WriteError> {
    // Where each element of the part is after the save: by the place it has in the scan (the pages a save adds have places after those, in the order the diff has them).
    state.ord_map = if state.content { structure::ordinals(state.part_ctx.structure, state.scan_pages.len())? } else { Vec::new() };
    for diff in state.pages {
        let (PageSource::Page(scan_at) | PageSource::MasterPage(scan_at)) = diff.source;
        let page = state.scan_pages.get(scan_at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
        let held_page =
            diff.held_at.and_then(|h| state.held.page(h)).ok_or(WriteError::Mismatch("the index does not hold the pages of the drawing"))?;
        let done = plan::apply_page(editor, page, diff, held_page)?;
        let now_at = if state.kind == PartKind::Content { state.ord_map.get(scan_at).copied().unwrap_or(scan_at) } else { scan_at };
        state.out.record(editor, state.kind, diff, (scan_at, now_at), true, done);
        // The new flags of the layers of the page's own layer set, written on its `draw:layer` elements as the document's set has them.
        editor.reflag_layers(&page.layers, &diff.layer_flags)?;
    }
    if state.structural {
        structure::apply(editor, &mut state.out, &state.scan_pages, state.drawing_scope, state.part_ctx, &state.ord_map)?;
    }
    Ok(())
}

/// Writes the master pages of the background pages and the master page names of the pages whose size or background changed.
fn masters(state: &mut PartState<'_, '_>, editor: &mut Editor<'_, '_>) -> Result<(), WriteError> {
    // The master pages of the background pages, with the shapes each new one holds.
    if state.kind == PartKind::Styles {
        let wrote = editor.write_backgrounds(&state.part_ctx.plans.back, &state.scan_pages, &state.layouts, state.master_styles.as_ref())?;
        for (page_at, done) in wrote.pages {
            for (ordinal, carried) in done.new_tier2 {
                state.out.tier2.push((page_at, ordinal, carried));
            }
            state.out.applied.push((page_at, done.shapes));
        }
        for &at in &state.part_ctx.plans.back.gone {
            let page = state.scan_pages.get(at).ok_or(WriteError::Mismatch("a master page taken out is not in the part"))?;
            let mut all = Vec::new();
            all.try_reserve_exact(page.shapes.len().saturating_add(1))
                .map_err(|_| WriteError::Limit { what: "memory for the pages taken away", max: page.shapes.len() as u64 })?;
            all.resize(page.shapes.len().saturating_add(1), true);
            state.out.gone.insert(u32::try_from(at).unwrap_or(u32::MAX), all);
        }
    }
    match state.kind {
        // The pages of `content.xml` that were resized name their master page.
        PartKind::Content => {
            for (at, name) in &state.part_ctx.plans.back.pages {
                let page = state.scan_pages.get(*at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
                editor.set_master(page, name)?;
            }
            for plan in &state.part_ctx.plans.plans {
                if let (Some(split), Some(at)) = (&plan.split, plan.scan_page) {
                    let page = state.scan_pages.get(at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
                    editor.set_master(page, &split.master)?;
                }
            }
        }
        PartKind::Styles => {
            (state.masters_inserted, state.masters_removed) = editor.write_pages(state.part_ctx.plans, &state.scan_pages, &state.layouts)?
        }
    }
    Ok(())
}

/// Writes the markers into `office:styles` of `styles.xml`, and removes and adds the common styles and layers of the part.
fn markers_and_styles(state: &mut PartState<'_, '_>, editor: &mut Editor<'_, '_>) -> Result<(), WriteError> {
    // The markers the line ends of this save name go into `office:styles` of `styles.xml`: those the styles of `content.xml` name, and those a master page's
    // shape does.
    if state.kind == PartKind::Styles {
        let mut wanted = state.part_ctx.markers.clone();
        wanted.extend(editor.markers.iter().copied());
        // A marker the save took out of the styles of `content.xml` goes when no style of this part names it either, as it stood (the master pages' shapes edited
        // by this save are not looked into: one of them that stopped naming a marker leaves it for a later save).
        let gone: BTreeSet<Def> = state.part_ctx.orphans.iter().filter(|k| !state.marker_refs.contains(k) && !wanted.contains(k)).copied().collect();
        let (written, removed) = editor.put_markers(state.common.as_ref(), &state.held_markers, &wanted, &gone)?;
        state.written_markers = written;
        state.removed_markers = removed;
        state.wrote_markers = wanted;
        editor.remove_common_styles(&state.common_styles, &state.part_ctx.styles.gone)?;
        editor.put_common_styles(state.common.as_ref(), &state.part_ctx.styles.new)?;
        editor.flush_common_styles(state.common.as_ref());
        // The layers the model added, declared where another program reads them, and the new flags of those the set declares.
        editor.reflag_layers(&state.doc_layers, state.part_ctx.layer_flags)?;
        editor.put_layers(state.master_styles.as_ref(), state.layer_set.as_ref(), state.part_ctx.layers)?;
    }
    editor.remove_orphans()?;
    Ok(())
}

/// Writes the held paragraph styles and finishes the styles, faces and editor's note of unattached style attributes.
fn finish_editor(state: &PartState<'_, '_>, editor: &mut Editor<'_, '_>) -> Result<(), WriteError> {
    // The paragraph styles the shapes of the file named for their text that the text writer has not made.
    if editor.work.model_path && (state.content || !state.part_ctx.plans.back.masters.is_empty()) {
        editor.put_held_paragraphs()?;
    }
    editor.finish_styles();
    editor.finish_faces();
    if editor.texts.style_attributes_left > 0 {
        editor.notes.push(SaveNote::StyleAttributesNotWritten { attributes: std::mem::take(&mut editor.texts.style_attributes_left) });
    }
    Ok(())
}

/// Places the written attributes, applies the splicer's edits and makes the part's result record.
fn finish_part(state: &mut PartState<'_, '_>, editor: Editor<'_, '_>) -> Result<(Vec<u8>, PartOut), WriteError> {
    let Editor { mut splicer, book, markers: named, texts: text_styles, work, limits, .. } = editor;
    let (faces_added, restructured) = (text_styles.faces_added, text_styles.restructured);
    let styles = book.map(|b| b.written).unwrap_or_default();
    let written = std::mem::take(&mut splicer.written);
    let PageOutputs { applied, gone, new_ords, texts, inserted, zero: zeros, read_back, kid_edits, tier2, new_tags, glued } =
        std::mem::take(&mut state.out);
    let mut edited = place_written(&written, &state.scan_pages, &new_ords, state.kind)?;
    // The pages of the part made are not in the places the part had them: each attribute is placed on the page it is on now.
    if state.content {
        for tag in edited.iter_mut() {
            tag.page = state.ord_map.get(tag.page).copied().unwrap_or(tag.page);
        }
    }
    edited.extend(new_tags);
    drop(written);
    let part = splicer.apply(work, limits)?;
    let markers = if state.kind == PartKind::Styles { std::mem::take(&mut state.wrote_markers) } else { named };
    Ok((
        part,
        PartOut {
            applied,
            hrefs: std::mem::take(&mut state.hrefs),
            gone,
            edited,
            styles,
            masters_inserted: std::mem::take(&mut state.masters_inserted),
            masters_removed: std::mem::take(&mut state.masters_removed),
            texts,
            inserted,
            zero: zeros,
            kid_edits,
            markers,
            markers_written: std::mem::take(&mut state.written_markers),
            markers_removed: std::mem::take(&mut state.removed_markers),
            marker_refs: if state.kind == PartKind::Content { std::mem::take(&mut state.marker_refs) } else { BTreeSet::new() },
            faces: faces_added,
            restructured,
            tier2,
            read_back,
            glued,
        },
    ))
}
