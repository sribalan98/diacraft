//! The shapes of a page.
//!
//! A page's drawing shapes are numbered in document order, pre-order (`index.rs`). This reader models the plain shapes, frames holding a
//! `draw:text-box` or a `draw:image`, custom shapes (`custom.rs`), connectors (`connectors.rs`), groups with their members, and the objects it cannot
//! draw, each a `Foreign` shape on its frame, drawn from its replacement image when it has one and counted by kind. A hyperlink wrapper
//! (`draw:a`) is numbered and kept whole in the page's passthrough with its child, and counted. A shape's cells are its frame, geometry, four
//! standard connection rows, layer, names, style links and local cells, and text (`text.rs`); every attribute the reader does not map is kept in its
//! `raw`, and every child it does not read in its `passthrough`, as the file has them.

mod affine;
mod bounds;
mod built;
mod cx;
mod frame_shows;
mod level_read;
mod number_pass;
mod page_read;
mod scope;
mod shared;
mod turned;

pub use frame_shows::TEXT_OBJECT_ROW;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Cell, CellName, Links, Passthrough, RawAttrs, RawElement, RawNode, Row, Section, Shape, Sheet};
use diacraft_sheetxml::passthrough::raw_element;

use super::connectors::{self, Placed};
use super::custom;
use super::geometry::{self, ArcAxes, Budget};
use crate::error::OdgError;
use crate::ext::docfile::Binding;
use crate::ext::member_positions::{AXES, Positions};
use crate::index::{PageShapes, PageSource};
use crate::read::styling::props::{Out, Serves};
use crate::read::styling::styles::{Family, Resolved};
use crate::read::values::cells::{self, Forms};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units::{self, LenUnit};
use crate::read::{Reader, cost, document, styling, values};
use crate::write::elements::groups::FaceMark;
pub(crate) use affine::Affine;
pub(crate) use bounds::Bounds;
pub(crate) use built::Built;
pub(crate) use cx::Cx;
use frame_shows::{FrameShows, ShapeInput, finish_member, frame_shows, number_of, read_shape, units_of};
pub(crate) use frame_shows::{MemberOutput, glue_box, text_turn_beside_flips, turn_beside_mirrors};
pub(in crate::read) use frame_shows::{Units, inline_bytes, put, resolve_href};
pub(crate) use scope::Scope;
pub(in crate::read) use shared::MOST_INTERNED_BYTES;
pub(crate) use shared::Shared;

/// The most sizes whose connection rows are kept for sharing.
pub(in crate::read) const MOST_SHARED: usize = 4096;

/// The most terms one `draw:transform` holds that are read; real ones hold two.
const MOST_TERMS: usize = 64;

/// What reading one page needs.
pub(crate) struct PageCx {
    /// The page's height, inches, which every shape's y is flipped against.
    pub height: f64,
    /// The page's layer rows by name: each name's row.
    pub layers: HashMap<String, u32>,
    /// What the page may still spend on path commands.
    pub budget: Budget,
    /// What DiaCraft's document file says of the page's groups, by the group's `draw:name` and its number among the groups of that name on the page.
    pub groups: crate::ext::docfile::PageGroups,
    /// The stamps (the names of the members, [`crate::ext::items::group_fp`]) that more than one group with no name of the page has: an item of VSDX data an
    /// unnamed group's key finds, whose stamp is one of these, cannot be told to be that group's and not another's that another program put in its place, so it is left out with a note.
    pub ambiguous: HashSet<crate::ext::fingerprint::Fp>,
    /// The page's annotation children, and the ones the model took as comments.
    pub annotations: document::comments::PageAnnotations,
}

/// What reading a page's shapes gives.
pub(crate) struct PageShapesRead {
    /// The page's `Connect` rows: each attached end of each connector.
    pub connects: Vec<diacraft_doc::Connect>,
    /// The modelled top-level shapes, in drawing order.
    pub shapes: Vec<Arc<Shape>>,
    /// The page's children kept unmodelled, each after as many modelled top-level shapes as came before it in document order.
    pub passthrough: Passthrough,
    pub index: PageShapes,
    /// The page's annotations the model took, in place of the markup.
    pub annotations: document::comments::PageAnnotations,
}

/// A shape's links and the cells its styles give it locally, worked out once for each pair of graphic and paragraph style.
pub(crate) struct ShapeStyle {
    links: Links,
    local: Out,
    /// The chain its text reads through, for its paragraphs and runs.
    text_layers: Vec<(Rc<Resolved>, Serves)>,
    text_size: f64,
    /// Whether the shape draws a fill and a line (`FillPattern` and `LinePattern` not 0): what `hasfill` and `hasstroke` of a custom shape's
    /// equations read, worked out once with the style (a shape reads it, and walks no chain of its own).
    patterns: (bool, bool),
}

