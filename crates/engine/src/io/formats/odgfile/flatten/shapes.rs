//! The phases of flattening the pages of a drawing: which shapes are new or changed, the copy made for them, and the words of what is lost.

use super::flattener::Flattener;
use super::group_names;
use super::{
    Basis, Context, Flat, Flattened, Lost, Made, Members, PageBasis, Placed, Swaps, Work, constants, formulas_lost_words, group_figures, held_again,
    lost_notes, note_lost, written_as_new,
};
use crate::draw::{Reader as DrawReader, page_mut, path_style};
use crate::formatting::LookReader;
use diacraft_doc::{CellAddr, Document, Master, Owner, Shape, ShapeRef, SheetRef};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// What the walk over the pages has gathered so far.
pub(super) struct Picked {
    picks: Vec<(usize, Vec<(usize, bool)>)>,
    inside: BTreeMap<(u32, u32), Lost>,
    gives: Vec<Swaps>,
    swaps: Vec<Swaps>,
    sizes: Vec<usize>,
    kept: BTreeMap<(u32, u32), Made>,
    /// The names the groups of each page with none are given, by the page's place and the group's `ID`.
    names: HashMap<usize, HashMap<u32, Arc<str>>>,
}

/// What every phase after the readers reads of the drawing.
pub(super) struct Ctx<'a, 'd, 'c, 'h> {
    pub(super) doc: &'d Document,
    pub(super) held: Basis<'h>,
    pub(super) before: &'a Flattened,
    pub(super) look: &'a LookReader<'d, 'c>,
    pub(super) draw: &'a DrawReader<'d>,
    pub(super) masters: &'a HashMap<u32, &'d Arc<Master>>,
    pub(super) same_context: bool,
    pub(super) theme: Option<u32>,
    pub(super) from_vsdx: bool,
}

/// One page of the walk and the things the shape picks read of it.
struct PagePick<'a, 'h> {
    page: &'a diacraft_doc::Page,
    page_held: PageBasis<'h>,
    glued: &'a HashMap<u32, [Option<diacraft_odg::EndGlue>; 2]>,
    selection: [u32; 7],
    themed_page: bool,
}

/// What the page walk does with one top-level shape.
enum Choice {
    /// The copy writes a new shape at the place, or walks the group for the members the save flattens.
    New(bool),
    /// The copy gives the shape an earlier save's copy, with what it lost.
    Given(Arc<Shape>, Made),
    /// The shape's own constants or restated look, when they changed.
    Swapped(Option<Arc<Shape>>),
}

/// The empty lists the page walk fills ([`super::flatten_shapes`]).
pub(super) fn new_picked(before: &Flattened) -> Picked {
    Picked {
        picks: Vec::new(),
        inside: before.inside.clone(),
        gives: Vec::new(),
        swaps: Vec::new(),
        sizes: Vec::new(),
        kept: BTreeMap::new(),
        names: HashMap::new(),
    }
}

/// The figure each group of the drawing draws itself ([`super::flatten_shapes`]).
pub(super) fn figures<'d, 'c>(
    doc: &'d Document,
    (look, draw, masters): (&LookReader<'d, 'c>, &DrawReader<'d>, &HashMap<u32, &'d Arc<Master>>),
    work: &mut Work,
) -> Result<diacraft_odg::GroupFigures, String> {
    // A deleted-member marker is no shape of the drawing and is copied as it is: the writer gives it no element and keeps it in DiaCraft's data.
    Ok(Arc::new(group_figures(doc, (look, draw, masters), work)?))
}

/// The hidden texts and the groups' side ids of the drawing ([`super::flatten_shapes`]).
pub(super) fn hidden_walk<'d, 'c>(
    doc: &'d Document,
    (look, draw, masters): (&LookReader<'d, 'c>, &DrawReader<'d>, &HashMap<u32, &'d Arc<Master>>),
    flat: &mut Flat,
    work: &Work,
) -> Result<(), String> {
    // The walk for the hidden texts and the groups' side ids has an allowance of its own (the flattening's cap, from none): its steps are no part of the flattening's count, which a drawing with nothing
    // new is held to (two steps for each shape).
    let walked = super::walk::walk(doc, (look, draw, masters), &mut Work::new(work.cap, work.room))?;
    flat.hidden_text = Arc::new(walked.hidden);
    flat.group_sides = Arc::new(walked.sides);
    Ok(())
}

