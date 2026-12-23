//! The stencils the Shapes window lists, read from the engine's `stencil.list`, and what each master's tile shows.
//!
//! The window knows no stencil by name: it asks the engine which stencils there are and which masters each holds ([`parse`]), and drops a
//! master by its id with `shape.drop` (with `stencil` for a stencil opened from a file), so a stencil the engine gains appears with no
//! change here. A hidden master is left out, and at most [`MAX_MASTERS`] of a stencil are
//! shown. A tile's figure is the one drawn in code for a master of Basic Shapes (`icons`, by id), else the icon of a stencil file's
//! master (`icon_image.rs`), else the master's own outline ([`figure_of`]: lines and no fills, a one-dimensional master with the ends and
//! pattern of [`tile_ends`], a group as its members), else, for a master the engine cannot drop, a plain box of its default size. A
//! master of a stencil file is drawn in a session of its own (`Scratch`), so the person's drawing is not touched.

pub mod cache;
pub mod metrics;
pub mod selection;
pub mod stack;
pub mod stencil_files;
pub mod tile_ends;
pub mod tree;

pub(crate) mod shapes_window;
pub(crate) mod stencil_wait;

mod figure;
mod master_info;
mod pattern_use;
mod scratch;
mod stencil_info;

pub use figure::{Art, Figure};
pub use master_info::MasterInfo;
pub use pattern_use::PatternUse;
pub use scratch::Scratch;
pub use stencil_info::{OFFERED, StencilInfo};

use std::collections::{HashMap, HashSet};

use diacraft_engine::Session;
use diacraft_engine::stencil::Units;
use diacraft_engine::stencil::quick::MAX_KEY_BYTES;
use serde_json::{Value, json};

use crate::edit::geom::{self, P};
use crate::edit::scene::{Ink, Item, Kind as ItemKind, Scene};
use crate::stencils::tile_ends::Ends;
use crate::window::icons::Base;

/// The most stencils (open or available), masters of one stencil, and characters of a name the window takes from a list. The built-in catalogue planned for 0.2.6 holds about 250
/// stencils, and More Shapes lists every one of them.
const MAX_STENCILS: usize = 1_024;
pub const MAX_MASTERS: usize = 2_048;
const NAME_CHARS: usize = 64;
/// The most characters of a master's prompt the window keeps.
const PROMPT_CHARS: usize = 512;
/// The most members of a group master, and the most points in all, that a tile is drawn from: a hostile group is drawn to these and no further.
const MAX_TILE_MEMBERS: usize = 256;
const MAX_TILE_POINTS: usize = 20_000;
/// The most corners and vertices the cutting of one figure's areas into triangles looks at (`geom::triangulate_within`): the longest ring of the bundled crops takes some 4 million,
/// and a hostile ring stops here, with the rest of its fill cut as a fan.
const FILL_WORK: usize = 100_000_000;

/// The id of the Quick Shapes stencil, and of the search results, in the window's list.
pub(crate) const QUICK_ID: &str = "quick";
pub(crate) const SEARCH_ID: &str = "search";

/// The stencil a master of a gathered list is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub id: String,
    pub name: String,
}

/// What a stencil of the Shapes window is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// A stencil of the engine's or one opened from a file.
    #[default]
    Normal,
    /// The Quick Shapes stencil: the Quick Shapes of every open stencil, each stencil's under its name.
    Quick,
    /// The results of a search for shapes, each stencil's matches under its name.
    Search,
}

/// A built-in stencil that is not open: `stencil.list`'s `available`, which More Shapes opens (`stencil.open {id}`).
#[derive(Clone, Debug, PartialEq)]
pub struct AvailableStencil {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    /// The folders it stands in, from the category down ([`tree::path_of`]).
    pub folders: Vec<tree::FolderRef>,
    /// The other folders it stands in too (`tree::also_of`).
    pub also: Vec<Vec<tree::FolderRef>>,
    /// How many masters it holds.
    pub masters: usize,
}

/// What an answer of `stencil.search` says: the results as a stencil of their own, and what the search did.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The text that was searched for.
    pub text: String,
    /// The results, each stencil's matches together under its name, in the engine's order.
    pub stencil: StencilInfo,
    /// How many masters matched, listed or not.
    pub matches: u64,
    /// Whether the search reached the end of the stencils (it stops at its limits).
    pub complete: bool,
    /// What the engine says of the search in words (a stop, more matches than were listed).
    pub notes: Vec<String>,
    /// How many times More results was pressed under each heading of the results, by the stencil's id. A new search starts with none.
    pub more: Presses,
}