/// The kinds of drawing shape element, and what this reader does with each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kindof {
    Rect,
    Ellipse,
    Circle,
    Line,
    Polyline,
    Polygon,
    Path,
    RegularPolygon,
    Frame,
    /// `draw:custom-shape`.
    Custom,
    /// `draw:connector`.
    Connector,
    /// `draw:g`.
    Group,
    /// An object DiaCraft cannot draw, read as a `Foreign` shape on its frame: `draw:measure`, `draw:caption`, `draw:control`,
    /// `dr3d:scene`; the word it is counted under in the report.
    Object(&'static str),
    /// Numbered and kept unmodelled: the word it is counted under.
    Kept(&'static str),
}

/// What pass 1 gives an element: its ordinal in the page's document order, its `ID`, whether it is a copy (its DiaCraft id is held by an
/// earlier shape, so it is read without DiaCraft's data), and whether the page models it (it is not a kept kind, and no ancestor is).
#[derive(Clone, Copy, Debug)]
struct Numbered {
    ordinal: u32,
    id: u32,
    copy: bool,
    kind: Kindof,
    modelled: bool,
    /// For a group: how it finds what DiaCraft's document file says of it: by its number among the groups of its `draw:name` on the page, by its name when
    /// no other group of the page has it, or not at all.
    bound: Binding,
    /// The element is a group's face ([`Met::face`]): numbered, and no shape of the model.
    face: Option<FaceMark>,
}

/// A shape element met in pass 1's walk: its address, the `ID` it asks for, its kind, whether the page models it and, for a group, its `draw:name` and its number among
/// the groups of that name; and how it finds its entry in DiaCraft's document file, which is told when the walk is over.
struct Met<'t> {
    key: usize,
    id: Option<u32>,
    kind: Kindof,
    modelled: bool,
    group: Option<(&'t str, u32)>,
    bound: Binding,
    /// The group (its place in the walk's order) the shape is a member of, and the shape's `draw:name` (the stamps of the groups with no name).
    parent: Option<usize>,
    name: Option<&'t str>,
    /// **The element is its group's own figure**: the first custom shape among a modelled group's own children whose automatic style carries
    /// `diacraft:face="1"`. It is numbered as every shape element is, takes no `ID` and is no member of the group: the group folds it in.
    face: Option<FaceMark>,
}

/// What pass 1 finds on a page: the numbering of each shape element by its address, and the shapes' ids for the connectors that name them.
struct Pass1<'t> {
    numbers: HashMap<usize, Numbered>,
    /// The element (by address) that has each `xml:id`, or a `draw:id` where it has no `xml:id`: the first of a name.
    names: HashMap<&'t str, usize>,
    /// The elements (by address) a connector may name whose standard glue points 1 and 3 are the model's rows 1 and 3 ([`glue_flipped`]).
    flipped: HashSet<usize>,
    /// The custom shapes (by address) a connector may name whose style says their rows start at 0 with the first listed glue point (`diacraft:glue="own"`).
    own: HashSet<usize>,
    /// The groups (by address) whose entry says which standard glue id each of their first four rows is on.
    sides: HashMap<usize, [u32; 4]>,
    /// The elements (by address) a connector may name that say no flips of their own and whose standard points are named by place ([`placed_by_data`]).
    placed: HashMap<usize, Placed>,
    /// The stamps more than one group with no name has ([`PageCx::ambiguous`]).
    ambiguous: HashSet<crate::ext::fingerprint::Fp>,
    /// The modelled connectors, with what they name, for the ends that LibreOffice glued to another connector ([`super::onto`]).
    seen: Vec<super::onto::Seen<'t>>,
}

/// Positions of a member before its enclosing group box is known, together with the evidence carried by its style.
struct MemberPositions {
    page: Positions,
    /// The middle of the box and the ends the markup gave on the page, which a turned group round the member takes into its frame together.
    centre: (f64, f64),
    ends: Option<[(f64, f64); 2]>,
    measured: bool,
    written: Option<Positions>,
    /// The values DiaCraft's data gives the places its formulas control, as the model had them in the group's frame: what a group on its face's frame is judged by (`face_frame`).
    carried: Positions,
    style_file: styling::styles::File,
    pins: [Option<diacraft_doc::FormulaSlot>; 2],
}

/// What one level of a page holds: the modelled shapes in document order, the children kept unmodelled, and, for a group, its own figure.
struct Level {
    shapes: Vec<Built>,
    passthrough: Passthrough,
    face: Option<(Built, FaceMark)>,
}

/// A `draw:transform` read: the map, the unit of its `translate` (for `PinX`'s unit), and whether a shear was left out.
struct Transform {
    map: Affine,
    translate_unit: Option<LenUnit>,
    sheared: bool,
}

/// A shape's frame on the page as R6 reads it.
struct Frame {
    width: f64,
    height: f64,
    /// The image of the frame's centre, page coordinates (y down).
    pin: (f64, f64),
    angle: f64,
    flip_y: bool,
}

/// The frame of a 2-D shape as its attributes give it (what the model writer compares the pose of a shape with, to tell the frame the shape was read with from
/// one an edit changed): the size, the image of the frame's centre on the page (inches, y down), the turn, and whether the map flips the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameRead {
    pub size: (f64, f64),
    pub centre: (f64, f64),
    pub angle: f64,
    pub flipped: bool,
    pub sheared: bool,
}

/// The kind of drawing shape `el` is, or `None` for an element that is not one.
fn shape_kind<'t>(names: &Names<'t>, el: &'t El) -> Option<Kindof> {
    Some(match names.element(el) {
        (Ns::Draw, "rect") => Kindof::Rect,
        (Ns::Draw, "ellipse") => Kindof::Ellipse,
        (Ns::Draw, "circle") => Kindof::Circle,
        (Ns::Draw, "line") => Kindof::Line,
        (Ns::Draw, "polyline") => Kindof::Polyline,
        (Ns::Draw, "polygon") => Kindof::Polygon,
        (Ns::Draw, "path") => Kindof::Path,
        (Ns::Draw, "regular-polygon") => Kindof::RegularPolygon,
        (Ns::Draw, "frame") => Kindof::Frame,
        (Ns::Draw, "custom-shape") => Kindof::Custom,
        (Ns::Draw, "connector") => Kindof::Connector,
        (Ns::Draw, "g") => Kindof::Group,
        (Ns::Draw, "measure") => Kindof::Object("measure"),
        (Ns::Draw, "caption") => Kindof::Object("caption"),
        (Ns::Draw, "control") => Kindof::Object("control"),
        (Ns::Dr3d, "scene") => Kindof::Object("scene_3d"),
        (Ns::Draw, "a") => Kindof::Kept("hyperlink_wrapper"),
        _ => return None,
    })
}

