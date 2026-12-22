//! Doubling and halving connection points in the window (a DiaCraft extra beyond the reference app): **Ctrl+Alt+K doubles** the connection
//! points of the edge under the pointer, or of every edge of the shapes selected, and **Ctrl+Alt+Shift+K halves** them.
//!
//! The rules are `docs/commands/draw.md`, "Connection points: double and halve",
//! **The window decides nothing from geometry of its
//! own**: it reads `shape.connection_edges` (`draw::conn_points::query_edges`, from the `&Session`, since the rows are drawn from a `&self`),
//! keeps the answer (`PointsView`) and asks again only when the drawing, the page, the selection or the minimum distance changes, never for
//! a frame; it acts through `shape.connection_points`. Its own part is the pick of the edge nearest the pointer within `HIT_REACH`, the pick
//! the engine makes for a program's `at` and `reach`. The minimum distance is the person's setting ([`DiacraftApp::connection_min_gap`] and
//! `set_connection_min_gap`, the two places that read and write it), saved for the next window.

mod act;
mod aim;
mod points_view;

pub(crate) use points_view::PointsView;

pub(crate) use act::Act;
pub(crate) use aim::Aim;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::conn_points::{
    EdgeInfo, EdgeKind, MAX_MIN_GAP, MAX_POINTS_PER_SHAPE, MAX_SHAPES_PER_CALL, MIN_MIN_GAP, ShapeEdges, fits, query_edges,
};
use diacraft_engine::{EngineError, Result, shown};
use diacraft_units::Unit;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::{bad, number};
use crate::edit::HIT_REACH;
use crate::edit::geom::{P, distance_to_segment};
use crate::features::format::SELECTION_ELSEWHERE;
use crate::panes::measure::length_text;

/// The window command the keys, the right-click rows and the ribbon's rows run.
pub(crate) const COMMAND: &str = "window.connectionPointsDo";

/// The most shapes the window reads edges of, and the most edges in one answer it keeps: past either the rows stay on and the engine's words say what happened.
pub const MAX_WINDOW_SHAPES: usize = 256;
pub(crate) const MAX_WINDOW_EDGES: usize = 16_384;

/// Two edges as near as this are as near as each other: the earlier wins, as the engine's pick has it.
const TIE: f64 = 1.0e-12;

/// The words of a halving of an edge that has no point a doubling made (the engine's own).
const NOTHING_TO_HALVE: &str = "nothing to halve: the edge has no points a doubling made";

/// The edges a call changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    /// Every edge of the shapes selected.
    Every,
    /// One edge of one shape.
    Edge { shape: u32, edge: u32 },
    /// The edge the engine finds nearest this place of the page within this reach, else every edge: for shapes the window did not read.
    Near { at: P, reach: f64 },
}

/// What the engine said of the shapes selected, as the window keeps it.
#[derive(Debug)]
pub(crate) enum Facts {
    /// Not read: past the window's caps (more shapes or edges than it keeps), or the engine refused the question. The rows stay on, and the engine's words say what happened.
    Unread,
    /// The shapes, as `shape.connection_edges` tells them.
    Read(Vec<ShapeEdges>),
}

impl DiacraftApp {
    /// The least distance between the points a doubling makes, in paper inches (the setting of File, Options, Advanced). **The one place the window reads it**: the person's setting
    /// ([`InterfacePrefs::connection_min_gap`](crate::prefs_host::InterfacePrefs)), and in a window with no settings the one the window holds.
    pub(crate) fn connection_min_gap(&self) -> f64 {
        self.prefs().map_or(self.ui.connection_min_gap, |profile| profile.get().interface.connection_min_gap)
    }