/// How many times More results was pressed under each heading of the search results, by the stencil's id.
pub type Presses = HashMap<String, u8>;

fn text(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key)?.as_str()?;
    let s: String = s.chars().filter(|c| !c.is_control()).take(NAME_CHARS).collect();
    (!s.trim().is_empty()).then_some(s)
}

/// A master's id as the engine finds it again: at most [`MAX_KEY_BYTES`] bytes with no control character, and never cut (a cut id is another master's or none's).
fn key_of(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key)?.as_str()?;
    (s.len() <= MAX_KEY_BYTES && !s.chars().any(char::is_control) && !s.trim().is_empty()).then(|| s.to_owned())
}

/// A master's prompt as the window can say it: one line, with control characters as spaces, at most 512 characters; `None` for a blank one.
pub(crate) fn prompt_of(text: &str) -> Option<String> {
    let line: String = text.chars().take(PROMPT_CHARS).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let line = line.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

fn size(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite() && *n > 0.0 && *n < 1.0e4).unwrap_or(1.0)
}

/// One master of an answer of `stencil.list`, `stencil.quick` or `stencil.search`; `file` is the id of the stencil file it is in (a built-in master drops by its id alone), and `home`
/// the stencil a gathered list says it is in. `None` for a master with no id or name, or a hidden one.
fn master_of(m: &Value, file: Option<&str>, home: Option<&Home>) -> Option<MasterInfo> {
    if m.get("hidden").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let one_d = m.get("one_d").and_then(Value::as_bool).unwrap_or(false);
    Some(MasterInfo {
        id: key_of(m, "id")?,
        name: text(m, "name")?,
        width: size(m, "width"),
        height: if one_d && m.get("height").and_then(Value::as_f64) == Some(0.0) { 0.0 } else { size(m, "height") },
        one_d,
        autoconnect: m.get("autoconnect").and_then(Value::as_bool) != Some(false),
        part: m.get("part").and_then(Value::as_bool) == Some(true),
        // A master that stands for a group a rule builds is drawn from its own figure and never built for its tile, as a report master is.
        report: file.is_none() && ["report", "built"].iter().any(|key| m.get(*key).is_some_and(Value::is_string)),
        stencil: file.map(str::to_owned),
        member_of: if file.is_none() { key_of(m, "member_of") } else { None },
        icon: m.get("icon").is_some_and(Value::is_object),
        home: home.cloned(),
        ends: m.get("ends").and_then(Ends::read),
        prompt: m.get("prompt").and_then(Value::as_str).and_then(prompt_of),
        pattern: m.get("pattern").and_then(PatternUse::read),
    })
}

/// The masters of an array of them, at most [`MAX_MASTERS`].
fn masters_of(list: Option<&Value>, file: Option<&str>, home: Option<&Home>) -> Vec<MasterInfo> {
    masters_of_at_most(list, file, home, MAX_MASTERS)
}

/// [`masters_of`] with a cap of its own: what is left of the cap of a gathering, so that many groups are read to that cap in all and not to each.
fn masters_of_at_most(list: Option<&Value>, file: Option<&str>, home: Option<&Home>, most: usize) -> Vec<MasterInfo> {
    list.and_then(Value::as_array).map(|ms| ms.iter().filter_map(|m| master_of(m, file, home)).take(most).collect()).unwrap_or_default()
}

/// Gives the masters of the engine's own that have a US and a metric size the size of `units`: for a list the window keeps (the results of a search) while the page on view changes.
pub(crate) fn size_for(masters: &mut [MasterInfo], units: Units) {
    for master in masters.iter_mut().filter(|m| m.stencil.is_none()) {
        if let Some(spec) = diacraft_engine::stencil::find_master(&master.id).filter(|m| m.has_unit_sizes()) {
            (master.width, master.height) = spec.size_in(units);
        }
    }
}