/// Whether the shape elements inside `el` are numbered as shapes of the page too: a group's members, and a hyperlink wrapper's child.
fn holds_shapes(kind: Kindof) -> bool {
    matches!(kind, Kindof::Group | Kindof::Kept("hyperlink_wrapper"))
}

/// The children of a frame that make it an object this reader does not draw.
fn is_object<'t>(names: &Names<'t>, el: &'t El) -> bool {
    matches!(names.element(el), (Ns::Draw, "object" | "object-ole" | "applet" | "plugin" | "floating-frame") | (Ns::Table, "table"))
}

/// Whether `el`, a `draw:frame` the caller has entered, holds an object: the frame of an object that a text frame holds in its text box. The element is no shape of
/// the page and the model keeps none of it, so the shape that holds it is marked ([`TEXT_OBJECT_ROW`]).
pub(in crate::read) fn frame_holds_object<'t>(names: &mut Names<'t>, el: &'t El) -> bool {
    if !names.is(el, Ns::Draw, "frame") {
        return false;
    }
    el.elements().any(|child| {
        let mark = names.enter(child);
        let found = is_object(names, child);
        names.leave(mark);
        found
    })
}

/// What an object with no picture is called on the box that stands for it (the words), by the word it is counted under.
/// `frame_object` is a frame's, which `frame_object_label` tells.
fn object_label(word: &str) -> &'static str {
    match word {
        "measure" => "Dimension line",
        "caption" => "Callout",
        "control" => "Form control",
        "scene_3d" => "3-D scene",
        "fontwork" => "Fontwork",
        _ => "Embedded object",
    }
}

/// Whether the sheet is of a dimension line the reader marked (a `draw:measure`, which has no picture): its `User` row `ODFObject` says so.
pub(crate) fn is_dimension_line(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "User" && s.ix.is_none()).flat_map(|s| s.rows.iter());
    rows.filter(|row| row.name.as_deref() == Some("ODFObject"))
        .any(|row| row.cells.get("Value").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text() == object_label("measure")))
}

/// Whether the sheet is of a 3-D scene the reader marked: its `User` row `ODFObject` says so. A scene turned by DiaCraft is written in the box LibreOffice fits it into, which is not its frame
/// (`write::elements::shapes::objects::scene_turn`), so its carried frame is not judged by the box ([`crate::ext::tier3::stale_pose`]).
pub(crate) fn is_scene(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "User" && s.ix.is_none()).flat_map(|s| s.rows.iter());
    rows.filter(|row| row.name.as_deref() == Some("ODFObject"))
        .any(|row| row.cells.get("Value").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text() == object_label("scene_3d")))
}

fn style_dia(r: &mut Reader, cx: &Cx<'_>, attrs: &values::names::Attrs<'_>) -> (Option<u32>, bool, Option<FaceMark>) {
    let Some(name) = attrs.peek(Ns::Draw, "style-name") else { return (None, false, None) };
    let Some(at) = cx.set.find(r, Family::Graphic, name, cx.file) else { return (None, false, None) };
    cx.set.get(at).filter(|s| !s.common).map_or((None, false, None), |s| (s.dia.id, s.dia.glue_own, s.dia.face))
}

/// Whether a shape element met in pass 1 is its group's face: a custom shape of a modelled group whose own style carries a face mark (`marked`),
/// **the first such of the group** (`faced` holds the groups that have theirs). A second one is read as a shape of the group, and the read says so once for each (one face a group).
fn face_of_element(
    r: &mut Reader,
    marked: Option<FaceMark>,
    (kind, modelled, parent): (Kindof, bool, Option<usize>),
    faced: &mut HashSet<usize>,
) -> Option<FaceMark> {
    let mark = marked.filter(|_| kind == Kindof::Custom && modelled)?;
    let group = parent?;
    if faced.insert(group) {
        return Some(mark);
    }
    r.warn("group_face_twice", || {
        "a group holds a second face (a custom shape marked as the group's own figure or words): it is read as a shape of the group".to_owned()
    });
    None
}

/// Whether the four standard glue points of a shape element are numbered across the model's frame the other way round: **its model has exactly one flip**
/// (`FlipX` and `FlipY` differ) and it is a kind LibreOffice 26.8.2.2 was seen to place them on (a custom shape, a rectangle, an ellipse or circle, a frame).
/// LibreOffice puts them at the middles of the sides of the frame **as it draws it, not mirrored**: its point 1 is the right side's middle of the frame on the page
/// and 3 the left's, whatever the mirrors, while the model's rows mirror with the shape. So beside one flip the model's row 1 (its own left side's middle, which the
/// flip takes to the right) is LibreOffice's point 1, and row 3 its point 3; beside none or two the fixed map of holds (connectors to
/// points 0 to 3 of custom shapes in each mirror state at 0, 30 and 135 degrees, and of rectangles, ellipses, text frames and pictures whose transform flips them, all
/// within 0.01 inch of where LibreOffice ends them; a polygon's points are the middles of the sides of the box of its own points, and keep the fixed map).
///
/// The flips are the reader's own: a negative determinant of `draw:transform` is a `FlipY`, and a custom shape's mirrors (`draw:mirror-horizontal`,
/// `draw:mirror-vertical`, unless the geometry is an object the reader does not draw) are `FlipX` and one more `FlipY` (`custom_geometry`). The walk has entered `el`.
fn glue_flipped<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Kindof,
    attrs: &values::names::Attrs<'t>,
    terms: &mut usize,
) -> bool {
    if !matches!(kind, Kindof::Custom | Kindof::Rect | Kindof::Ellipse | Kindof::Circle | Kindof::Frame) {
        return false;
    }
    let mut read = 0usize;
    let turned = attrs
        .peek(Ns::Draw, "transform")
        .and_then(|text| read_transform(text, &mut read))
        .is_some_and(|t| t.map.a * t.map.d - t.map.b * t.map.c < 0.0);
    *terms += read;
    if kind != Kindof::Custom {
        let mirrors = if kind == Kindof::Frame { picture_mirrors(r, cx, names, el, attrs) } else { (false, false) };
        return turned != (mirrors.0 != mirrors.1);
    }
    let mut mirrors = (false, false);
    for child in el.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "enhanced-geometry") {
            mirrors = custom::mirrors(&names.attrs(child));
            names.leave(mark);
            break;
        }
        names.leave(mark);
    }
    turned != (mirrors.0 != mirrors.1)
}