/// The bevel sheets the shapes of the drawing show, charged to the save ([`super::flatten_shapes`]).
pub(super) fn shown_bevels(doc: &Document, flat: &mut Flat, work: &mut Work) -> Result<(), String> {
    // The sheets of the bevels are copies the save holds, so they are charged with the others, and they may take what is left of the room.
    (flat.shown_effects, flat.shown_effects_held) = super::effects::shown_effects(doc, work.room.saturating_sub(work.charged))?;
    work.charge(0, flat.shown_effects_held)?;
    Ok(())
}

/// The `Theme` style and whether the drawing came from a VSDX file ([`super::flatten_shapes`]).
pub(super) fn theme_and_vsdx(doc: &Document) -> (Option<u32>, bool) {
    // The `Theme` style, which a shape that follows it keeps the links to: the root is no style a shape follows.
    let theme = crate::theme::theme_style_id(doc).filter(|id| *id != 0);
    let from_vsdx = doc.vsdx.as_ref().is_some_and(|held| !held.rels.is_empty());
    (theme, from_vsdx)
}

/// The shapes of each page the copy makes or swaps, and the copies an earlier save made ([`super::flatten_shapes`]).
pub(super) fn pick_pages(ctx: &Ctx<'_, '_, '_, '_>, picked: &mut Picked, flat: &mut Flat, work: &mut Work) -> Result<(), String> {
    // Which shapes: by place on the page, one walk of each page's top level, a look in two maps for each. A shape that is not flattened is looked at for
    // the colours a person chose, which are `RGB(r,g,b)` in the model and constants in a file (`constants`).
    // By page: the places of the top-level shapes the copy makes, each with whether it is a group of the file walked for the members the save flattens.
    for (at, page) in ctx.doc.pages.iter().enumerate() {
        // `DrawingSizeType` (1 for a preset size, 3 for a custom one) is the engine's own mark of how a page was sized: no attribute of an `.odg` holds it, the reader makes
        // none, and the size it classifies is written as the page's size. **The model writer carries it, and so does a save into a package** (a page cell with no attribute goes
        // into DiaCraft's own document file, `model_kinds::a_page_cell_no_attribute_of_the_file_holds_survives_a_model_save`); a **flat** drawing has no document file, and its writer
        // refuses a page cell it has no attribute for (`odg_flat`), so the copy a save into a flat file is given has none. (A save into a package
        // keeps it: without it, a drawing the model writer had saved with the cell, saved again with no edit, would have its document file written
        // again, an edit and a loss.)
        if matches!(ctx.held, Basis::File(_, true)) && page.sheet.cell("DrawingSizeType").is_some() {
            picked.sizes.try_reserve(1).map_err(|_| starved())?;
            picked.sizes.push(at);
        }
        let Some(page_held) = ctx.held.of_page(at) else { continue };
        let (glued, looked) = diacraft_odg::glued_ends(page);
        work.tick(looked)?;
        let selected = crate::theme::selection_of(ctx.doc, page.id).unwrap_or_default();
        let (selection, themed_page) = (selected.numbers(), selected.is_themed());
        let (mut here, mut given, mut swapped): (Vec<(usize, bool)>, Placed, Placed) = (Vec::new(), Vec::new(), Vec::new());
        let page_pick = PagePick { page, page_held, glued: &glued, selection, themed_page };
        for (pos, shape) in page.shapes.iter().enumerate() {
            flat.visited = flat.visited.saturating_add(1);
            work.tick(1)?;
            match pick_shape(ctx, &page_pick, pos, shape, work)? {
                Choice::New(mixed) => {
                    here.try_reserve(1).map_err(|_| starved())?;
                    here.push((pos, mixed));
                }
                Choice::Given(copy, made) => {
                    given.try_reserve(1).map_err(|_| starved())?;
                    given.push((pos, copy));
                    picked.kept.insert((page.id, shape.id), made);
                    flat.reused = flat.reused.saturating_add(1);
                }
                Choice::Swapped(Some(copy)) => {
                    swapped.try_reserve(1).map_err(|_| starved())?;
                    swapped.push((pos, copy));
                }
                Choice::Swapped(None) => {}
            }
        }
        if !here.is_empty() {
            picked.picks.push((at, here));
        }
        if !given.is_empty() {
            picked.gives.push((at, given));
        }
        if !swapped.is_empty() {
            picked.swaps.push((at, swapped));
        }
    }
    Ok(())
}