/// The stencils in an answer of `stencil.list`. A stencil or master with no id or name is left out; counts are capped.
pub fn parse(list: &Value) -> Vec<StencilInfo> {
    let Some(stencils) = list.get("stencils").and_then(Value::as_array) else { return Vec::new() };
    stencils
        .iter()
        .take(MAX_STENCILS)
        .filter_map(|s| {
            let id = text(s, "id")?;
            let builtin = s.get("builtin").and_then(Value::as_bool).unwrap_or(true);
            // A bundled stencil is listed as built in, and its masters are those of a file: dropped by the stencil's id.
            let bundled = s.get("bundled").and_then(Value::as_bool) == Some(true);
            let masters = masters_of(s.get("masters"), (!builtin || bundled).then_some(id.as_str()), None);
            let patterns = if builtin { masters_of(s.get("patterns"), None, None) } else { Vec::new() };
            Some(StencilInfo {
                name: text(s, "name")?,
                builtin,
                category: text(s, "category"),
                folders: tree::path_of(s),
                also: tree::also_of(s),
                masters,
                patterns,
                id,
                kind: Kind::Normal,
                quick: 0,
                customized: false,
            })
        })
        .collect()
}

/// What an answer of `stencil.quick` says of the Quick Shapes of each stencil: for each of the stencils `list` holds, the master ids of its group in order, and whether the
/// drawing set it; and the Quick Shapes stencil made of them all. Nothing in the answer is trusted: a group for a stencil the list lacks is left out.
pub(crate) fn apply_quick(list: &mut [StencilInfo], answer: &Value) -> Option<StencilInfo> {
    let groups = answer.get("stencils").and_then(Value::as_array)?;
    let mut gathered: Vec<MasterInfo> = Vec::new();
    for group in groups.iter().take(MAX_STENCILS) {
        let (Some(id), Some(name)) = (text(group, "stencil"), text(group, "name")) else { continue };
        let builtin = group.get("builtin").and_then(Value::as_bool).unwrap_or(true);
        let home = Home { id: id.clone(), name };
        let masters =
            masters_of_at_most(group.get("masters"), (!builtin).then_some(id.as_str()), Some(&home), MAX_MASTERS.saturating_sub(gathered.len()));
        if let Some(stencil) = list.iter_mut().find(|s| s.id == id && !s.is_gathered()) {
            stencil.customized = group.get("customized").and_then(Value::as_bool).unwrap_or(false);
            stencil.quick = put_first(&mut stencil.masters, masters.iter().map(|m| m.id.as_str()));
        }
        gathered.extend(masters);
    }
    Some(StencilInfo {
        id: QUICK_ID.to_owned(),
        name: "Quick Shapes".to_owned(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters: gathered,
        patterns: Vec::new(),
        kind: Kind::Quick,
        quick: 0,
        customized: false,
    })
}

/// Puts the masters called `ids` (those that are in `masters`) first, in the order of `ids`: → how many were. One pass for the places, and one more to put them: no
/// lookup by scanning.
fn put_first<'a>(masters: &mut Vec<MasterInfo>, ids: impl Iterator<Item = &'a str>) -> usize {
    let places: HashMap<&str, usize> = masters.iter().enumerate().map(|(at, m)| (m.id.as_str(), at)).collect();
    let mut order: Vec<usize> = Vec::new();
    let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for id in ids.take(MAX_MASTERS) {
        if let Some(at) = places.get(id).copied()
            && seen.insert(at)
        {
            order.push(at);
        }
    }
    let moved = order.len();
    let mut taken: Vec<Option<MasterInfo>> = std::mem::take(masters).into_iter().map(Some).collect();
    let mut out: Vec<MasterInfo> = Vec::with_capacity(taken.len());
    out.extend(order.iter().filter_map(|at| taken.get_mut(*at).and_then(Option::take)));
    out.extend(taken.into_iter().flatten());
    *masters = out;
    moved
}