/// **The flips DiaCraft's data on the own style of an element says**, `FlipX` and `FlipY`, each `None` where it says nothing of it and `Some(false)` where it says the cell is gone.
/// `None` for a style that says nothing of either.
fn flips_said<'t>(r: &mut Reader, cx: &Cx<'_>, attrs: &values::names::Attrs<'t>) -> Result<Option<[Option<bool>; 2]>, OdgError> {
    use crate::ext::names::{CELLS, GONE, Gone};
    let Some(style) = attrs.peek(Ns::Draw, "style-name").and_then(|name| cx.set.find(r, Family::Graphic, name, cx.file)) else { return Ok(None) };
    let Some(data) = cx.set.get(style).filter(|s| !s.common).map(|s| &s.dia.tier2) else { return Ok(None) };
    let says = |(local, value): &&(String, String)| (local == CELLS || local == GONE) && value.contains("Flip");
    if !data.iter().any(|pair| says(&pair)) {
        return Ok(None);
    }
    let pairs: Vec<(String, String)> = data.iter().filter(says).cloned().collect();
    let said = crate::ext::payload::decode(r, &pairs)?;
    let flip = |name: &str| {
        let cell = said.cells.get(name).and_then(|c| c.value.as_ref()?.number()).map(|v| v == 1.0);
        cell.or_else(|| said.gone.iter().any(|g| matches!(g, Gone::Cell(gone) if gone == name)).then_some(false))
    };
    let found = [flip("FlipX"), flip("FlipY")];
    Ok(found.iter().any(Option::is_some).then_some(found))
}

/// **How the standard glue points of an element that says no flips of its own are named** (the bullet on flips, item 6; [`Placed`]): a caption, a 3-D scene or a frame that
/// shows no picture, whose own style carries flips in DiaCraft's data that are not what its `draw:transform` says. `None` for any other element, whose points are named by its markup.
/// The walk has entered `el`.
fn placed_by_data<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Kindof,
    attrs: &values::names::Attrs<'t>,
    terms: &mut usize,
) -> Result<Option<Placed>, OdgError> {
    let frame = match kind {
        Kindof::Object("caption" | "scene_3d") => false,
        Kindof::Frame => true,
        _ => return Ok(None),
    };
    let Some([x, y]) = flips_said(r, cx, attrs)? else { return Ok(None) };
    if frame && matches!(frame_shows(names, cx.package, el), FrameShows::Image(_)) {
        return Ok(None);
    }
    let mut read = 0usize;
    let turned = attrs
        .peek(Ns::Draw, "transform")
        .and_then(|text| read_transform(text, &mut read))
        .is_some_and(|t| t.map.a * t.map.d - t.map.b * t.map.c < 0.0);
    *terms += read;
    let across = (x.unwrap_or(false), y.unwrap_or(turned) != turned);
    Ok((across != (false, false)).then_some(Placed { beside: frame && turned, across }))
}

/// The mirrors the `style:mirror` of a picture frame's graphic style gives: none for a frame that shows no picture, or names no such style.
fn picture_mirrors<'t>(r: &mut Reader, cx: &Cx<'_>, names: &mut Names<'t>, el: &'t El, attrs: &values::names::Attrs<'t>) -> (bool, bool) {
    if !matches!(frame_shows(names, cx.package, el), FrameShows::Image(_)) {
        return (false, false);
    }
    let style = attrs.peek(Ns::Draw, "style-name").and_then(|name| cx.set.find(r, Family::Graphic, name, cx.file));
    style.map_or((false, false), |at| cx.set.mirror_of(r, at))
}

/// The stamps that more than one group with no name of the page has: each group's members are the modelled shapes the walk met inside it, in document order,
/// and its stamp the names they have ([`crate::ext::items::group_fp`], as a group is stamped when its item is written). Each member is charged.
fn ambiguous_stamps(r: &mut Reader, order: &[Met<'_>]) -> Result<HashSet<crate::ext::fingerprint::Fp>, OdgError> {
    let unnamed = |m: &Met<'_>| m.kind == Kindof::Group && m.modelled && m.group.is_some_and(|(name, _)| name.is_empty());
    let mut members: HashMap<usize, Vec<Option<&str>>> = HashMap::new();
    for met in order.iter().filter(|m| m.modelled) {
        if let Some(group) = met.parent.filter(|g| order.get(*g).is_some_and(unnamed)) {
            members.entry(group).or_default().push(met.name);
        }
    }
    r.take_items(members.values().map(Vec::len).sum())?;
    let mut seen: HashMap<crate::ext::fingerprint::Fp, u32> = HashMap::new();
    for (at, met) in order.iter().enumerate() {
        if !unnamed(met) {
            continue;
        }
        let names = members.get(&at).map_or(&[][..], Vec::as_slice);
        let count = seen.entry(crate::ext::items::group_fp(names.iter().copied())).or_insert(0);
        *count = count.saturating_add(1);
    }
    Ok(seen.into_iter().filter(|(_, n)| *n > 1).map(|(fp, _)| fp).collect())
}

/// Pass 1: every drawing shape element of the page, in pre-order, with the `ID` it takes: its DiaCraft id when no earlier shape on the
/// page carries it, else the next number not taken. Keyed by the element's address, which the second pass looks up.
fn number<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    page: &'t El,
    groups: &mut crate::ext::docfile::PageGroups,
) -> Result<Pass1<'t>, OdgError> {
    let mut walk = number_pass::walk_page(r, cx, names, page)?;
    let sides = number_pass::bind_groups(&walk.group_names, groups, &mut walk.order);
    let (taken, owner) = number_pass::taken_ids(r, &walk.order, groups, &walk.group_names);
    let out = number_pass::assign_ids(r, &walk.order, &owner, &taken);
    r.path_units(walk.terms);
    let ambiguous = ambiguous_stamps(r, &walk.order)?;
    Ok(Pass1 { numbers: out, names: walk.by_name, flipped: walk.flipped, own: walk.own, sides, placed: walk.placed, ambiguous, seen: walk.seen })
}