    /// Sets the least distance between doubled points, in paper inches, from [`MIN_MIN_GAP`] to [`MAX_MIN_GAP`] (the other place that touches the setting). A setting is no edit
    /// of the drawing, and the profile saves what changed, shortly after and when the window closes.
    pub(crate) fn set_connection_min_gap(&mut self, inches: f64) -> Result<()> {
        if !(inches.is_finite() && (MIN_MIN_GAP..=MAX_MIN_GAP).contains(&inches)) {
            return Err(EngineError::BadParams {
                cmd: "window.connectionMinGap".to_owned(),
                msg: format!("`inches` must be a number of paper inches {}", min_gap_range()),
            });
        }
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.connection_min_gap = inches);
            }
            None => self.ui.connection_min_gap = inches,
        }
        Ok(())
    }

    /// `window.connectionMinGap`.
    pub(crate) fn connection_min_gap_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        let wrong = || EngineError::BadParams {
            cmd: "window.connectionMinGap".to_owned(),
            msg: format!("`inches` must be a number of paper inches {}", min_gap_range()),
        };
        let inches = number("window.connectionMinGap", p, "inches").map_err(|_| wrong())?.ok_or_else(wrong)?;
        self.set_connection_min_gap(inches)
    }

    /// What the engine says of the shapes selected: the facts kept for this drawing, revision, page, selection and minimum, or one read now (once). `Err` says in words why there is nothing to ask about.
    fn connection_facts(&self) -> std::result::Result<Arc<Facts>, String> {
        let Some(doc) = self.session.document() else { return Err("no document open".to_owned()) };
        let ids = self.ui.edit.selection();
        let Some(page) = self.ui.edit.selection_page().filter(|_| !ids.is_empty()) else { return Err("nothing is selected".to_owned()) };
        // The shapes selected are of the page the selection was made on, and a run is refused when another page is on view (`selection_target`).
        if self.ui.page.is_some_and(|shown| shown != page) {
            return Err(SELECTION_ELSEWHERE.to_owned());
        }
        // More shapes than the window reads are not read, and are not kept either: one answer serves every such selection.
        if ids.len() > MAX_WINDOW_SHAPES {
            return Ok(Arc::clone(&self.ui.points.unread));
        }
        let min_gap = self.connection_min_gap();
        let key = (self.ui.generation, self.session.revision(), page, min_gap.to_bits());
        Ok(self.ui.points.facts(key, ids, || read_facts(doc, page, ids, min_gap)))
    }

    /// How far the pointer reaches to take an edge, in inches of the page at the zoom: five screen points (`HIT_REACH`, as a shape is hit).
    fn connection_reach(&self) -> Option<f64> {
        let view = self.ui.page.and_then(|page| self.ui.views.get(&page))?;
        let reach = f64::from(HIT_REACH) / view.scale();
        (reach.is_finite() && reach > 0.0).then_some(reach)
    }

    /// The edges `aim` means, from what the engine said: the edge nearest the place (the pointer's, or the right click's) within the pointer's reach, else every edge.
    fn connection_target(&self, facts: &Facts, aim: Aim) -> Target {
        let place = match aim {
            Aim::All => None,
            Aim::Pointer => self.ui.edit.hover,
            Aim::Menu => self.ui.edit.context,
        };
        let (Some(at), Some(reach)) = (place, self.connection_reach()) else { return Target::Every };
        match facts {
            Facts::Read(shapes) => nearest_edge(shapes, at, reach).map_or(Target::Every, |(shape, edge)| Target::Edge { shape, edge }),
            Facts::Unread => Target::Near { at, reach },
        }
    }

    /// The edges `act` would change for `aim`, or why it cannot run now.
    fn connection_plan(&self, act: Act, aim: Aim) -> std::result::Result<Target, String> {
        let facts = self.connection_facts()?;
        let target = self.connection_target(&facts, aim);
        verdict_of(&facts, act, target, self.connection_min_gap())?;
        Ok(target)
    }

    /// Whether `act` can run for `aim` now, and if not why.
    pub(crate) fn connection_verdict(&self, act: Act, aim: Aim) -> std::result::Result<(), String> {
        self.connection_plan(act, aim).map(|_| ())
    }

    /// Whether `window.connectionPointsDo` can run at all: a doubling or a halving of every edge can. This is what the command's enabled state is for a caller that names no action.
    pub(crate) fn connection_verdict_any(&self) -> std::result::Result<(), String> {
        self.connection_verdict(Act::Double, Aim::All).or_else(|first| self.connection_verdict(Act::Halve, Aim::All).map_err(|_| first))
    }

    /// Whether a control or a key that runs `window.connectionPointsDo` with `args` (the text of a JSON object) can run now, and if not why.
    pub(crate) fn connection_verdict_for(&self, args: &str) -> std::result::Result<(), String> {
        let parsed = serde_json::from_str::<Value>(args).ok();
        let word = |key: &str| parsed.as_ref().and_then(|v| v.get(key)).and_then(Value::as_str);
        let Some(act) = word("action").and_then(Act::from_word) else { return self.connection_verdict_any() };
        self.connection_verdict(act, word("target").and_then(Aim::from_word).unwrap_or(Aim::Pointer))
    }

    /// `window.connectionPointsDo`: the engine's `shape.connection_points` on the edge `aim` means, or on every edge of the shapes selected.
    pub(crate) fn connection_points_window_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        let (act, aim) = request_of(p)?;
        let (page, ids) = self.selection_target(COMMAND)?;
        let target = self.connection_plan(act, aim).map_err(|reason| EngineError::Disabled { cmd: COMMAND.to_owned(), reason })?;
        let mut params = json!({"action": act.word(), "page": page, "min_gap": self.connection_min_gap()});
        let mut set = |key: &str, value: Value| {
            if let Some(map) = params.as_object_mut() {
                map.insert(key.to_owned(), value);
            }
        };
        match target {
            Target::Edge { shape, edge } => {
                set("id", json!(shape));
                set("edge", json!(edge));
            }
            Target::Every | Target::Near { .. } => {
                if ids.len() > MAX_SHAPES_PER_CALL {
                    return Err(bad(COMMAND, format!("at most {MAX_SHAPES_PER_CALL} shapes may be changed in one call: {} are selected", ids.len())));
                }
                set("ids", json!(ids));
                if let Target::Near { at, reach } = target {
                    set("at", json!({"x": at.0, "y": at.1}));
                    set("reach", json!(reach));
                }
            }
        }
        let answer = self.execute("shape.connection_points", &params)?;
        self.ui.points_note = Some(notice_of(act, &answer));
        Ok(())
    }
}