/// The results in an answer of `stencil.search`. The masters are capped as a listing's are.
pub(crate) fn parse_search(answer: &Value) -> Option<Found> {
    let groups = answer.get("results").and_then(Value::as_array)?;
    let mut masters: Vec<MasterInfo> = Vec::new();
    for group in groups.iter().take(MAX_STENCILS) {
        let (Some(id), Some(name)) = (text(group, "id"), text(group, "name")) else { continue };
        let builtin = group.get("builtin").and_then(Value::as_bool).unwrap_or(true);
        let home = Home { id: id.clone(), name };
        masters.extend(masters_of_at_most(
            group.get("masters"),
            (!builtin).then_some(id.as_str()),
            Some(&home),
            MAX_MASTERS.saturating_sub(masters.len()),
        ));
    }
    let notes = answer
        .get("notes")
        .and_then(Value::as_array)
        .map(|n| n.iter().filter_map(Value::as_str).take(4).map(|t| t.chars().filter(|c| !c.is_control()).take(400).collect()).collect())
        .unwrap_or_default();
    let stencil = StencilInfo {
        id: SEARCH_ID.to_owned(),
        name: "Search Results".to_owned(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters,
        patterns: Vec::new(),
        kind: Kind::Search,
        quick: 0,
        customized: false,
    };
    Some(Found {
        text: answer.get("text").and_then(Value::as_str).map(|t| t.chars().filter(|c| !c.is_control()).take(256).collect()).unwrap_or_default(),
        stencil,
        matches: answer.get("matches").and_then(Value::as_u64).unwrap_or(0),
        complete: answer.get("complete").and_then(Value::as_bool).unwrap_or(true),
        notes,
        more: Presses::new(),
    })
}

/// The built-in stencils in an answer of `stencil.list` that are not open (`available`), with the same bounds as [`parse`].
pub(crate) fn parse_available(list: &Value) -> Vec<AvailableStencil> {
    let Some(available) = list.get("available").and_then(Value::as_array) else { return Vec::new() };
    available
        .iter()
        .take(MAX_STENCILS)
        .filter_map(|s| {
            let masters = s.get("masters_total").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
            Some(AvailableStencil {
                id: text(s, "id")?,
                name: text(s, "name")?,
                category: text(s, "category"),
                folders: tree::path_of(s),
                also: tree::also_of(s),
                masters,
            })
        })
        .collect()
}

/// The stencils the engine has: its `stencil.list`, asked of a session of its own (the command needs no drawing).
pub fn builtin() -> Vec<StencilInfo> {
    Session::new().execute("stencil.list", &json!({})).map(|answer| parse(&answer)).unwrap_or_default()
}

/// The tiles a stencil shows beyond its masters, drawn quiet: figures the window has and the stencil has no master for yet.
pub fn planned(stencil_id: &str) -> &'static [(Base, &'static str)] {
    match stencil_id {
        "basic" => &[(Base::Star, "Star"), (Base::Cross, "Cross"), (Base::Arrow, "Arrow"), (Base::Cylinder, "Cylinder")],
        _ => &[],
    }
}

/// The figures drawn in code for the masters of Basic Shapes, by id: a master of another stencil with the same name is a shape of its own.
pub fn drawn_in_code(id: &str) -> Option<Base> {
    Some(match id {
        "rectangle" => Base::Rect,
        "square" => Base::Square,
        "ellipse" => Base::Ellipse,
        "circle" => Base::Circle,
        "triangle" => Base::Triangle,
        "right_triangle" => Base::RightTriangle,
        "diamond" => Base::Diamond,
        "pentagon" => Base::Pentagon,
        "hexagon" => Base::Hexagon,
        "octagon" => Base::Octagon,
        "parallelogram" => Base::Parallelogram,
        "trapezoid" => Base::Trapezoid,
        _ => return None,
    })
}

/// The figure of a master, from its own geometry: dropped on a scratch drawing and read back through the scene the pointer uses. `None`
/// when the engine has no such master.
pub fn figure_of(master: &MasterInfo) -> Option<Figure> {
    figure_in(&mut Session::new(), None, master)
}

/// Whether `master` is a built-in report master or one that stands for a group a rule builds: its drop places no shape of its own.
pub(crate) fn runs_report(master: &MasterInfo) -> bool {
    master.stencil.is_none() && master.report
}