/// Reads the shapes of a page (or of a master page): pass 1 numbers them, pass 2 builds the modelled ones in document order and keeps the
/// rest, a group's members inside the group, and the top-level ones are put in drawing order by `draw:z-index`.
pub(crate) fn read_page<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    page: &'t El,
    pcx: &mut PageCx,
    source: PageSource,
) -> Result<PageShapesRead, OdgError> {
    let pass = number(r, cx, names, page, &mut pcx.groups)?;
    pcx.ambiguous.clone_from(&pass.ambiguous);
    let ids = page_read::connector_ids(&pass);
    let sides = page_read::group_sides(&pass);
    let onto = page_read::resolve_onto(r, &pass);
    let mut sc = Scope {
        numbers: &pass.numbers,
        ids,
        index: PageShapes::new(source).with_sides(sides),
        connects: Vec::new(),
        glued: Vec::new(),
        modelled: None,
        depth: 0,
        group_ordinal: None,
        onto,
    };
    let Level { shapes, passthrough, .. } = read_level(r, names, cx, page, pcx, &mut sc, true)?;
    page_read::finish_glue(r, &mut sc)?;
    // By `draw:z-index` where present, a shape without one at its document position, document order breaking ties.
    let sorted = page_read::sort_shapes(shapes);
    r.report.stats.max_shapes_in_a_page = r.report.stats.max_shapes_in_a_page.max(pass.numbers.len());
    r.path_units(pcx.budget.spent);
    pcx.budget.spent = 0;
    let annotations = std::mem::take(&mut pcx.annotations);
    let mut index = sc.index;
    index.set_comments(annotations.taken.iter().map(|(place, _)| *place).collect(), annotations.seen);
    Ok(PageShapesRead { shapes: sorted, passthrough, index, connects: sc.connects, annotations })
}

/// The children of a page or of a group: each shape element read (or kept unmodelled), the other children kept in the passthrough.
fn read_level<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    parent: &'t El,
    pcx: &mut PageCx,
    sc: &mut Scope<'_, 't>,
    is_page: bool,
) -> Result<Level, OdgError> {
    let mut input = level_read::LevelIn { names, cx, pcx, sc, is_page };
    let mut out = level_read::LevelOut { shapes: Vec::new(), passthrough: Passthrough::new(), face: None, layer_sets: 0, kept_shapes: Vec::new() };
    level_read::read_children(r, parent, &mut input, &mut out)?;
    level_read::warn_moved(r, &out);
    Ok(Level { shapes: out.shapes, passthrough: out.passthrough, face: out.face })
}

/// Notes in the index an element kept unmodelled, and every numbered shape inside it, in document order; each is a kept shape, and each
/// one inside it is counted by its kind as well (the element itself was counted when it was kept): a group's members, a hyperlink's
/// shape.
fn note_kept(r: &mut Reader, el: &El, numbers: &HashMap<usize, Numbered>, index: &mut PageShapes) {
    let mut stack = vec![el];
    while let Some(here) = stack.pop() {
        if let Some(n) = numbers.get(&(here as *const El as usize)) {
            index.note(n.ordinal, n.id, false);
            r.report.stats.kept_shapes = r.report.stats.kept_shapes.saturating_add(1);
            if !std::ptr::eq(here, el) {
                r.keep(match n.kind {
                    Kindof::Kept(word) | Kindof::Object(word) => word,
                    Kindof::Group => "group",
                    Kindof::Custom => "custom_shape",
                    Kindof::Connector => "connector",
                    _ => "nested_shape",
                });
            }
        }
        let mut kids: Vec<&El> = here.elements().collect();
        kids.reverse();
        stack.extend(kids);
    }
}

/// Keeps `el` whole in `passthrough`, after `after` modelled shapes, its items taken from the total first: the markup's, and its place in the list
/// ([`crate::read::cost::KEPT_SLOT`]).
fn keep_element(r: &mut Reader, names: &Names<'_>, passthrough: &mut Passthrough, after: usize, el: &El) -> Result<(), OdgError> {
    r.take_items(element_cost(el).saturating_add(cost::KEPT_SLOT))?;
    passthrough.push(u32::try_from(after).unwrap_or(u32::MAX), RawNode::Element(raw_element_in(r, names, el)?));
    Ok(())
}

