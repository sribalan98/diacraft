//! The phases of making a structure: its measures, the lanes' starts and ids, the frame, the lists and lanes, and the style.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape};

use super::super::lists::{Dir, MIN_INCHES, PHASE_BAND_INCHES, PHASE_BAND_LIMITS, Screen};
use super::super::settings::BAND_INCHES;
use super::Create;
use super::{band_boxes, frame_heading, frame_margin, lane_measures, lane_side, least_words, part, phase_side, set_ties};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MEMBERS, Ties};
use crate::draw::{Problem, checked, page_mut, page_stats, units_per_inch};
use crate::stencil::Units;
use crate::stencil::container::Side;
use crate::stencil::swimlane::{frame_shape, keep_phase_band, keep_strip, lane_shape, list_shape, phase_shape};

/// The margin, phase band and least measure of a new structure.
pub(super) struct Measures {
    margin: Option<f64>,
    own_band: Option<f64>,
    least: f64,
}

/// The layout of a new structure and its shapes, waiting to be put on the page.
pub(super) struct Layout {
    pub(super) frame_id: u32,
    pub(super) lane_list_id: u32,
    pub(super) lane_ids: Vec<u32>,
    pub(super) phase_list_id: Option<u32>,
    pub(super) phase_ids: Vec<u32>,
    dir: Dir,
    l: f64,
    t: f64,
    length: f64,
    thickness: f64,
    band: f64,
    phase_band: f64,
    units: Units,
    outer_margin: f64,
    margin: Option<f64>,
    own_band: Option<f64>,
    starts: Vec<f64>,
    lanes_box: Screen,
    phase_boxes: Vec<Screen>,
    band_box: Option<Screen>,
    whole: Screen,
    pieces: Vec<Shape>,
}

/// Checks the margin, the phases' band and the least measure of a structure and its lanes.
pub(super) fn measure(req: &Create<'_>, k: f64) -> Result<Measures, Problem> {
    // A margin the caller gives, in paper inches, goes to the frame and to every lane; without one they take a new structure's.
    let margin = match req.margin {
        Some(m) => {
            let m = checked("margin", m)?;
            if m < 0.0 {
                return Err(Problem::bad("`margin` must not be negative"));
            }
            Some(m * k)
        }
        None => None,
    };
    let own_band = match req.phase_band {
        Some(b) => {
            let b = checked("phase_band", b)?;
            let (from, to) = PHASE_BAND_LIMITS;
            if !(from..=to).contains(&b) {
                return Err(Problem::bad(format!("`phase_band` must be from {from} to {to} inches")));
            }
            Some(b * k)
        }
        None => None,
    };
    let least = MIN_INCHES * k;
    if req.length < least {
        return Err(least_words("`length`"));
    }
    if req.thickness < least {
        return Err(least_words("`thickness`"));
    }
    Ok(Measures { margin, own_band, least })
}