/// The figure of `master` dropped on a new drawing of `session`; `stencil` is the stencil file's id in that session, for a master of one.
fn figure_in(session: &mut Session, stencil: Option<&str>, master: &MasterInfo) -> Option<Figure> {
    // A bundled stencil is closed by a new drawing, and reading it again for each tile would cost the read of the whole file: the drawing the session has is kept, and the drop is
    // taken back after the figure is read.
    let kept = stencil.is_some_and(|id| session.stencils().bundled_open(id).is_some());
    if !kept {
        session.execute("file.new", &json!({})).ok()?;
    }
    let page = session.document()?.pages.iter().next()?.id;
    let mut params = json!({"master": master.id, "page": page, "x": 5.0, "y": 4.0});
    if let (Some(stencil), Some(map)) = (stencil, params.as_object_mut()) {
        map.insert("stencil".to_owned(), json!(stencil));
    }
    // A report master places no shape of its own: its tile is its own figure, placed as a master is, and its report is never run for it.
    let report_master = stencil.is_none() && runs_report(master);
    let dropped = if report_master { Err(None) } else { session.execute("shape.drop", &params).map_err(Some) };
    let id = match dropped {
        Ok(dropped) => u32::try_from(dropped.get("id")?.as_u64()?).ok()?,
        // A built-in master whose drop on a bare page is refused (a Separator, which only splits a phase), and a report master, are drawn as
        // their own shape, placed as a master is.
        Err(_) if stencil.is_none() => {
            let spec = diacraft_engine::stencil::find_master(&master.id)?;
            session.edit("Tile", |doc| diacraft_engine::draw::drop_shape(doc, page, spec, 5.0, 4.0).map_err(|e| e.into_engine("shape.drop"))).ok()?.id
        }
        Err(_) => return None,
    };
    let scene = Scene::build_all(session.document()?, page, session.revision())?;
    if kept {
        session.execute("edit.undo", &json!({})).ok()?;
    }
    let item = scene.get(id)?;
    let (frame, paths) = drawn(&scene, item);
    let ends = master.directed_preview().then(|| master.ends.unwrap_or(Ends::PLAIN));
    tile_figure(frame, &paths, ends, master.stencil.is_none() && master.id == "arrows.four-way")
}

/// The figure of shape `id` on `page` of `doc`: its own outline in its box, read as a tile's figure is. `None` where it draws nothing.
pub(crate) fn figure_of_shape(doc: &diacraft_engine::doc::Document, page: u32, id: u32) -> Option<Figure> {
    let scene = Scene::build_all(doc, page, 0)?;
    let (frame, paths) = drawn(&scene, scene.get(id)?);
    tile_figure(frame, &paths, None, false)
}

/// The union of two boxes, each as its lower left and upper right corners.
fn union(a: (P, P), b: (P, P)) -> (P, P) {
    ((a.0.0.min(b.0.0), a.0.1.min(b.0.1)), (a.1.0.max(b.1.0), a.1.1.max(b.1.1)))
}

/// What the tile of a dropped shape is drawn from: the box to fit, and the paths in it (page inches, as the scene reads them). **Only what the page paints is drawn** (`Item::painted_paths`: a section that
/// is hidden, a shape with no line and no fill and a path with no stroke and no fill are left out, as the renderer leaves them), so the tile is the figure the shape draws and not the geometry it holds.
/// **A shape** is its own outline in its own frame. **A one-dimensional shape** is its outline in the box of its frame and its geometry together (a loop may go out farther than the line is long).
/// **A group** is the outlines of its members at every depth ([`members_of`]) with its own, in the box of them all: its frame is no outline, and a group master has nothing to draw there.
/// Of the paths painted, **those that can be seen on white paper** are drawn ([`seen_on_paper`]).
fn drawn(scene: &Scene, item: &Item) -> ((P, P), Vec<Vec<P>>) {
    let mut paths: Vec<(&Vec<P>, Ink)> = item.inked_paths().collect();
    let mut frame = item.frame;
    match item.kind {
        // A shape whose own box has no size, a figure that reaches out of an empty frame, is drawn in the box of what it paints.
        ItemKind::Shape if (frame.1.0 - frame.0.0).abs() <= 1.0e-9 && (frame.1.1 - frame.0.1).abs() <= 1.0e-9 => {
            frame = item.painted_bounds().unwrap_or(frame);
        }
        ItemKind::Shape => {}
        ItemKind::Connector => frame = item.painted_bounds().map_or(frame, |painted| union(frame, painted)),
        ItemKind::Group => {
            frame = item.painted_bounds().map_or(frame, |painted| union(frame, painted));
            for member in members_of(scene, item.id) {
                paths.extend(member.inked_paths());
                frame = member.painted_bounds().map_or(frame, |painted| union(frame, painted));
            }
        }
    }
    (frame, cut_to(seen_on_paper(paths), MAX_TILE_POINTS))
}