/// The items an element costs a document that keeps it: itself, each attribute and each node in it, walked with a stack of its own.
pub(in crate::read) fn element_cost(el: &El) -> usize {
    // Measured (`limits.rs`): a kept element is about three items with its node and name, an attribute two with its pair of strings, and a
    // text node two; each string's bytes besides.
    const ELEMENT: usize = 3;
    const PAIR: usize = 2;
    const NODE: usize = 2;
    let mut items = 0usize;
    let mut bytes = 0usize;
    let mut stack = vec![el];
    while let Some(here) = stack.pop() {
        items = items.saturating_add(ELEMENT).saturating_add(here.attrs.len().saturating_mul(PAIR));
        bytes = bytes.saturating_add(here.name.len());
        for (k, v) in &here.attrs {
            bytes = bytes.saturating_add(k.len()).saturating_add(v.len());
        }
        for node in &here.children {
            match node {
                Node::El(child) => stack.push(child),
                Node::Text(t) | Node::CData(t) | Node::Comment(t) => {
                    items = items.saturating_add(NODE);
                    bytes = bytes.saturating_add(t.len());
                }
                Node::Pi { target, data } => {
                    items = items.saturating_add(NODE);
                    bytes = bytes.saturating_add(target.len()).saturating_add(data.len());
                }
            }
        }
    }
    items.saturating_add(cost::text(bytes).div_ceil(crate::read::ITEM_BYTES))
}

/// [`raw_element`] for markup read inside the pages, **with the declarations its prefixes need** that the model does not hold: a prefix an element of the page, a shape or
/// a paragraph above it declares on its own start tag is bound where the markup was read and in no place the model writes it ([`Names::local_binding`]), so the element declares the
/// prefix itself, as XML Namespaces 1.0 lets it, and is written whole wherever it goes. Charged before the declarations are made.
pub(in crate::read) fn raw_element_in(r: &mut Reader, names: &Names<'_>, el: &El) -> Result<RawElement, OdgError> {
    let mut made = raw_element(el);
    bind_locals(r, names, &mut made)?;
    Ok(made)
}

/// The declarations `made` (an element and everything in it, as kept) needs, one for each prefix it uses and does not declare that a declaration the model does not hold binds
/// ([`Names::local_binding`]), as the pairs `xmlns:p` and the URI (`xmlns` for the default namespace), in the order of the prefixes. A declaration XML Namespaces does not allow is
/// not one: such markup is refused in words where it is written. `None` for markup whose names are no qualified names (the same).
fn local_declarations(names: &Names<'_>, made: &RawElement) -> Vec<(String, String)> {
    if !names.has_locals() {
        return Vec::new();
    }
    let Some(free) = crate::write::markup::kept::free_prefixes(made) else { return Vec::new() };
    free.prefixes
        .iter()
        .filter_map(|prefix| {
            let uri = names.local_binding(prefix)?;
            crate::write::markup::kept::declaration_ok(prefix, uri)
                .then(|| (if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") }, uri.to_owned()))
        })
        .collect()
}

/// Puts the declarations `made` needs on its start tag, before its own attributes ([`local_declarations`]), charged first: each is two items and its bytes.
pub(in crate::read) fn bind_locals(r: &mut Reader, names: &Names<'_>, made: &mut RawElement) -> Result<(), OdgError> {
    let declared = local_declarations(names, made);
    if declared.is_empty() {
        return Ok(());
    }
    take_declarations(r, &declared)?;
    let own: Vec<(&str, &str)> = made.attrs.iter().collect();
    made.attrs = RawAttrs::from_pairs(declared.iter().map(|(k, v)| (k.as_str(), v.as_str())).chain(own));
    Ok(())
}

/// Takes the items the declarations `declared` cost the document, before they are stored.
fn take_declarations(r: &mut Reader, declared: &[(String, String)]) -> Result<(), OdgError> {
    let bytes = declared.iter().fold(0usize, |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()));
    r.take_items(declared.len().saturating_mul(2))?;
    r.take_bytes(bytes)
}

/// Whether the reader reads `text` as a `draw:transform`: the question the save asks of what it wrote (the check of the bytes made).
pub(crate) fn transform_reads(text: &str) -> bool {
    read_transform(text, &mut 0).is_some()
}

/// `parse_transform` without the reader's counts: it adds the terms it looked at, the one past the most included, to `terms`.
fn read_transform(text: &str, terms: &mut usize) -> Option<Transform> {
    let mut map = Affine::IDENTITY;
    let mut translate_unit = None;
    let mut sheared = false;
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        if rest.is_empty() {
            break;
        }
        *terms += 1;
        if *terms > MOST_TERMS {
            return None;
        }
        let name_end = rest.find(|c: char| !c.is_ascii_alphabetic())?;
        let (name, after) = rest.split_at(name_end);
        let after = after.trim_start().strip_prefix('(')?;
        let close = after.find(')')?;
        let (inside, tail) = after.split_at(close);
        rest = tail.get(1..)?;
        let args: Vec<&str> = inside.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|s| !s.is_empty()).collect();
        let num = |at: usize| args.get(at).and_then(|a| units::number_any(a));
        // A coordinate of a translation: a length, or a plain number in hundredths of a millimetre, as LibreOffice reads one (`units::translation`).
        let len = |at: usize| args.get(at).and_then(|a| units::translation(a));
        let term = match (name, args.len()) {
            ("rotate", 1) => {
                let a = num(0)?;
                let (s, c) = a.sin_cos();
                Affine { a: c, b: -s, c: s, d: c, e: 0.0, f: 0.0 }
            }
            ("translate", 1 | 2) => {
                let (tx, unit) = len(0)?;
                let ty = if args.len() == 2 { len(1)?.0 } else { 0.0 };
                translate_unit = unit.or(translate_unit);
                Affine { e: tx, f: ty, ..Affine::IDENTITY }
            }
            ("scale", 1 | 2) => {
                let sx = num(0)?;
                let sy = if args.len() == 2 { num(1)? } else { sx };
                Affine { a: sx, d: sy, ..Affine::IDENTITY }
            }
            ("skewX" | "skewY", 1) => {
                num(0)?;
                sheared = true;
                Affine::IDENTITY
            }
            ("matrix", 6) => {
                let ((e, unit), (f, _)) = (len(4)?, len(5)?);
                translate_unit = unit.or(translate_unit);
                Affine { a: num(0)?, b: num(1)?, c: num(2)?, d: num(3)?, e, f }
            }
            _ => return None,
        };
        map = map.then(&term);
    }
    let finite = [map.a, map.b, map.c, map.d, map.e, map.f].iter().all(|n| n.is_finite());
    finite.then_some(Transform { map, translate_unit, sheared })
}

