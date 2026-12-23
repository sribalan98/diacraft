//! The phases of splitting a phase: its box and side, the new phase's shape and id, and the write of the box and the list.

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape};

use super::super::lists::{Dir, MIN_INCHES, Screen, Structure, direction, mirrored_side, outline_of, right_to_left};
use super::super::membership::Graph;
use super::super::page::{Page, Rect};
use super::{BAND_INCHES, MAX_NEW, Place, after_all, checked, insert_at, not_part, page_stats, part, phase_side, side_beside, write_box};
use crate::draw::{Problem, layers};
use crate::stencil::swimlane::{keep_strip, phase_shape};

/// What a split is asked for.
pub(super) struct SplitRequest<'a> {
    pub(super) target: Option<u32>,
    pub(super) place: Place,
    pub(super) at: Option<f64>,
    pub(super) label: &'a str,
    pub(super) above: u32,
}

/// The new phase, its place in the list, the box of the one it split, and the shape to put on the page.
pub(super) struct PhaseSplit {
    new: u32,
    index: usize,
    to_write: (u32, Rect),
    list_id: u32,
    put_at: usize,
    shape: Shape,
}

/// The frame of the structure `s`, which is to hold a list of phases: the tie to the list is a cell of the frame's own, so a frame on a locked layer is refused.
pub(super) fn unlocked_frame(doc: &Document, page: u32, s: &Structure) -> Result<u32, Problem> {
    let frame = s.frame.ok_or_else(|| Problem::bad("the lanes have no frame to hold a list of phases"))?;
    layers::refuse_locked(doc, page, &[frame])?;
    Ok(frame)
}

/// Reads the phase that is split and the new phase's box, side, id and shape.
pub(super) fn plan_split(doc: &Document, page: u32, s: &Structure, req: &SplitRequest<'_>) -> Result<PhaseSplit, Problem> {
    let p = Page::read(doc, page)?;
    let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
    let backwards = right_to_left(&p, s, dir)?;
    // Phases that run across a flowchart from right to left are split as they are seen in a mirror.
    let mirrored = backwards && dir == Dir::Down;
    let seen = |b: Screen| if mirrored { b.mirrored() } else { b };
    let list_id = s.phases.ok_or_else(|| Problem::failed("the structure lost its phases"))?;
    let order = p.list_members_of(list_id)?;
    if order.len() >= MAX_NEW {
        return Err(Problem::failed(format!("a phase list holds at most {MAX_NEW} phases")));
    }
    let reference = match req.target.filter(|t| order.contains(t)) {
        Some(t) => t,
        None => *order.last().ok_or_else(|| Problem::bad("the list of phases has no phase to split"))?,
    };
    let index_of = order.iter().position(|m| *m == reference).unwrap_or(0);
    let now = seen(p.bounds(reference)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("phase {reference} has no box")))?);
    let least = MIN_INCHES * p.k;
    // The phase is `width` wide along the lanes, beginning at `start`.
    let (start, width) = match dir {
        Dir::Down => (now.l, now.width()),
        Dir::Across => (now.t, now.height()),
    };
    let first = match req.at {
        Some(a) => {
            let a = checked("at", a)?;
            let along = match dir {
                Dir::Down if mirrored => -a,
                Dir::Down => a,
                Dir::Across => -a,
            };
            along - start
        }
        None => width / 2.0,
    };
    if first < least || width - first < least {
        return Err(Problem::bad(format!("a phase is at least {MIN_INCHES} inch wide, and splitting it there leaves a part thinner than that")));
    }
    // `Before` gives the first part to the new phase and the second to the one split; `After` the other way round.
    let (reference_part, new_part) = match req.place {
        Place::After => ((start, start + first), (start + first, start + width)),
        Place::Before => ((start + first, start + width), (start, start + first)),
    };
    let boxed = |(a, b): (f64, f64)| {
        seen(match dir {
            Dir::Down => Screen { l: a, r: b, ..now },
            Dir::Across => Screen { t: a, b, ..now },
        })
    };
    let usual = if backwards { mirrored_side(phase_side(dir)) } else { phase_side(dir) };
    let side = side_beside(&p, reference, usual)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let new = highest.max(req.above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // Its title strip is as deep as the one beside it, which a structure with a band of its own keeps on its phases.
    let usual = BAND_INCHES * p.k;
    let strip = outline_of(&p, reference)?.map_or(usual, |(_, _, _, deep)| deep);
    let mut shape = phase_shape(&part(new, boxed(new_part), side, (strip, 0.0, p.k), req.label));
    if (strip - usual).abs() > 1.0e-9 {
        keep_strip(&mut shape, strip);
    }
    let index = match req.place {
        Place::After => index_of + 1,
        Place::Before => index_of,
    };
    Ok(PhaseSplit { new, index, to_write: (reference, boxed(reference_part).rect()), list_id, put_at: after_all(&p, &order, list_id), shape })
}

/// Puts the new phase's shape in the page, writes the split phase's box and joins the new phase to its list.
pub(super) fn write_split(doc: &mut Document, page: u32, split: PhaseSplit) -> Result<(u32, u32, usize), Problem> {
    let PhaseSplit { new, index, to_write, list_id, put_at, shape } = split;
    // The phase that is split and the list of phases are written: neither may be on a locked layer.
    layers::refuse_locked(doc, page, &[to_write.0, list_id])?;
    insert_at(doc, page, put_at, shape)?;
    let (reference, rect) = to_write;
    write_box(doc, page, reference, rect)?;
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.list_put(&p, list_id, new, Some(index))?;
        graph
    };
    graph.write(doc, page)?;
    Ok((new, list_id, index))
}