/// Of `paths`, in the order the page draws them, those a tile draws. **A tile draws lines and no fills**, so a path that the page gives no line and fills with the paper's own white is no part
/// of the figure: each valve of Pipes and Valves stands on such a box, which lets it cover the pipe under it, and the outline of that box is a closed box where the page shows an open bow tie.
/// **Over a colour** such a fill shows (a white detail of an icon) and stays, and a fill of a colour is seen by its edge. Where nothing at all would be left (the white box of a label), every
/// path stays, so that the tile still says where the shape is.
fn seen_on_paper(paths: Vec<(&Vec<P>, Ink)>) -> Vec<Vec<P>> {
    // The box round the colours painted so far.
    let mut colours: Option<(P, P)> = None;
    let seen: Vec<bool> = paths
        .iter()
        .map(|(path, ink)| {
            let here = geom::bounds_of(path.iter());
            let over_a_colour = here.zip(colours).is_some_and(|(a, b)| overlap(a, b));
            if ink.colour {
                colours = here.map(|here| colours.map_or(here, |before| union(before, here))).or(colours);
            }
            ink.line || ink.colour || over_a_colour
        })
        .collect();
    let none = !seen.contains(&true);
    paths.into_iter().zip(seen).filter(|(_, seen)| none || *seen).map(|((path, _), _)| path.clone()).collect()
}

/// Whether two boxes, each as its lower left and upper right corners, share some area.
fn overlap(a: (P, P), b: (P, P)) -> bool {
    a.0.0 < b.1.0 && b.0.0 < a.1.0 && a.0.1 < b.1.1 && b.0.1 < a.1.1
}

/// `paths` cut to `most` points in all: the paths in order, the one that crosses the limit shortened, and the rest left out.
fn cut_to(mut paths: Vec<Vec<P>>, most: usize) -> Vec<Vec<P>> {
    let mut left = most;
    paths.retain_mut(|path| {
        path.truncate(left);
        left = left.saturating_sub(path.len());
        !path.is_empty()
    });
    paths
}

/// The members of the group `group`, at every depth, in the order the scene read them (a later one is in front of an earlier one): at most [`MAX_TILE_MEMBERS`]. The scene lists
/// a member after the group it is in, so one pass finds them all.
fn members_of(scene: &Scene, group: u32) -> Vec<&Item> {
    let mut reached: HashSet<u32> = HashSet::from([group]);
    let mut found: Vec<&Item> = Vec::new();
    for member in &scene.members {
        if found.len() >= MAX_TILE_MEMBERS {
            break;
        }
        if member.parent.is_some_and(|parent| reached.contains(&parent)) {
            reached.insert(member.id);
            found.push(member);
        }
    }
    found
}

/// The figure of a tile from what a master draws: the `frame` that holds it, its `paths` (closed ones are areas, open ones lines) and, for a one-dimensional master of the engine's
/// own, its `ends` (the marks `tile_ends.rs` puts on the open paths, and the pattern). The longer side of the box is 1 and y runs up. `None` when there is nothing to draw, or no box.
pub(crate) fn tile_figure(frame: (P, P), paths: &[Vec<P>], ends: Option<Ends>, separate_strokes: bool) -> Option<Figure> {
    let (lo, hi) = frame;
    let (w, h) = ((hi.0 - lo.0).abs(), (hi.1 - lo.1).abs());
    let longest = w.max(h);
    if !(w.is_finite() && h.is_finite() && longest > 1.0e-9) {
        return None;
    }
    let fit = |p: &P| ((p.0 - lo.0) / longest, (p.1 - lo.1) / longest);
    let (mut areas, mut lines) = (Vec::new(), Vec::new());
    let mut work = FILL_WORK;
    for path in paths {
        let points: Vec<P> = path.iter().map(fit).collect();
        let closed = points.len() >= 4 && points.first().zip(points.last()).is_some_and(|(a, b)| geom::distance(*a, *b) < 1.0e-6);
        if closed {
            let triangles = geom::triangulate_within(&points, &mut work);
            areas.push((points, triangles));
        } else if points.len() >= 2 {
            lines.push(points);
        }
    }
    let (fills, marks) = ends.map_or_else(Default::default, |ends| {
        let decor = tile_ends::decorate(&mut lines, ends);
        (decor.fills, decor.strokes)
    });
    let pattern = ends.map_or(1, |ends| ends.pattern);
    let drawn = !areas.is_empty() || !lines.is_empty() || !fills.is_empty() || !marks.is_empty();
    drawn.then_some(Figure { aspect: (w / longest, h / longest), areas, lines, separate_strokes, pattern, fills, marks })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/stencils/render_agreement.rs"]
pub(crate) mod render_agreement;

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/stencils/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/ui-egui/src/stencils/kani_proofs.rs"]
mod kani_proofs;