/// The frame (`x`, `y`, `w`, `h`, inches) under `transform`.
fn frame_of(x: f64, y: f64, w: f64, h: f64, transform: Option<&Transform>) -> (Frame, bool) {
    let map = transform.map_or(Affine::IDENTITY, |t| t.map);
    let (a, b, c, d) = (map.a, map.b, map.c, map.d);
    let col1 = a.hypot(b);
    let col2 = c.hypot(d);
    let det = a * d - b * c;
    let sheared = col1 > 0.0 && col2 > 0.0 && (a * c + b * d).abs() > 1e-9 * col1 * col2;
    let angle = if col1 > 0.0 { (-b).atan2(a) } else { 0.0 };
    let height_scale = if sheared && col1 > 0.0 { det.abs() / col1 } else { col2 };
    let pin = map.apply(x + w / 2.0, y + h / 2.0);
    let frame = Frame { width: col1 * w, height: height_scale * h, pin, angle: if angle == 0.0 { 0.0 } else { angle }, flip_y: det < 0.0 };
    (frame, sheared || transform.is_some_and(|t| t.sheared))
}

/// The frame of `x`, `y`, `w` and `h` (inches) under the `draw:transform` text `transform`, as the reader reads it; `None` for a list it cannot read.
pub(crate) fn frame_read(x: f64, y: f64, w: f64, h: f64, transform: Option<&str>) -> Option<FrameRead> {
    let transform = match transform {
        Some(text) => Some(read_transform(text, &mut 0)?),
        None => None,
    };
    let (frame, sheared) = frame_of(x, y, w.max(0.0), h.max(0.0), transform.as_ref());
    Some(FrameRead { size: (frame.width, frame.height), centre: frame.pin, angle: frame.angle, flipped: frame.flip_y, sheared })
}

/// The map of a `draw:transform` text as the reader reads it (the identity for none); `None` for a list it cannot read.
pub(crate) fn transform_map(transform: Option<&str>) -> Option<Affine> {
    match transform {
        Some(text) => Some(read_transform(text, &mut 0)?.map),
        None => Some(Affine::IDENTITY),
    }
}

/// A row of a section keyed by `IX`.
pub(in crate::read) fn row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// What pass 1 saw of the connector `el` (at `key`): where its ends are in the file, and the shapes they name ([`super::onto`]). A connector with a `draw:transform`, with ends that are no
/// lengths or with `draw:glue-point` elements of its own is not plain: no end is glued to it as to a line, and none of its ends is.
fn connector_seen<'t>(names: &mut Names<'t>, el: &'t El, key: usize, attrs: &Attrs<'t>) -> super::onto::Seen<'t> {
    let length = |local: &str| attrs.peek(Ns::Svg, local).and_then(units::length).map(|l| l.inches);
    let ends = [(length("x1"), length("y1")), (length("x2"), length("y2"))];
    let mut plain = attrs.peek(Ns::Draw, "transform").is_none() && ends.iter().all(|(x, y)| x.is_some() && y.is_some());
    if plain {
        for child in el.elements() {
            let mark = names.enter(child);
            let is = names.is(child, Ns::Draw, "glue-point");
            names.leave(mark);
            if is {
                plain = false;
                break;
            }
        }
    }
    let at = |(x, y): (Option<f64>, Option<f64>)| (x.unwrap_or(0.0), y.unwrap_or(0.0));
    super::onto::Seen {
        key,
        ends: [at(ends[0]), at(ends[1])],
        names: [attrs.peek(Ns::Draw, "start-shape").filter(|n| !n.is_empty()), attrs.peek(Ns::Draw, "end-shape").filter(|n| !n.is_empty())],
        plain,
    }
}