/// What the engine says of the shapes `ids` of `page` under `min_gap`, or why the window does not read them.
fn read_facts(doc: &Document, page: u32, ids: &[u32], min_gap: f64) -> Facts {
    crate::work::count(|w| w.connection_edge_queries += 1);
    match query_edges(doc, page, ids, min_gap) {
        Ok(answer) => {
            let edges: usize = answer.shapes.iter().map(|s| s.edges.len()).sum();
            if edges > MAX_WINDOW_EDGES { Facts::Unread } else { Facts::Read(answer.shapes) }
        }
        Err(_) => Facts::Unread,
    }
}

/// A length of paper in millimetres, as the words of a refusal say it.
fn mm(inches: f64) -> String {
    length_text(inches, Unit::Millimetre)
}

/// The range of the minimum distance in words, in both units: "from 0.01 in to 2 in (0.254 mm to 50.8 mm)".
pub(crate) fn min_gap_range() -> String {
    format!("from {} to {} ({} to {})", length_text(MIN_MIN_GAP, Unit::Inch), length_text(MAX_MIN_GAP, Unit::Inch), mm(MIN_MIN_GAP), mm(MAX_MIN_GAP))
}

fn no_room(gap: f64, min_gap: f64) -> String {
    if gap.is_finite() && gap > 0.0 {
        format!("no edge has room: a doubling would put points {} apart, under the minimum of {} (Options)", mm(gap), mm(min_gap))
    } else {
        format!("no edge has room: a doubling would put points under the minimum of {} apart (Options)", mm(min_gap))
    }
}

fn past_cap(id: u32, points: u32, adds: u32) -> String {
    format!(
        "shape {id} would have {} connection points, past the {MAX_POINTS_PER_SHAPE} a connector looks at: it would be left as it was",
        points.saturating_add(adds)
    )
}

/// Whether a doubling of `edge` of `shape` can run: it has room under the minimum distance and the shape takes the points.
fn can_double_edge(shape: &ShapeEdges, edge: &EdgeInfo, min_gap: f64) -> std::result::Result<(), String> {
    if edge.adds == 0 {
        return Err(no_room(edge.gap, min_gap));
    }
    let points = u32::try_from(shape.points).unwrap_or(u32::MAX);
    if fits(points, edge.adds) { Ok(()) } else { Err(past_cap(shape.id, points, edge.adds)) }
}

