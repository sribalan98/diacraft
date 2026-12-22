//! The phases of planning a layout: its mirror, phase boxes, lane length and widths, and the writes of the lanes, phases and frame.

use super::super::page::Page;
use super::{
    Anchor, Dir, EPS, MAX_LIST_MEMBERS, MIN_INCHES, Plan, Screen, Structure, Trigger, Write, direction, outline_of, own_role, phase_band,
    right_to_left, screen_of, too_many, turned, with_strip, write_for, write_for_list,
};
use crate::draw::Problem;

/// The layout in progress: its inputs, the boxes read, and what it plans to write.
pub(super) struct PlanLayout<'a, 'b> {
    page: &'a Page<'b>,
    s: &'a Structure,
    trigger: Trigger,
    dir: Dir,
    mirror: bool,
    least: f64,
    l: f64,
    t: f64,
    len: f64,
    old: Vec<(u32, Screen)>,
    list_now: Option<Screen>,
    phases: Vec<(u32, Screen)>,
    widths: Vec<f64>,
    moves: Vec<(u32, (f64, f64))>,
    writes: Vec<Write>,
}

fn seen(mirror: bool, b: Screen) -> Screen {
    if mirror { b.mirrored() } else { b }
}

/// Mirrors the structure when it runs from right to left, and reads its lanes and the box the layout starts from.
pub(super) fn place_mirror<'a, 'b>(
    page: &'a Page<'b>,
    s: &'a Structure,
    trigger: Trigger,
    dir: Dir,
    k: f64,
    anchor: Anchor,
) -> Result<Option<PlanLayout<'a, 'b>>, Problem> {
    // A structure that runs from right to left is laid out in a mirror: every box read is seen through it, the layout runs left to right, and every box written is seen through it again.
    let mirror = right_to_left(page, s, dir)?;
    let ids = page.list_members_of(s.lanes)?;
    if ids.is_empty() {
        return Ok(None);
    }
    if ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.lanes, ids.len()));
    }
    let least = MIN_INCHES * k;
    let mut old: Vec<(u32, Screen)> = Vec::with_capacity(ids.len());
    for id in &ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(None) };
        if turned(page, *id) {
            return Ok(None);
        }
        old.push((*id, seen(mirror, b)));
    }
    let list_now = screen_of(page, s.lanes)?.map(|b| seen(mirror, b));
    let all = old.iter().skip(1).fold(old.first().map_or(Screen { l: 0.0, t: 0.0, r: 0.0, b: 0.0 }, |(_, b)| *b), |a, (_, b)| a.union(*b));
    let (l, t) = match (anchor, list_now) {
        (Anchor::List, Some(b)) => (b.l, b.t),
        (Anchor::Lanes, Some(b)) => (all.l.min(b.l), all.t.min(b.t)),
        (_, None) => (all.l, all.t),
    };
    Ok(Some(PlanLayout {
        page,
        s,
        trigger,
        dir,
        mirror,
        least,
        l,
        t,
        len: 0.0,
        old,
        list_now,
        phases: Vec::new(),
        widths: Vec::new(),
        moves: Vec::new(),
        writes: Vec::new(),
    }))
}

/// Reads the boxes of the phases, when there are any.
pub(super) fn place_phases(layout: &mut PlanLayout<'_, '_>) -> Result<bool, Problem> {
    // The phases, when there are some: their boxes and where the length takes up the difference.
    let (page, s, mirror) = (layout.page, layout.s, layout.mirror);
    let phase_ids = match s.phases {
        Some(list) if direction(page, list)?.is_some() => page.list_members_of(list)?,
        _ => Vec::new(),
    };
    if phase_ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.phases.unwrap_or(0), phase_ids.len()));
    }
    let mut phases: Vec<(u32, Screen)> = Vec::with_capacity(phase_ids.len());
    for id in &phase_ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(false) };
        phases.push((*id, seen(mirror, b)));
    }
    layout.phases = phases;
    Ok(true)
}

/// Works out how long the lanes are.
pub(super) fn lane_length(layout: &mut PlanLayout<'_, '_>) {
    // How long the lanes are.
    let (dir, least, trigger) = (layout.dir, layout.least, layout.trigger);
    let longest = layout.old.iter().map(|(_, b)| b.cross(dir)).fold(0.0_f64, f64::max).max(least);
    layout.len = match trigger {
        Trigger::Length(x) => x.max(least),
        _ => longest,
    };
}

/// Works out each phase's width along the lanes and how long the lanes are left.
pub(super) fn phase_widths(layout: &mut PlanLayout<'_, '_>) -> Result<(), Problem> {
    // A phase's width is along the lanes: the way the phase list runs, which is across the way the lanes lie.
    let (dir, trigger, least, phases) = (layout.dir, layout.trigger, layout.least, &layout.phases);
    let mut len = layout.len;
    let mut widths: Vec<f64> = phases.iter().map(|(_, b)| b.main(dir.turned()).max(0.0)).collect();
    if !phases.is_empty() {
        let n = widths.len();
        let absorber = match trigger {
            Trigger::Phase(id) => phases.iter().position(|(p, _)| *p == id).and_then(|i| if i + 1 < n { Some(i + 1) } else { i.checked_sub(1) }),
            _ => None,
        }
        .unwrap_or(n - 1);
        let others: f64 = widths.iter().enumerate().filter(|(i, _)| *i != absorber).map(|(_, w)| *w).sum();
        let mut want = len - others;
        if want < least {
            if matches!(trigger, Trigger::Phase(_)) {
                return Err(Problem::bad(format!(
                    "the phase after the one that was resized would be thinner than the least, {MIN_INCHES} inch: a phase is at least {MIN_INCHES} inch wide; make the room first"
                )));
            }
            len = others + least;
            want = least;
        }
        if let Some(w) = widths.get_mut(absorber) {
            *w = want;
        }
    }
    layout.len = len;
    layout.widths = widths;
    Ok(())
}