/// The `Geometry` sections of `specs`, `IX` from 0, rows from 1.
fn geometry_sections(r: &mut Reader, specs: Vec<geometry::Section>, w: f64, h: f64, sheet: &mut Sheet) -> Result<(), OdgError> {
    if specs.len() > diacraft_doc::MAX_SECTIONS_PER_SHEET.saturating_sub(4) {
        return Err(OdgError::TooComplex { what: "subpaths in one shape", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
    }
    for (n, spec) in specs.into_iter().enumerate() {
        if spec.rows.len() > diacraft_doc::MAX_ROWS_PER_SECTION {
            return Err(OdgError::TooComplex { what: "rows in one subpath", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
        }
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        if spec.no_fill {
            section.cells.insert(CellName::new("NoFill"), cells::plain(1.0));
        }
        let rows = spec.rows.len().saturating_mul(cost::ROW);
        r.take_items(cost::SECTION + if spec.no_fill { cost::SECTION_CELLS } else { 0 } + rows)?;
        for (i, spec_row) in spec.rows.iter().enumerate() {
            let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
            let p = cells::plain;
            let made = match *spec_row {
                geometry::Row::RelMoveTo(x, y) => row(ix, Some("RelMoveTo"), vec![("X", p(x)), ("Y", p(y))]),
                geometry::Row::RelLineTo(x, y) => row(ix, Some("RelLineTo"), vec![("X", p(x)), ("Y", p(y))]),
                geometry::Row::RelCubBezTo { x, y, a, b, c, d } => {
                    row(ix, Some("RelCubBezTo"), vec![("X", p(x)), ("Y", p(y)), ("A", p(a)), ("B", p(b)), ("C", p(c)), ("D", p(d))])
                }
                geometry::Row::RelQuadBezTo { x, y, a, b } => row(ix, Some("RelQuadBezTo"), vec![("X", p(x)), ("Y", p(y)), ("A", p(a)), ("B", p(b))]),
                geometry::Row::RelEllipticalArcTo { x, y, a, b, axes } => {
                    let (c, d) = arc_axes(&mut r.forms, axes, w, h);
                    row(ix, Some("RelEllipticalArcTo"), vec![("X", p(x)), ("Y", p(y)), ("A", p(a)), ("B", p(b)), ("C", c), ("D", d)])
                }
            };
            r.take_cells(made.cells.len())?;
            section.rows.push(made);
        }
        sheet.sections.push(Arc::new(section));
    }
    Ok(())
}

/// The rectangle geometry, one section shared by every rectangle (its rows are values, the same whatever the frame).
fn rectangle(r: &mut Reader, cx: &mut Cx<'_>, sheet: &mut Sheet) -> Result<(), OdgError> {
    if let Some(section) = &cx.shared.rectangle {
        r.take_items(1)?;
        sheet.sections.push(Arc::clone(section));
        return Ok(());
    }
    let mut built = Sheet::default();
    geometry_sections(r, geometry::rectangle(), 1.0, 1.0, &mut built)?;
    if let Some(section) = built.sections.into_iter().next() {
        cx.shared.rectangle = Some(Arc::clone(&section));
        sheet.sections.push(section);
    }
    Ok(())
}

/// The `C` and `D` of an arc row, at the frame's size `w` by `h`.
fn arc_axes(forms: &mut Forms, axes: ArcAxes, w: f64, h: f64) -> (Cell, Cell) {
    match axes {
        ArcAxes::Values { d } => (cells::plain(0.0), cells::plain(d)),
        ArcAxes::Upright { k } => {
            let ratio = if h != 0.0 { k * w / h } else { 0.0 };
            (cells::plain(0.0), forms.cell(&format!("{}*Width/Height", cells::number(k).text()), ratio, None))
        }
        ArcAxes::Turned { c0, d0 } => {
            let n = |v: f64| cells::number(v).text().to_owned();
            let args = format!("{},{},{},{},Width,Height", n(c0), n(d0), n(w), n(h));
            (forms.cell(&format!("_ELLIPSE_THETA({args})"), c0, None), forms.cell(&format!("_ELLIPSE_ECC({args},C)"), d0, None))
        }
    }
}

/// Capture native bounds and ends before the carried cells are applied. A segment drawn as an outline has no native end coordinates.
fn member_positions(
    r: &mut Reader,
    sc: &Scope<'_, '_>,
    style: &styling::styles::OdfStyle,
    tier2: &crate::ext::payload::Tier2,
    (id, ordinal): (u32, u32),
    bounds: Bounds,
    line: Option<connectors::Line>,
) -> Result<Option<Box<MemberPositions>>, OdgError> {
    if sc.depth == 0 || style.dia.id != Some(id) || (line.is_none() && crate::ext::tier3::carries_segment(tier2)) {
        return Ok(None);
    }
    let written = tier2.member_positions.as_deref().and_then(Positions::parse);
    let room_on_style = tier2.member_positions.is_some() || style.dia.tier2.len() < crate::ext::payload::MOST_ATTRIBUTES;
    let measured = room_on_style
        && r.member_outputs.as_ref().is_some_and(|(wanted, _)| {
            wanted.contains(&(sc.index.source, ordinal)) || sc.group_ordinal.is_some_and(|g| wanted.contains(&(sc.index.source, g)))
        });
    if written.is_none() && !measured {
        return Ok(None);
    }
    r.take_items(AXES.len())?;
    let centre = (bounds.x0 * 0.5 + bounds.x1 * 0.5, bounds.y0 * 0.5 + bounds.y1 * 0.5);
    let page = Positions::native(centre, line.map(|l| [l.begin, l.end]), &tier2.cells);
    if !page.any() {
        return Ok(None);
    }
    r.take_model_bytes(cost::held(size_of::<MemberPositions>()))?;
    let pins = ["PinX", "PinY"].map(|axis| (line.is_none() && written.is_some()).then(|| tier2.cells.get(axis).map(|c| c.formula.clone())).flatten());
    let carried = Positions(AXES.map(|axis| {
        tier2.cells.get(axis).filter(|_| crate::ext::member_positions::controlled(&tier2.cells, axis)).and_then(|c| c.value.as_ref()?.number())
    }));
    Ok(Some(Box::new(MemberPositions {
        page,
        centre,
        ends: line.map(|l| [l.begin, l.end]),
        written,
        carried,
        measured,
        style_file: style.file,
        pins,
    })))
}

/// Whether a style's `diacraft:glue="own"` says anything of a shape of this kind: a custom shape, whose geometry lists its points, and a line, whose `draw:glue-point` elements are
/// its points.
fn lists_own_glue(kind: Kindof) -> bool {
    matches!(kind, Kindof::Custom | Kindof::Line)
}

/// The word a child kept in a shape's passthrough is counted under.
fn kept_word<'t>(names: &Names<'t>, child: &'t El, frame: bool) -> &'static str {
    match names.element(child) {
        (Ns::Svg, "title" | "desc") => "title",
        (Ns::Draw, "glue-point") => "glue_point",
        (Ns::Office, "event-listeners") => "event_listeners",
        (Ns::Draw, "image-map") => "image_map",
        (Ns::Draw, "enhanced-geometry") => "enhanced_geometry",
        (Ns::Draw, "image") if frame => "frame_image",
        (Ns::Draw, "text-box") if frame => "frame_text_box",
        _ => "shape_child",
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/shapes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/read/elements/shapes/kani_proofs.rs"]
mod kani_proofs;