/// Whether a doubling of every edge of `shapes` can run: some shape that can be read can take it. The reason when none can.
fn can_double_every(shapes: &[&ShapeEdges], min_gap: f64) -> std::result::Result<(), String> {
    if shapes.iter().any(|s| s.can_double) {
        return Ok(());
    }
    // Why: the smallest gap an edge without room would have made, else the first shape the cap stops.
    let gap =
        shapes.iter().flat_map(|s| s.edges.iter()).filter(|e| e.adds == 0).map(|e| e.gap).filter(|g| g.is_finite()).fold(f64::INFINITY, f64::min);
    if gap.is_finite() {
        return Err(no_room(gap, min_gap));
    }
    for shape in shapes {
        let points = u32::try_from(shape.points).unwrap_or(u32::MAX);
        if let Some(edge) = shape.edges.iter().find(|e| e.adds > 0 && !fits(points, e.adds)) {
            return Err(past_cap(shape.id, points, edge.adds));
        }
    }
    Err("no shape selected has an edge to put more connection points on".to_owned())
}

/// Whether `act` can run on `target` as the engine said of the shapes, and if not why. A target that is not in what the engine said, and every kind of answer that is not read, is left on.
fn verdict_of(facts: &Facts, act: Act, target: Target, min_gap: f64) -> std::result::Result<(), String> {
    let Facts::Read(shapes) = facts else { return Ok(()) };
    match target {
        Target::Edge { shape, edge } => {
            let found = shapes.iter().find(|s| s.id == shape).and_then(|s| s.edges.iter().find(|e| e.edge == edge).map(|e| (s, e)));
            let Some((shape, edge)) = found else { return Ok(()) };
            match act {
                Act::Double => can_double_edge(shape, edge, min_gap),
                Act::Halve if edge.newest.is_some() => Ok(()),
                Act::Halve => Err(NOTHING_TO_HALVE.to_owned()),
            }
        }
        Target::Every | Target::Near { .. } => {
            let usable: Vec<&ShapeEdges> = shapes.iter().filter(|s| s.refused.is_none()).collect();
            if usable.is_empty() {
                return Err(shapes
                    .iter()
                    .find_map(|s| s.refused.clone())
                    .unwrap_or_else(|| "no shape selected has an outline to put connection points on".to_owned()));
            }
            // A shape with more edges than the answer lists is not known to be unable: the engine's words say.
            if usable.iter().any(|s| s.truncated) {
                return Ok(());
            }
            match act {
                Act::Double => can_double_every(&usable, min_gap),
                Act::Halve if usable.iter().any(|s| s.can_halve) => Ok(()),
                Act::Halve => Err(NOTHING_TO_HALVE.to_owned()),
            }
        }
    }
}