/// Works out where each lane begins, the ids of the frame, lists, lanes and phases, and their boxes.
#[expect(clippy::cast_precision_loss, reason = "lanes and phases are held to MAX_NEW (256), exact in f64")]
pub(super) fn lay_out(
    doc: &Document,
    page: u32,
    req: &Create<'_>,
    k: f64,
    measures: &Measures,
    corner: (f64, f64),
    size: (f64, f64),
) -> Result<Layout, Problem> {
    let (left, top) = corner;
    let (length, thickness) = size;
    // Where each lane begins across the lanes, from the first: each lane as thick as its own thickness says, else `thickness`.
    let least = measures.least;
    let mut starts: Vec<f64> = Vec::with_capacity(req.lanes.saturating_add(1));
    starts.push(0.0);
    for i in 0..req.lanes {
        let own = match req.thicknesses.get(i) {
            Some(t) => checked("thicknesses", *t)?,
            None => thickness,
        };
        if own < least {
            return Err(least_words("each of `thicknesses`"));
        }
        let at = starts.last().copied().unwrap_or(0.0) + own;
        if !at.is_finite() {
            return Err(Problem::bad("the lanes are too thick together"));
        }
        starts.push(at);
    }
    let n_shapes = 2 + req.lanes + if req.phases > 0 { 1 + req.phases } else { 0 };
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count.saturating_add(n_shapes) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let mut next = highest.max(req.above);
    let mut fresh = |what: &str| -> Result<u32, Problem> {
        next = next.checked_add(1).ok_or_else(|| Problem::failed(format!("no shape ids are left on the page for the {what}")))?;
        Ok(next)
    };
    let (frame_id, lane_list_id) = (fresh("frame")?, fresh("lane list")?);
    let lane_ids: Vec<u32> = (0..req.lanes).map(|_| fresh("lane")).collect::<Result<_, _>>()?;
    let (phase_list_id, phase_ids) = if req.phases > 0 {
        let list = fresh("phase list")?;
        (Some(list), (0..req.phases).map(|_| fresh("phase")).collect::<Result<Vec<u32>, _>>()?)
    } else {
        (None, Vec::new())
    };
    let (l, t) = (left, -top);
    let band = BAND_INCHES * k;
    let phase_band = measures.own_band.unwrap_or(PHASE_BAND_INCHES * k);
    let units = Units::of_page(doc, page);
    let outer_margin = measures.margin.unwrap_or_else(|| frame_margin(units_per_inch(doc, page), units));
    let lane_box = |i: usize| {
        let a = starts.get(i).copied().unwrap_or(thickness * i as f64);
        let b = starts.get(i + 1).copied().unwrap_or(a + thickness);
        match req.dir {
            Dir::Down => Screen { l, t: t + a, r: l + length, b: t + b },
            Dir::Across => Screen { l: l + a, t, r: l + b, b: t + length },
        }
    };
    let lanes_box = (0..req.lanes).map(lane_box).reduce(Screen::union).ok_or_else(|| Problem::failed("a structure with no lanes"))?;
    let phase_widths = vec![length / req.phases.max(1) as f64; req.phases];
    let (phase_boxes, band_box) = band_boxes(req.dir, lanes_box, phase_band, &phase_widths);
    let whole = band_box.map_or(lanes_box, |b| lanes_box.union(b));
    let shapes: Vec<Shape> = Vec::with_capacity(n_shapes);
    Ok(Layout {
        frame_id,
        lane_list_id,
        lane_ids,
        phase_list_id,
        phase_ids,
        dir: req.dir,
        l,
        t,
        length,
        thickness,
        band,
        phase_band,
        units,
        outer_margin,
        margin: measures.margin,
        own_band: measures.own_band,
        starts,
        lanes_box,
        phase_boxes,
        band_box,
        whole,
        pieces: shapes,
    })
}

/// Ties the frame to the list of lanes.
pub(super) fn frame_list_ties(layout: &Layout) -> Ties {
    // The frame holds the lists, and each list names it back.
    let mut frame_ties = Ties::default();
    frame_ties.add(MEMBERS, layout.lane_list_id);
    frame_ties
}

/// Makes the frame with its heading and ties it to its lists.
pub(super) fn build_frame(doc: &Document, page: u32, k: f64, layout: &mut Layout, mut frame_ties: Ties) {
    // The frame's heading is its `User.visHeadingHeight`, by the drawing's units.
    let heading = frame_heading(units_per_inch(doc, page), layout.units);
    let mut frame = frame_shape(&part(layout.frame_id, layout.whole, Side::Top, (heading, layout.outer_margin, k), ""));
    if let Some(list) = layout.phase_list_id {
        frame_ties.add(MEMBERS, list);
    }
    set_ties(&mut frame, &frame_ties);
    layout.pieces.push(frame);
}