/// Places the lanes one after the other, and writes the list and the lanes.
pub(super) fn place_lanes(layout: &mut PlanLayout<'_, '_>) -> Result<Option<Screen>, Problem> {
    // The lanes, one after the other.
    let (page, s, dir, mirror, least, len, l, t, list_now) =
        (layout.page, layout.s, layout.dir, layout.mirror, layout.least, layout.len, layout.l, layout.t, layout.list_now);
    let mut writes: Vec<Write> = Vec::new();
    let mut moves: Vec<(u32, (f64, f64))> = Vec::new();
    let mut at = 0.0_f64;
    let mut lanes_box: Option<Screen> = None;
    for (id, o) in &layout.old {
        let thick = o.main(dir).max(least);
        let to = match dir {
            Dir::Down => Screen { l, t: t + at, r: l + len, b: t + at + thick },
            Dir::Across => Screen { l: l + at, t, r: l + at + thick, b: t + len },
        };
        at += thick;
        lanes_box = Some(lanes_box.map_or(to, |b| b.union(to)));
        let (dx, dy) = (to.l - o.l, to.t - o.t);
        if dx.abs() > EPS || dy.abs() > EPS {
            moves.push((*id, (if mirror { -dx } else { dx }, -dy)));
        }
        let (still_w, still_h) = ((to.width() - o.width()).abs() <= EPS, (to.height() - o.height()).abs() <= EPS);
        if !(still_w && still_h) {
            writes.push(Write { id: *id, to: seen(mirror, to).rect(), outline: outline_of(page, *id)? });
        }
    }
    let Some(lanes_box) = lanes_box else { return Ok(None) };
    let list_write = match list_now {
        Some(now) => write_for(page, s.lanes, seen(mirror, now), seen(mirror, lanes_box))?,
        None => Some(Write { id: s.lanes, to: seen(mirror, lanes_box).rect(), outline: None }),
    };
    writes.extend(list_write);
    layout.moves = moves;
    layout.writes = writes;
    Ok(Some(lanes_box))
}

/// Places the phases along the lanes, and the frame round them, and gives the plan.
pub(super) fn finish(layout: PlanLayout<'_, '_>, lanes_box: Screen) -> Result<Plan, Problem> {
    let PlanLayout { page, s, dir, mirror, l, t, phases, widths, list_now, moves, mut writes, .. } = layout;
    // The phases: a band along the first side of the lanes, each phase as high (or wide) as the band and the lanes together.
    let mut whole = lanes_box;
    let phase_list_now = match s.phases {
        Some(list) => screen_of(page, list)?.map(|b| seen(mirror, b)),
        None => None,
    };
    if let Some(list) = s.phases.filter(|_| !phases.is_empty()) {
        let band = phase_band(page, list)?;
        let mut at = 0.0_f64;
        let mut band_box: Option<Screen> = None;
        for ((id, o), w) in phases.iter().zip(&widths) {
            let mut to = match dir {
                Dir::Down => Screen { l: l + at, t: t - band, r: l + at + w, b: lanes_box.b },
                Dir::Across => Screen { l: l - band, t: t + at, r: lanes_box.r, b: t + at + w },
            };
            // A phase of a file keeps how far it stands out before the lanes and how far it reaches across them, as it did against the lanes' box.
            if let Some(now) = list_now
                && own_role(page, *id)?.is_none()
            {
                to = match dir {
                    Dir::Down => Screen { t: lanes_box.t - (now.t - o.t), b: lanes_box.b + (o.b - now.b), ..to },
                    Dir::Across => Screen { l: lanes_box.l - (now.l - o.l), r: lanes_box.r + (o.r - now.r), ..to },
                };
            }
            at += w;
            band_box = Some(band_box.map_or(to, |b| b.union(to)));
            if let Some(write) = write_for(page, *id, seen(mirror, *o), seen(mirror, to))? {
                writes.push(write);
            }
        }
        if let Some(band_box) = band_box {
            if let Some(write) = write_for_list(page, list, seen(mirror, band_box))? {
                writes.push(write);
            }
            whole = whole.union(band_box);
        }
    }
    if let Some(frame) = s.frame
        && let Some(real) = screen_of(page, frame)?
    {
        let now = seen(mirror, real);
        // DiaCraft's frame is the box of its lists; a frame of a file keeps the room it had round them (a title, a margin), side by side.
        let of_file = own_role(page, frame)?.is_none();
        let held = list_now.map(|lanes| phase_list_now.map_or(lanes, |p| lanes.union(p))).filter(|_| of_file);
        let to = match held {
            Some(h) => Screen {
                l: whole.l - (h.l - now.l).max(0.0),
                t: whole.t - (h.t - now.t).max(0.0),
                r: whole.r + (now.r - h.r).max(0.0),
                b: whole.b + (now.b - h.b).max(0.0),
            },
            None => whole,
        };
        // The bars are added after the mirror: they stay on the sides they are on.
        let to = with_strip(page, frame, seen(mirror, to))?;
        if let Some(write) = write_for(page, frame, real, to)? {
            writes.push(write);
        }
    }
    Ok(Plan { moves, writes })
}