/// The names the groups of each page are written with, where theirs is none or another group's ([`group_names::of_page`]).
pub(super) fn name_groups(ctx: &Ctx<'_, '_, '_, '_>, picked: &mut Picked, flat: &mut Flat, work: &mut Work) -> Result<(), String> {
    let flat_file = matches!(ctx.held, Basis::File(_, true));
    let places: HashMap<usize, &[(usize, bool)]> = picked.picks.iter().map(|(at, positions)| (*at, positions.as_slice())).collect();
    let mut drawn: HashMap<(u32, u32), Arc<str>> = HashMap::new();
    let mut names: HashMap<usize, HashMap<u32, Arc<str>>> = HashMap::new();
    for (at, page) in ctx.doc.pages.iter().enumerate() {
        let Some(page_held) = ctx.held.of_page(at) else { continue };
        let positions = places.get(&at).copied().unwrap_or_default();
        let found = group_names::of_page(page, positions, (page_held, flat_file), ctx.before, work)?;
        drawn.try_reserve(found.drawn.len()).map_err(|_| starved())?;
        drawn.extend(found.drawn.into_iter().map(|(id, name)| ((page.id, id), name)));
        if !found.unnamed.is_empty() {
            names.insert(at, found.unnamed);
        }
    }
    picked.names = names;
    flat.group_drawn = Arc::new(drawn);
    Ok(())
}