/// The distance from `at` to the edge's path, if it is within `reach` (the box of the path is tried first).
fn edge_distance(edge: &EdgeInfo, at: P, reach: f64) -> Option<f64> {
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in &edge.path {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    if !(at.0 >= lo.0 - reach && at.0 <= hi.0 + reach && at.1 >= lo.1 - reach && at.1 <= hi.1 + reach) {
        return None;
    }
    let mut best = f64::INFINITY;
    for pair in edge.path.windows(2) {
        if let [a, b] = pair {
            best = best.min(distance_to_segment(at, *a, *b));
        }
    }
    // A closed edge's places are joined last to first.
    if edge.kind == EdgeKind::Closed
        && let (Some(first), Some(last)) = (edge.path.first(), edge.path.last())
    {
        best = best.min(distance_to_segment(at, *last, *first));
    }
    if let [only] = edge.path.as_slice() {
        best = best.min(crate::edit::geom::distance(at, *only));
    }
    (best <= reach).then_some(best)
}

/// The edge of the shapes nearest `at` within `reach` (inches of the page), as (the shape, the edge): ties go to the earlier, as the engine's pick has it.
pub(crate) fn nearest_edge(shapes: &[ShapeEdges], at: P, reach: f64) -> Option<(u32, u32)> {
    if !(at.0.is_finite() && at.1.is_finite() && reach.is_finite() && reach > 0.0) {
        return None;
    }
    let mut best: Option<(f64, u32, u32)> = None;
    for shape in shapes.iter().filter(|s| s.refused.is_none()) {
        for edge in &shape.edges {
            if let Some(d) = edge_distance(edge, at, reach)
                && best.is_none_or(|(b, ..)| d < b - TIE)
            {
                best = Some((d, shape.id, edge.edge));
            }
        }
    }
    best.map(|(_, shape, edge)| (shape, edge))
}

/// `action` and `target` of a call of `window.connectionPointsDo`.
fn request_of(p: &Map<String, Value>) -> Result<(Act, Aim)> {
    let word = match p.get("action") {
        None | Some(Value::Null) => return Err(bad(COMMAND, "missing `action`: double or halve")),
        Some(Value::String(word)) => word.as_str(),
        Some(_) => return Err(bad(COMMAND, "`action` must be text: double or halve")),
    };
    let act = match Act::from_word(word) {
        Some(act) => act,
        None if word == "set_count" => return Err(bad(COMMAND, "set_count was dropped: double or halve")),
        None => return Err(bad(COMMAND, format!("`action` must be `double` or `halve`, not `{}`", shown(word, 32)))),
    };
    let aim = match p.get("target") {
        None | Some(Value::Null) => Aim::Pointer,
        Some(Value::String(word)) => Aim::from_word(word).ok_or_else(|| {
            bad(
                COMMAND,
                format!(
                    "`target` must be `pointer` (the edge under the pointer), `all` (every edge) or `menu` (the edge at the right click), not `{}`",
                    shown(word, 32)
                ),
            )
        })?,
        Some(_) => return Err(bad(COMMAND, "`target` must be text: pointer, all or menu")),
    };
    Ok((act, aim))
}

/// The words of the status bar for what a call did: "Connection points doubled on 1 edge of shape 3 (1 to 3)", the points of the shape in all when it was several edges, and a shape the engine left as it was.
/// The numbers are joined by a word ("1 to 3"), as the notice has always said them, where an arrow could be; the window's faces draw U+2192, so the word is the notice's own wording and not a gap in the faces.
fn notice_of(act: Act, answer: &Value) -> String {
    let shapes = answer["shapes"].as_array().map_or(&[][..], Vec::as_slice);
    let count = |v: &Value| v.as_array().map_or(0, Vec::len);
    let changed: Vec<&Value> = shapes.iter().filter(|s| count(&s["edges"]) > 0).collect();
    let edges: usize = changed.iter().map(|s| count(&s["edges"])).sum();
    let plural = |n: usize, one: &str| if n == 1 { format!("{n} {one}") } else { format!("{n} {one}s") };
    let mut text = match changed.as_slice() {
        [] => format!("No connection points were {}", act.past()),
        [only] => {
            let id = only["id"].as_u64().unwrap_or(0);
            match only["edges"].as_array().map(Vec::as_slice) {
                Some([edge]) => format!(
                    "Connection points {} on 1 edge of shape {id} ({} to {})",
                    act.past(),
                    edge["before"].as_u64().unwrap_or(0),
                    edge["after"].as_u64().unwrap_or(0)
                ),
                _ => format!(
                    "Connection points {} on {} of shape {id} ({} to {} points in all)",
                    act.past(),
                    plural(edges, "edge"),
                    only["points_before"].as_u64().unwrap_or(0),
                    only["points_after"].as_u64().unwrap_or(0)
                ),
            }
        }
        many => {
            let sum = |key: &str| many.iter().map(|s| s[key].as_u64().unwrap_or(0)).sum::<u64>();
            format!(
                "Connection points {} on {} of {} ({} to {} points in all)",
                act.past(),
                plural(edges, "edge"),
                plural(many.len(), "shape"),
                sum("points_before"),
                sum("points_after")
            )
        }
    };
    // What the engine left as it was: a shape that could not be changed, in its words, and the edges that had no room under the minimum distance.
    let left: Vec<&str> = shapes.iter().filter_map(|s| s["skipped"].as_str()).collect();
    if let Some(first) = left.first() {
        text.push_str(&format!(". {first}"));
        if left.len() > 1 {
            text.push_str(&format!(" ({} more shapes were left as they were)", left.len() - 1));
        }
    }
    let no_room: usize = shapes.iter().map(|s| count(&s["skipped_edges"])).sum();
    if no_room > 0 {
        text.push_str(&format!(". {} had no room under the minimum distance (Options)", plural(no_room, "edge")));
    }
    text
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/conn_edges/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/conn_edges/seams.rs"]
mod seams;