/// Makes the lists of lanes and phases and the lanes and phases, and puts them on the page.
#[expect(clippy::cast_precision_loss, reason = "a lane's place is below MAX_NEW (256), exact in f64")]
pub(super) fn add_lists(doc: &mut Document, page: u32, req: &Create<'_>, k: f64, layout: &mut Layout) -> Result<(), Problem> {
    // The list of lanes lies behind the phases, whose separators run across the lanes, so that its fill, the inside of a styled structure, leaves them seen.
    let mut shapes = std::mem::take(&mut layout.pieces);
    let mut ties = Ties::default();
    ties.add(IN_CONTAINER, layout.frame_id);
    for id in &layout.lane_ids {
        ties.add(LIST_MEMBERS, *id);
    }
    let mut lane_list = list_shape(
        &part(layout.lane_list_id, layout.lanes_box, Side::Top, (layout.band, 0.0, k), ""),
        crate::stencil::swimlane::LANES,
        layout.dir.number(),
    );
    set_ties(&mut lane_list, &ties);
    shapes.push(lane_list);
    if let Some(list_id) = layout.phase_list_id {
        let mut ties = Ties::default();
        ties.add(IN_CONTAINER, layout.frame_id);
        for id in &layout.phase_ids {
            ties.add(LIST_MEMBERS, *id);
        }
        let mut list = list_shape(
            &part(list_id, layout.band_box.unwrap_or(layout.lanes_box), Side::Top, (layout.band, 0.0, k), ""),
            crate::stencil::swimlane::PHASES,
            layout.dir.turned().number(),
        );
        set_ties(&mut list, &ties);
        if let Some(own) = layout.own_band {
            keep_phase_band(&mut list, own);
        }
        shapes.push(list);
        for (id, b) in layout.phase_ids.iter().zip(&layout.phase_boxes) {
            let mut ties = Ties::default();
            ties.add(IN_LIST, list_id);
            // A title strip is no thicker than the band it lies in.
            let strip = layout.band.min(layout.phase_band);
            let mut phase = phase_shape(&part(*id, *b, phase_side(layout.dir), (strip, 0.0, k), req.phase_label));
            if layout.own_band.is_some() {
                keep_strip(&mut phase, strip);
            }
            set_ties(&mut phase, &ties);
            shapes.push(phase);
        }
    }
    let lane_box = |i: usize| {
        let a = layout.starts.get(i).copied().unwrap_or(layout.thickness * i as f64);
        let b = layout.starts.get(i + 1).copied().unwrap_or(a + layout.thickness);
        match layout.dir {
            Dir::Down => Screen { l: layout.l, t: layout.t + a, r: layout.l + layout.length, b: layout.t + b },
            Dir::Across => Screen { l: layout.l + a, t: layout.t, r: layout.l + b, b: layout.t + layout.length },
        }
    };
    for (i, id) in layout.lane_ids.iter().enumerate() {
        let mut ties = Ties::default();
        ties.add(IN_LIST, layout.lane_list_id);
        let (strip, round) = lane_measures(k, layout.units);
        let round = layout.margin.unwrap_or(round);
        let label = req.lane_labels.get(i).copied().unwrap_or(req.lane_label);
        let mut lane = lane_shape(&part(*id, lane_box(i), lane_side(layout.dir), (strip, round, k), label), layout.lane_list_id);
        set_ties(&mut lane, &ties);
        shapes.push(lane);
    }
    let list = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    for (at, shape) in shapes.into_iter().enumerate() {
        list.insert_shape(at, Arc::new(shape)).map_err(|_| Problem::failed("the page's list of shapes is too long"))?;
    }
    Ok(())
}

/// Gives a new structure the start style.
pub(super) fn apply_style(doc: &mut Document, page: u32, layout: &Layout, k: f64) -> Result<(), Problem> {
    // A new structure is Style No Fill 1.
    let start = crate::draw::container::swimlane_style::find_flowchart_style(crate::draw::container::swimlane_style::DEFAULT_FLOWCHART_STYLE)
        .ok_or_else(|| Problem::failed("the start style is missing from the table"))?;
    crate::draw::container::swimlane_style::apply_in_unit(doc, page, Some(layout.frame_id), start, k)?;
    Ok(())
}