/// What the page walk does with one top-level shape of the page ([`pick_pages`]).
fn pick_shape(ctx: &Ctx<'_, '_, '_, '_>, page_pick: &PagePick<'_, '_>, pos: usize, shape: &Arc<Shape>, work: &mut Work) -> Result<Choice, String> {
    let flattened_before = ctx.before.entries.get(&(page_pick.page.id, shape.id));
    if written_as_new(shape, page_pick.page_held, flattened_before.is_some(), work)? {
        return Ok(Choice::New(false));
    }
    if let Some(made) = flattened_before {
        // Flattened by an earlier save: the same copy again if nothing it was made from has changed, else flattened anew.
        let current_master = shape.master.and_then(|id| ctx.masters.get(&id).copied());
        let master_same = match (&made.master, current_master) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        let mut same = ctx.same_context
            && Arc::ptr_eq(&made.source, shape)
            && master_same
            && made.glued == page_pick.glued.get(&shape.id).copied()
            && made.selection == page_pick.selection;
        if same && let Some(style) = made.style {
            work.tick(1)?;
            let at = SheetRef::Shape(ShapeRef::top(
                Owner::Page(page_pick.page.id),
                u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?,
            ));
            same = path_style(ctx.draw, page_pick.page.id, &at) == style;
        }
        return Ok(if same { Choice::Given(Arc::clone(&made.flat), made.clone()) } else { Choice::New(false) });
    }
    if let Some(walked) = held_again(shape, page_pick.page_held, ctx.before, page_pick.page.id) {
        return Ok(Choice::New(walked));
    }
    let mut new = constants(shape, page_pick.page_held, 1, work)?;
    // A save from the model alone states again what a connector of an `.odg` takes from its master.
    if matches!(page_pick.page_held, PageBasis::Model) {
        let no_names = HashMap::new();
        let one = Flattener {
            look: ctx.look,
            draw: ctx.draw,
            page: page_pick.page.id,
            pos,
            glued: page_pick.glued,
            masters: ctx.masters,
            theme: ctx.theme,
            themed_page: page_pick.themed_page,
            group_names: &no_names,
            page_held: page_pick.page_held,
            from_vsdx: ctx.from_vsdx,
            members: None,
        };
        let at = ShapeRef::top(Owner::Page(page_pick.page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?);
        new = one.restated(new.as_ref().unwrap_or(shape), &at, work)?.or(new);
    }
    Ok(Choice::Swapped(new))
}

/// The drawing's copy with the page cells, swaps and given copies applied, or none when nothing changed ([`super::flatten_shapes`]).
pub(super) fn apply_page_cells(ctx: &Ctx<'_, '_, '_, '_>, picked: &mut Picked, flat: &mut Flat, work: &Work) -> Option<Document> {
    // Every master the model holds is the copy's too, the file's own and the ones a drop brought: the writer writes them into DiaCraft's
    // document file, and the copies of the shapes made from them keep their links, so that a file read again has the shape linked to its master.
    if picked.picks.is_empty() && picked.gives.is_empty() && picked.swaps.is_empty() && picked.sizes.is_empty() {
        flat.steps = work.steps;
        flat.replaced = work.replaced;
        return None;
    }
    let mut out = ctx.doc.clone();
    for at in std::mem::take(&mut picked.sizes) {
        let Some(page) = ctx.doc.pages.get(at) else { continue };
        if let Some(mut counted) = out.counted_mut(&SheetRef::Page(page.id)) {
            counted.remove_cell(&CellAddr::direct("DrawingSizeType"));
        }
    }
    for (at, swapped) in std::mem::take(&mut picked.swaps).into_iter().chain(std::mem::take(&mut picked.gives)) {
        let Some(page) = ctx.doc.pages.get(at) else { continue };
        if let Some(target) = page_mut(&mut out, page.id) {
            for (pos, shape) in swapped {
                if let Some(slot) = target.shapes.get_mut(pos) {
                    *slot = shape;
                }
            }
        }
    }
    Some(out)
}

/// The shapes the copy makes, flattened, with the pages and the words of what is lost ([`super::flatten_shapes`]).
pub(super) fn flatten_picked<'a, 'd, 'c, 'h>(
    ctx: &Ctx<'a, 'd, 'c, 'h>,
    picked: Picked,
    context: Context,
    flat: &mut Flat,
    mut out: Document,
    work: &mut Work,
) -> Result<(), String> {
    let Picked { picks, mut inside, mut kept, mut names, .. } = picked;
    // What is newly not carried, by kind: how many shapes, and the first.
    let mut dropped: HashMap<Lost, (u64, (u32, u32))> = HashMap::new();
    for (at, positions) in picks {
        let Some(page) = ctx.doc.pages.get(at) else { continue };
        let Some(page_held) = ctx.held.of_page(at) else { continue };
        let selected = crate::theme::selection_of(ctx.doc, page.id).unwrap_or_default();
        let (selection, themed_page) = (selected.numbers(), selected.is_themed());
        let (glued, looked) = diacraft_odg::glued_ends(page);
        work.tick(looked)?;
        let mut made: Vec<(usize, Arc<Shape>)> = Vec::new();
        made.try_reserve_exact(positions.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        let group_names = names.remove(&at).unwrap_or_default();
        let members = Members { before: ctx.before, noted: RefCell::new(Vec::new()) };
        for (pos, mixed) in positions {
            let Some(shape) = page.shapes.get(pos) else { continue };
            let one = Flattener {
                look: ctx.look,
                draw: ctx.draw,
                page: page.id,
                pos,
                glued: &glued,
                masters: ctx.masters,
                theme: ctx.theme,
                themed_page,
                group_names: &group_names,
                page_held,
                from_vsdx: ctx.from_vsdx,
                members: Some(&members),
            };
            if mixed {
                let copy = one.walked_group(shape, ctx.before, &mut dropped, work)?;
                flat.flattened = flat.flattened.saturating_add(u64::from(copy.is_some()));
                made.extend(copy.map(|copy| (pos, copy)));
                continue;
            }
            let before_shape = work.price(shape);
            // The shape of the model stays beside its copy: charged before the copy is made, the copy at what the original holds as an upper bound of a
            // shape that is flattened and is then charged again at what it came to.
            work.charge(before_shape, before_shape)?;
            let entry = one.shape(shape, work)?;
            let made_bytes = work.price(&entry.flat);
            work.charge(0, made_bytes.saturating_sub(before_shape))?;
            note_lost(&mut dropped, ctx.before.said(page.id, shape.id), entry.lost, (page.id, shape.id));
            flat.flattened = flat.flattened.saturating_add(1);
            made.push((pos, Arc::clone(&entry.flat)));
            kept.insert((page.id, shape.id), entry.made(shape, one.master_of(shape), glued.get(&shape.id).copied(), selection));
        }
        if let Some(target) = page_mut(&mut out, page.id) {
            for (pos, shape) in made {
                if let Some(slot) = target.shapes.get_mut(pos) {
                    *slot = shape;
                }
            }
        }
        inside.extend(members.noted.into_inner().into_iter().map(|(id, lost)| ((page.id, id), lost)));
    }
    flat.notes = lost_notes(&dropped);
    flat.notes.extend(formulas_lost_words(work.formulas_lost));
    flat.made.entries = kept;
    flat.made.inside = inside;
    flat.made.context = Some(context);
    flat.steps = work.steps;
    flat.replaced = work.replaced;
    flat.doc = Some(out);
    Ok(())
}

/// The message of a copy the memory cannot hold.
fn starved() -> String {
    "there is not enough memory to save the new shapes".to_owned()
}
