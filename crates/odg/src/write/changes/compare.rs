//! What the model changed since it was read: the model as it is against the model the file reads as (the baseline), page by page and shape by shape,
//! without a byte of the file ([`compare`]; the design's "Source trees and baseline").
//!
//! **The two models are matched by the element each shape came from, not by `ID`** ([`compare`]). A shape the index does not know is new, and a shape
//! of the baseline that no shape of the model matches is deleted. For each pair the cells but the pose are compared
//! ([`crate::write::elements::own::shape_change`]), then the pose, worked out on the page through every group around the shape, then a connector's
//! route (`Geometry` section 0); the page's fields and connections and the document's other parts too. A shape no cell around it changed costs one
//! comparison and no arithmetic. The shapes of a level are compared in the model's order, which is drawing order: the same shapes in another order is
//! a reorder.
mod args;
mod classify_shape;
mod connects_from;
mod diff;
mod document;
mod fills;
mod flip;
mod glue;
mod page_compare;
mod page_diff;
mod unkept;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Connect, Document, Page, Shape, ShapeList, ShapeType, Sheet};
use diacraft_sort::SharedSort as _;

use crate::ext::payload::Glue;
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::values::units::LenUnit;
use crate::write::elements::own::{self, Frame, PageTurn, Pose};
use crate::write::splice::shapes::route::{self, Route};
use crate::write::styling::stylemap::{CellVal, PAGE_CELLS, PageEdit, StyleEdit};
use crate::write::{WriteError, WriteWork, elements, model, paragraphs, splice, styling};
use crate::{read::Affine, write::elements::geometry};
use args::ComparePage;
pub(crate) use diff::Diff;
pub(crate) use fills::Fills;
pub(crate) use flip::Flip;
pub(crate) use page_diff::PageDiff;

/// The words of the refusal of such a turn.
pub(crate) const WORDS_TURNED_GLUE: &str = "a turn of a shape of the file whose connectors are glued to a glue point that LibreOffice places on the box the shape takes up on the page (a glue point the file gives as a draw:glue-point, or a standard one of a polygon, a polyline or a path): it would put the point elsewhere once the shape is turned";

/// The words of the refusal of a flat drawing's group that something names when the save cannot leave its number as it is: a flat document has no document file, which is where a group's `ID` is kept.
const WORDS_FLAT_GROUP_ID: &str = "a formula or a connection names a group of a flat drawing whose number the save would move (a flat document has no document file to keep a group's ID in; a package keeps it)";

/// The cells of a connector's two ends, the begin's first: the cells the glue of an end feeds (`own::END_CELLS`, by end).
const END_PAIRS: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The words of the refusal of a change of a group's frame cells that is neither a move nor a resize.
pub(crate) const WORDS_GROUP_PIN: &str = "a change of a group's pin that is neither a move nor a resize (the place of its pin in its box set as a number, or a formula on one of its frame cells): a group's frame is the box of its members, which the file holds in the members' places and has no place for a pin of another place";

/// The words of the refusal of a change to a group's name or its master link.
pub(crate) const WORDS_GROUP_NAME: &str = "a change to a group's name or master link (the name is the key DiaCraft's document file finds the group's data by, and a group's element has no style to carry a link)";

/// The words of the refusal of a formula set on the end of a connector whose glue is as it was.
pub(crate) const WORDS_END_FORMULA: &str = "a formula or another attribute set on the end of a connector whose glue is as it was (the ends of a connector are rebuilt from its glue; a formula of their own is not written yet)";

/// What changed of a shape's frame.
#[derive(Clone, Debug)]
pub(crate) enum FrameChange {
    None,
    /// The frame moved by this much (inches, y up), the same size and turn.
    Translate {
        dx: f64,
        dy: f64,
    },
    /// The size, the turn or the flips changed: the pose now, and the turn the file's `rotate` holds (the model's, and minus it beside one mirror of the geometry).
    Reshape {
        pose: Pose,
        angle: f64,
    },
    /// The ends of a segment, on the page, inches, y up.
    Ends([(f64, f64); 2]),
}

/// An end of a connector of the file glued to one of the four standard points of a shape whose flips changed, or of a group whose side ids changed: its glue id is written again (the ids
/// beside exactly one flip, and the ids of a group's sides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Renumber {
    /// The ordinal of the connector's element, and which end.
    pub ord: u32,
    pub start: bool,
    /// The ordinal of the element it is glued to, and the row of the point.
    pub target: u32,
    pub row: u32,
    /// The id the end is named by now, when the group it is glued to is numbered by the sides its rows are on and the file numbered it another way (or the other way round): written as it is.
    /// `None` for an end whose id follows from the flips of its shape.
    pub id: Option<u32>,
}

/// A change of a shape that remains.
#[derive(Debug)]
pub(crate) struct ShapeDiff {
    pub ord: u32,
    /// The `ID` the shape has in the model as it is.
    pub id: u32,
    /// The shape is a segment (the baseline has its ends).
    pub one_d: bool,
    /// The shape is a connector (the baseline has its route cells).
    pub connector: bool,
    pub group: bool,
    pub frame: FrameChange,
    pub route: Option<Route>,
    /// The corners of the route the file holds, when `route` is a route the save does not write (a hop: `Route::Unreadable`): the index the save gives keeps them, so
    /// that the next save compares the model's route with the file's.
    pub file_route: Option<Vec<(f64, f64)>>,
    /// The style cells that changed, when the shape was restyled.
    pub style: Option<StyleEdit>,
    /// The paragraphs that changed, when the shape's text was edited.
    pub text: Option<paragraphs::text::TextEdit>,
    /// The outline, when it was edited: the sheet it is written from, and the modifiers a handle changed.
    pub geo: Option<own::GeoEdit>,
    /// The title and the description, when one changed: the elements `svg:title` and `svg:desc` to write.
    pub alt: Option<splice::shapes::alt::AltEdit>,
    /// What DiaCraft's extension carries of the shape and what this change does to it: present for every changed shape, since a change of the pose,
    /// the text or the names is also a change of the tier 2 that holds the old one.
    pub tier2: Option<own::Tier2Edit>,
    /// A shape of the file the model turned, to whose glue points connectors of the model are glued: which kinds of point ([`TurnedGlue`]). `None` for a
    /// shape whose turn is the file's, or that nothing is glued to.
    pub turned_glue: Option<TurnedGlue>,
    /// The `draw:layer` to write on the shape of the file: the layer the save declares that the model put the shape on. `None` keeps the
    /// layer the file named, its list riding in DiaCraft's data.
    pub layer: Option<String>,
    /// The shape's own sheet in the model, and the map of the groups around it to the page: a segment the file holds as a polyline or a path is written from them.
    pub sheet: std::sync::Arc<diacraft_doc::Sheet>,
    pub outer: Affine,
    /// The connection points the model now has, when they are other than the file's: the glue points the save writes into the shape's element so that another program has a point to
    /// attach a connector to.
    pub glue_rows: Option<PointsEdit>,
    /// What the save says of the shape's flips ([`Flip`]): `None` for a shape whose frame is not written again.
    pub flip: Option<Flip>,
    /// What the save does to the shape's ODF extrusion: its bevel and 3-D turn changed.
    pub extrusion: Option<splice::shapes::extrude::ExtrusionEdit>,
    /// The cells the shape shows an extrusion by, and showed when the file was read or saved: its own sheet, or what its theme, master or style sheet give it ([`crate::write::WriteOptions::shown_effects`]).
    pub shown: std::sync::Arc<Sheet>,
    pub shown_before: std::sync::Arc<Sheet>,
    /// The shape takes some of the extrusion it shows from its theme, master or style sheet, now: its data then holds a record of it.
    pub inherited: bool,
}

/// What the model did to the connection points of a shape of the file: the rows as glue points, as the model has them now, and as the file has them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PointsEdit {
    pub now: Vec<geometry::GluePoint>,
    pub was: Vec<geometry::GluePoint>,
    /// The shape's size, turn and mirrors in the model, with the box of a plain frame: where its glue point elements are written, in the page's axes for a shape that is turned or mirrored,
    /// as LibreOffice places them ([`crate::write::elements::geometry::GlueFrame`]). The box is the one of a custom shape or a rectangle; the writer of the elements judges the shape's own.
    /// `None` for a shape whose width or height is no length above 0: no element is written for it.
    pub frame: Option<geometry::GlueFrame>,
    /// **The shape is turned or flipped other than the file has it**: a `draw:glue-point` element of the file is in the page's axes, so it is the row it made only in the turn and
    /// the flips the shape was read with, and a turn made since leaves it where it was, to be read back as another place than the row's. No element is then kept: each row past the geometry's
    /// own points is written its own, for the shape's frame as it is.
    pub moved: bool,
}

/// How a shape stood when its file was read: its turn and flips on the page and its size. What [`rows_ride`] judges the pose it has now against.
#[derive(Clone, Copy, Debug)]
pub(in crate::write) struct PoseWas {
    pub angle: f64,
    pub flip: (bool, bool),
    pub size: (f64, f64),
}

/// The glue points of a turned shape of the file that connectors are glued to: LibreOffice places a `draw:glue-point` in the page's axes, from the box the shape
/// takes up on the page (`read::connectors::Place`), and the standard points of a polygon, a polyline or a path on the box of its outline, so a turn the file does not
/// say moves them elsewhere than the model's rows, which turn with the shape. The save refuses such a turn in words (`plan::apply_shape`). The writer has the inverse of that placement now
/// ([`crate::write::elements::geometry::GlueFrame`]) and writes the elements of the rows it adds at the shape's turn; but a turn made in the session leaves the elements the file held where
/// the file had them, in the page's axes of the turn it had, so the refusal stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TurnedGlue {
    /// A connector is glued to a row a `draw:glue-point` of the file made (a row with a held glue point).
    pub elements: bool,
    /// A connector is glued to one of the four standard rows.
    pub standard: bool,
    /// A connector is glued to a standard row of a polygon, a polyline or a path that the file turned off the page's axes: the row is on the box the turned outline took
    /// up on the page, not on the shape's frame, where LibreOffice puts the standard points of the custom shape a flip writes it as.
    pub outline_turned: bool,
}

/// How a save names a standard point of a polygon, a polyline or a path, once the shape's turn or flips are not those its file had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum NamedPoint {
    /// On the outline's own element: LibreOffice puts the point on the box the turned outline takes up on the page.
    Outline,
    /// A standard point of the custom shape a flip writes: LibreOffice puts it at a side middle of the frame, where the row is not when the file turned the outline off the quarter turns.
    FrameSide { turned_outline: bool },
    /// A glue point of the custom shape's own: LibreOffice puts it where the row is while that is inside the box the turned frame takes up on the page, and moves it to that box otherwise
    /// (measured with LibreOffice 26.8.3.1: 24 connector ends, each within 0.002 cm of this).
    Listed { inside: bool },
}

/// What an end of a connector is glued to: the shape's `ID` in the model as it is, and the part of it, **as `ToPart` says it** (3 for the whole shape, 100 and the row for a connection
/// point).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueTo {
    pub target: u32,
    pub part: u32,
    /// The element the shape is: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
    pub at: Joined,
}

/// One end of a connector of the file that the model glues otherwise than the file does: glued to another shape or point, glued anew, or taken off its shape. The
/// glue of a connector the model made is not one: it is written with the connector ([`PageDiff::new_connects`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueEdit {
    /// The ordinal of the connector's element.
    pub ord: u32,
    /// The begin of the connector (`true`) or its end.
    pub start: bool,
    /// What the end is glued to now: `None` for a free end.
    pub to: Option<GlueTo>,
}

/// A level whose shapes are in another order than they were: the parent's ordinal (0 for the page) and the shapes' ordinals, those the model
/// still has, in the order the baseline had them and in the order the model has.
#[derive(Debug)]
pub(crate) struct Level {
    pub parent: u32,
    pub was: Vec<u32>,
    pub now: Vec<u32>,
}

/// What a save does to the figure a group of the file draws itself: the element is written again from the model when the group, a group round it or the
/// page changed, written anew for a group of the file that has none (one that gains a figure, or whose figure's element is gone while its entry still carries the rows), and taken out when the group draws none now.
#[derive(Clone, Debug)]
pub(crate) struct FaceEdit {
    /// The ordinal of the group's element.
    pub group: u32,
    /// The ordinal of the figure's element in the file, when it has one.
    pub file: Option<u32>,
    /// The figure as the model has it; `None` takes the element out.
    pub now: Option<FaceNow>,
}

/// A face of a group as the model has it ([`FaceEdit::now`]).
#[derive(Clone, Debug)]
pub(crate) struct FaceNow {
    /// The group as the model has it (its layer, its own text and sheet), and the figure the caller resolved for it ([`crate::write::WriteOptions::group_figures`]), when it did.
    pub group: std::sync::Arc<diacraft_doc::Shape>,
    pub figure: Option<std::sync::Arc<diacraft_doc::Shape>>,
    /// The map of the groups round the group to the page, and the turn and flips of that frame on the page.
    pub outer: Affine,
    pub outer_turn: PageTurn,
    pub face: elements::groups::Face,
}

/// What a new shape follows in the model's top level: nothing, a shape of the file by its ordinal, or an earlier new shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    First,
    Ord(u32),
    New(usize),
}

/// A shape the model has and the file lacks, and what it follows.
#[derive(Clone, Debug)]
pub(crate) struct NewShape {
    pub shape: std::sync::Arc<Shape>,
    /// What it follows in the top level. A member of a new group follows nothing: it is written inside the group's element, in the group's order.
    pub after: Anchor,
    /// The new group this shape is a member of, by its place in the list of new shapes: the group is written with its members inside it.
    pub parent: Option<usize>,
    /// The group of the file this shape is put into, by the ordinal of its element: `None` for a shape of the page's top level or of a new group.
    pub in_group: Option<u32>,
    /// The map from the shape's own frame to the page's: the identity for a shape of the top level, and the groups' around it for a member of a new group.
    pub outer: Affine,
    /// The turn and flips of that frame on the page: what a member's markup is worked out from, which the map's determinant alone cannot say.
    pub outer_turn: PageTurn,
    /// Where the shape is in the model: its page and its place among the shapes of the page and the members of the groups around it (the alt text it takes from its master
    /// is read from there).
    pub at: diacraft_doc::ShapeRef,
}

/// Where a shape still to put is.
#[derive(Clone, Copy)]
enum Place {
    /// On the page's top level, a shape the file lacks.
    Top,
    /// A member of the new group at this place in the list of new shapes.
    Member(usize),
    /// In the group of the file whose element is numbered so, a shape the file lacks.
    InFile(u32),
    /// A shape of the file, whose element is numbered so, looked through for new shapes it holds: it is no new shape.
    Held(u32),
}

/// A shape still to put: the shape, where it is, what it follows, the map of the groups around it (and its turn and flips on the page) and where it is in the model.
struct ToPut<'a> {
    shape: &'a std::sync::Arc<Shape>,
    place: Place,
    after: Anchor,
    /// `None` below a group of the file whose frame is not numbers: a new shape there cannot be placed.
    outer: Option<(Affine, PageTurn)>,
    at: diacraft_doc::ShapeRef,
}

/// The list a shape of the model is in: the page, the group of the file whose element has this ordinal, or a group the save writes anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::write) enum Home {
    Page,
    File(u32),
    New,
}

/// A shape of one of the two models, with where it is.
struct Node<'a> {
    shape: &'a Shape,
    ord: u32,
    id: u32,
    /// The index in the list of nodes of the shape's group, when it has one that is a node (a group the save writes anew is none).
    parent: Option<usize>,
    home: Home,
    /// The map to the page of the group that holds it (the identity for a top-level shape), with the turn and flips of that map and of the shape's own on the page.
    outer: Affine,
    outer_turn: PageTurn,
    own_turn: Option<PageTurn>,
}

/// The change of one shape that remains, or `None` when it is the same to a save.
struct Pair<'a> {
    base: &'a Node<'a>,
    doc: &'a Node<'a>,
    /// Where a shape's fill pattern is looked for when its own sheet holds none.
    fills: &'a Fills<'a>,
    /// A cell of the pose of a group around the shape changed, or a cell of its own pose did: the pose must be worked out.
    pose_may_differ: bool,
    /// How much the page's height grew (inches): the y of every shape on it is written against another height.
    dh: f64,
    /// The baseline shape's own style carries tier 2 in the file: what the extension holds follows an edit of the shape.
    in_file: bool,
    /// The baseline shape was read as a copy of another (its style carries an `ID` an earlier shape carries): it holds none of the data its style carries.
    copy: bool,
    /// What the model did to the glue of this connector's two ends, the begin first: `None` for an end whose glue is as the file has it, `Some(None)` for one taken off its shape and
    /// `Some(Some(to))` for one glued to `to` now. The formulas of the end cells of such an end changed with it, and the connections say so.
    glue: [Option<Option<GlueTo>>; 2],
    /// What the model glues the ends of this shape to, for a 1-D shape with data in the file or with an end glued anew to a shape the model made (`own::Tier2Edit::glue_now`).
    glue_now: Option<Vec<Glue>>,
    /// The shapes the model made that have two ends, which an end of a connector of the file may be glued to as to a connector.
    new_one_d: &'a HashSet<u32>,
    /// The tier-2 items of the baseline shape that tier 3 found stale when the file was read (`PageShapes::stale`).
    stale: &'a [crate::ext::fingerprint::Key],
    /// The native outputs of the baseline shape's markup that its tier-2 items rest on, as the file had them (`PageShapes::natives`).
    natives: Option<crate::ext::tier3::Natives>,
    /// The index the caller holds for the page: which routes a save kept ([`PageShapes::kept_route`]).
    held: &'a PageShapes,
    /// The shape is given its `ID` by this save (`PageDiff::stamped`): its style carries it, whatever else the save does to it.
    stamp: bool,
    /// The shape, or a group around it, is moved into or out of a group by this save.
    moved: bool,
    /// The save may have measured the shape's cells again without moving it: it is `moved`, or the page is regrouped and a group around it was fitted again. A page pose within the rounding
    /// of that is the file's ([`pose_rounded`]).
    remeasured: bool,
    /// The page of the model the shape is on, and where its shapes are: what a changed shadow is worked out from.
    page: &'a Page,
    places: &'a styling::shadow::Places,
    resolver: &'a diacraft_doc::Resolver<'a>,
}

/// The nodes of the model as it is and of the baseline, and the ordinals the baseline's modelled shapes have.
struct Nodes<'a> {
    doc: Vec<Node<'a>>,
    base: Vec<Node<'a>>,
    /// The baseline node of each ordinal.
    by_ord: HashMap<u32, usize>,
}

/// What the save changed under the groups of a page, for [`unkept_in_file`].
struct Changes<'a> {
    /// By node: the cells of its pose differ from the file's.
    own: &'a [bool],
    deleted: &'a [u32],
    new: &'a [NewShape],
    /// A shape moved into or out of a group, or a new shape was put into a group of the file.
    moved: bool,
}

/// A shape a connection joins to: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Joined {
    Ord(u32),
    New(u32),
}

/// A shape the walk has still to look at: the shape, the node of its group when its group is one, the list it is in, and the map and turn to the page of the groups around it.
type ToWalk<'a> = (&'a Shape, Option<usize>, Home, Affine, PageTurn);

/// What the comparison of a page's connections gives: the ends of connectors of the file whose glue the model changed, and the new shapes' own connections.
type GlueChanges = (Vec<GlueEdit>, Vec<Connect>);

/// A connection told by the elements it joins and not by their `ID`s (an `ID` the file and the model number alike and a save may renumber): the connector's ordinal, the cell and part it
/// is from, the shape it joins to, and the cell and part it is to.
type Join = (u32, Option<std::sync::Arc<str>>, Option<u32>, Joined, Option<std::sync::Arc<str>>, Option<u32>);

/// The glue points to write for a shape of the file whose connection rows the model changed: `None` for a shape whose rows are the file's (the same number of rows, each with the same
/// `X`, `Y`, `DirX` and `DirY`), or whose rows cannot be written as glue points ([`crate::write::elements::geometry::glue_points_of`]). The rows are compared as cells, not as shares of the frame: a resize
/// changes the shares of rows that are lengths and is no change of the rows.
fn points_edit(
    (file, file_turn): (&diacraft_doc::Shape, PageTurn),
    (model, model_turn): (&diacraft_doc::Shape, PageTurn),
    steps: &mut u64,
) -> Option<PointsEdit> {
    let rows = |shape: &diacraft_doc::Shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map(|s| s.rows.clone());
    let (was_rows, now_rows) = (rows(file), rows(model));
    let (was_rows, now_rows) = (was_rows.unwrap_or_default(), now_rows?);
    *steps = steps.saturating_add(was_rows.len().max(now_rows.len()) as u64);
    let number = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number());
    let same = was_rows.len() == now_rows.len()
        && was_rows.iter().zip(&now_rows).all(|(a, b)| {
            a.ix == b.ix
                && ["X", "Y", "DirX", "DirY"].iter().all(|name| match (number(a, name), number(b, name)) {
                    (Some(p), Some(q)) => (p - q).abs() <= 1e-12 * (1.0 + p.abs().max(q.abs())),
                    (None, None) => true,
                    _ => false,
                })
        });
    // A line has a length and no height: LibreOffice measures a `draw:glue-point` of a `draw:line` in the box of its two ends on the page.
    let frame_of = |sheet: &diacraft_doc::Sheet, turn: elements::own::PageTurn| {
        if sheet.cell("BeginX").is_some() {
            geometry::GlueFrame::of_line(sheet, turn)
        } else {
            geometry::GlueFrame::on_page(sheet, turn, crate::read::Boxed::Frame)
        }
    };
    let frame = frame_of(&model.sheet, model_turn);
    // A turn or a flip the session made since the file was read: the elements the file holds are in the old page axes (the cells the reader gave the shape are the file's).
    let was_frame = frame_of(&file.sheet, file_turn);
    let moved = match (&frame, &was_frame) {
        (Some(now), Some(was)) => {
            let turned = now.place.angle - was.place.angle;
            now.place.flip != was.place.flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0
        }
        _ => false,
    };
    // A shape with no element of the file's has none to write again for a turn. The rows of a line DiaCraft's data carries hold no element, but the line itself does.
    let held = was_rows.iter().any(|r| r.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue))
        || (model.sheet.cell("BeginX").is_some() && holds_glue_element(file));
    if same && !(moved && held) {
        return None;
    }
    let now = geometry::glue_points_of(&model.sheet)?;
    let was = geometry::glue_points_of(&file.sheet).unwrap_or_default();
    Some(PointsEdit { now, was, frame, moved: moved && held })
}

/// Whether the element the shape was read from holds a `draw:glue-point` child.
fn holds_glue_element(shape: &diacraft_doc::Shape) -> bool {
    shape.ext.get().is_some_and(|data| {
        data.odf.kept.kept.iter().any(|placed| {
            matches!(&placed.node, diacraft_doc::RawNode::Element(e) if e.name.rsplit_once(':').map_or(&*e.name, |(_, local)| local) == "glue-point")
        })
    })
}

/// **Whether the `Connection` rows of a shape of the file ride in DiaCraft's data for its pose**: its turn or flips on the page are not the file's, or it is a polygon, a
/// polyline or a path turned on the page and resized, and a read of the markup the save writes would give other rows than the model's:
///
/// * a polygon's, a polyline's or a path's rows: its standard rows are on the box its outline takes up on the page, which does not turn with the shape, and on its frame
///   once it is written as a custom shape for a flip; its `draw:glue-point` elements are not written again;
/// * the rows of the `draw:glue-point` elements of a shape of any other kind but a custom shape, a rectangle, an ellipse and a circle (a text frame, a picture): the elements stay where the file
///   had them, in the page's axes of the pose it had;
/// * those of a custom shape, a rectangle, an ellipse or a circle, whose elements are written again for the pose ([`crate::write::splice::shapes::glue`]), when the rows leave a gap, so that no element is written
///   ([`crate::write::elements::geometry::glue_points_of`]), or when a row's way out is no direction along the page's axes, which is written `auto` and reads as none (the ways out).
fn connection_rows_ride(pair: &Pair<'_>, steps: &mut u64) -> bool {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if live_connection(&d.sheet).is_none() {
        return false;
    }
    let Ok(read) = elements::shapes::AsRead::of(b) else { return false };
    let frame = |sheet: &diacraft_doc::Sheet, turn: Option<PageTurn>| {
        geometry::GlueFrame::on_page(sheet, turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame)
    };
    let (Some(was), Some(now)) = (frame(&b.sheet, pair.base.own_turn), frame(&d.sheet, pair.doc.own_turn)) else { return false };
    let was = PoseWas { angle: was.place.angle, flip: was.place.flip, size: was.size };
    rows_ride(&d.sheet, &read.element, was, &now, steps)
}

/// The `Connection` section of a sheet that has a row that is not deleted.
fn live_connection(sheet: &diacraft_doc::Sheet) -> Option<&diacraft_doc::Section> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
    section.rows.iter().any(|r| !r.del).then_some(&**section)
}

/// [`connection_rows_ride`]'s judgement, **the one both writers use** (the model writer has no shape of a file to compare with, and takes the pose from what the shape was read
/// with): `sheet` is the shape's now, `element` the local name of the element it was read from, `was` its pose then and `now` its frame on the page.
pub(in crate::write) fn rows_ride(sheet: &diacraft_doc::Sheet, element: &str, was: PoseWas, now: &geometry::GlueFrame, steps: &mut u64) -> bool {
    let Some(section) = live_connection(sheet) else { return false };
    *steps = steps.saturating_add(section.rows.len() as u64);
    let outline = is_outline(element);
    let turned = now.place.angle - was.angle;
    let posed = now.place.flip != was.flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0;
    // A resize of an outline that is turned on the page: the box its outline takes up there is not its old box stretched.
    let other = |p: f64, q: f64| (p - q).abs() > 1e-9 * (1.0 + p.abs().max(q.abs()));
    let resized = outline && now.place.angle.sin().abs() > 1e-9 && (other(now.size.0, was.size.0) || other(now.size.1, was.size.1));
    if !posed && !resized {
        return false;
    }
    if outline {
        return true;
    }
    let held = |row: &diacraft_doc::Row| row.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue);
    if !section.rows.iter().any(|row| held(row)) {
        return false;
    }
    if !matches!(element, "custom-shape" | "rect" | "ellipse" | "circle") {
        return true;
    }
    let Some(points) = geometry::glue_points_of(sheet) else { return true };
    section.rows.iter().zip(&points).any(|(row, point)| {
        held(row)
            && point.way.is_some_and(|way| {
                let (x, y) = now.place.page_direction(way);
                x != 0.0 && y != 0.0
            })
    })
}

/// Whether an element is one whose standard glue points LibreOffice puts on the box its outline takes up on the page.
pub(in crate::write) fn is_outline(element: &str) -> bool {
    matches!(element, "polygon" | "polyline" | "path")
}

/// Whether a turn (radians) is none of the page's quarter turns, so that the box a shape takes up on the page is not its frame.
pub(in crate::write) fn off_the_quarter_turns(angle: f64) -> bool {
    let quarters = angle / std::f64::consts::FRAC_PI_2;
    (quarters - quarters.round()).abs() > 1e-9
}

/// Whether the turn and the flips `now` put a shape on the page otherwise than those `was` did (radians, `FlipX`, `FlipY`): two flips are a half turn, so they are compared as one map.
pub(in crate::write) fn turn_or_flips_changed(was: (f64, (bool, bool)), now: (f64, (bool, bool))) -> bool {
    let one = |(angle, (x, y)): (f64, (bool, bool))| (if x { angle + std::f64::consts::PI } else { angle }, x != y);
    let ((was, was_mirrored), (now, now_mirrored)) = (one(was), one(now));
    was_mirrored != now_mirrored || (now - was).sin().abs() > 1e-9 || (now - was).cos() < 0.0
}

/// **Whether LibreOffice would end a connector elsewhere than the session does** at a standard point of a polygon, a polyline or a path whose turn or flips changed: the one rule of both writers,
/// which refuse the save in the turned-glue words when it would.
pub(in crate::write) fn standard_point_moves(point: NamedPoint) -> bool {
    match point {
        NamedPoint::Outline => true,
        NamedPoint::FrameSide { turned_outline } => turned_outline,
        NamedPoint::Listed { inside } => !inside,
    }
}

/// The shapes of the model's page the file lacks, in order, each after the one before it in the model; a new group is followed by its members the file lacks, deepest last, in
/// the pre-order the reader numbers them in. **A shape of the file inside a new group is not one of them**: its element is moved into the group's, and so are
/// those inside the groups of the file, where new shapes are looked for too.
fn news_of(doc: &Page, held: &PageShapes, replaced: &HashSet<u32>) -> Result<Vec<NewShape>, WriteError> {
    let mut out: Vec<NewShape> = Vec::new();
    let mut previous = Anchor::First;
    for (index, s) in doc.shapes.iter().enumerate() {
        let at = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(doc.id), u32::try_from(index).unwrap_or(u32::MAX));
        match held.ordinal(s.id).filter(|_| !replaced.contains(&s.id)) {
            Some(o) => {
                previous = Anchor::Ord(o);
                if !s.children.is_empty() {
                    push_new(
                        &mut out,
                        ToPut { shape: s, place: Place::Held(o), after: Anchor::First, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                        held,
                    )?;
                }
            }
            None => {
                let top = out.len();
                push_new(
                    &mut out,
                    ToPut { shape: s, place: Place::Top, after: previous, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                    held,
                )?;
                previous = Anchor::New(top);
            }
        }
    }
    Ok(out)
}

/// The groups of the model's page that the file holds as groups and of whose members the model keeps none: their members were all made again (the Planting Key's, when it shows
/// other parts). Such a group is written as a new group where it stood and the file's goes, so no element of the file is moved or edited. A group that keeps one member of the file's is not
/// one: a member added to it is still refused.
fn replaced_groups(doc: &Page, base: &Page, held: &PageShapes, limits: &Limits, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let mut out = HashSet::new();
    let mut groups: Option<HashSet<u32>> = None;
    for shape in doc.shapes.iter().filter(|s| !s.children.is_empty() && held.ordinal(s.id).is_some()) {
        let mut pending: Vec<&diacraft_doc::Shape> = shape.children.iter().map(|c| &**c).collect();
        let mut all_new = true;
        while let Some(member) = pending.pop() {
            work.charge_compared(limits)?;
            if held.ordinal(member.id).is_some() {
                all_new = false;
                break;
            }
            pending.extend(member.children.iter().map(|c| &**c));
        }
        if all_new && groups.get_or_insert_with(|| base.shapes.iter().filter(|s| !s.children.is_empty()).map(|s| s.id).collect()).contains(&shape.id)
        {
            out.insert(shape.id);
        }
    }
    Ok(out)
}

/// Puts the new shapes of `first`'s subtree in `out`, each with the map of the groups around it: a stack of the members still to put, so no input makes the walk recurse.
fn push_new<'a>(out: &mut Vec<NewShape>, first: ToPut<'a>, held: &PageShapes) -> Result<(), WriteError> {
    let starved = |held: usize| WriteError::Limit { what: "memory for the new shapes of a page", max: held as u64 };
    // The shapes to put, the last first.
    let mut stack: Vec<ToPut<'a>> = vec![first];
    while let Some(ToPut { shape, place, after, outer, at: here }) = stack.pop() {
        let at = out.len();
        let new = match place {
            Place::Held(_) => None,
            Place::Top => Some((None, None)),
            Place::Member(group) => Some((Some(group), None)),
            Place::InFile(group) => Some((None, Some(group))),
        };
        let words = WriteError::Unsupported("a new group whose frame is not numbers");
        if let Some((parent, in_group)) = new {
            let (outer, outer_turn) = outer.ok_or(words.clone())?;
            out.try_reserve(1).map_err(|_| starved(at))?;
            out.push(NewShape { shape: std::sync::Arc::clone(shape), after, parent, in_group, outer, outer_turn, at: here.clone() });
        }
        if shape.children.is_empty() {
            continue;
        }
        // The members are in the group's own frame: the map of the group takes them to the page.
        let inner = outer.and_then(|(map, turn)| Some((own::compose(&map, &own::local_to_parent(&shape.sheet)?), turn.then(&shape.sheet)?)));
        if new.is_some() && inner.is_none() {
            return Err(words);
        }
        stack.try_reserve(shape.children.len()).map_err(|_| starved(at))?;
        stack.extend(shape.children.iter().enumerate().rev().filter_map(|(i, member)| {
            let place = match (held.ordinal(member.id), place) {
                // A shape of the file is no new shape wherever it is: it is only looked through.
                (Some(o), _) if !member.children.is_empty() => Place::Held(o),
                (Some(_), _) => return None,
                (None, Place::Held(o)) => Place::InFile(o),
                (None, _) => Place::Member(at),
            };
            let mut path = here.path.clone();
            path.push(u32::try_from(i).unwrap_or(u32::MAX));
            Some(ToPut { shape: member, place, after: Anchor::First, outer: inner, at: diacraft_doc::ShapeRef { owner: here.owner, path } })
        }));
    }
    Ok(())
}

/// The page's unit: the unit its width cell was read in.
pub(in crate::write) fn page_unit(page: &Page) -> LenUnit {
    match page.sheet.cell("PageWidth").and_then(|c| c.unit.as_deref()) {
        Some("MM") => LenUnit::Mm,
        Some("IN") => LenUnit::In,
        Some("PT") => LenUnit::Pt,
        Some("P") => LenUnit::Pc,
        _ => LenUnit::Cm,
    }
}

/// Every shape of a level and below, in pre-order, each with its ordinal by `ordinal`. A shape the index does not know is `Err(id)`, but with `skip_unknown`, which looks through it:
/// a shape of the model's page the file lacks is a new shape (`news_of` takes it), whose members may be shapes of the file put into it.
fn walk<'a>(
    shapes: &'a ShapeList,
    ordinal: &dyn Fn(u32) -> Option<u32>,
    skip_unknown: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Result<Vec<Node<'a>>, u32>, WriteError> {
    // The lists of the walk are as long as the shapes of the level and below: grown by `try_reserve`, an error and not an abort.
    let starved = |held: usize| WriteError::Limit { what: "memory for the walk of a page", max: held as u64 };
    let mut out: Vec<Node<'a>> = Vec::new();
    // The pending shapes, last first.
    let mut stack: Vec<ToWalk<'a>> = Vec::new();
    stack.try_reserve_exact(shapes.len()).map_err(|_| starved(shapes.len()))?;
    stack.extend(shapes.iter().map(|s| (&**s, None, Home::Page, Affine::IDENTITY, PageTurn::NONE)));
    stack.reverse();
    while let Some((shape, parent, home, outer, outer_turn)) = stack.pop() {
        let found = ordinal(shape.id);
        // A member of a new group that is new itself is no node and no step.
        if found.is_some() || home != Home::New {
            work.charge_compared(limits)?;
        }
        let own = own::local_to_parent(&shape.sheet).map(|m| own::compose(&outer, &m));
        let own_turn = outer_turn.then(&shape.sheet);
        let (below, inside) = match found {
            Some(ord) => {
                let at = out.len();
                out.try_reserve(1).map_err(|_| starved(at))?;
                out.push(Node { shape, ord, id: shape.id, parent, home, outer, outer_turn, own_turn });
                (Some(at), Home::File(ord))
            }
            None if skip_unknown => (None, Home::New),
            None => return Ok(Err(shape.id)),
        };
        let before = stack.len();
        stack.try_reserve(shape.children.len()).map_err(|_| starved(before))?;
        let (map, turn) = (own.unwrap_or(Affine::IDENTITY), own_turn.unwrap_or(PageTurn::NONE));
        stack.extend(shape.children.iter().map(|c| (&**c, below, inside, map, turn)));
        stack[before..].reverse();
    }
    Ok(Ok(out))
}

/// Whether a group stands where the file has it on the page, whatever frame its cells are measured in: the same size, turn, flips and centre.
fn same_page_pose(base: &Node<'_>, doc: &Node<'_>) -> bool {
    let pose = |n: &Node<'_>| own::pose_2d(&n.shape.sheet, &n.outer);
    let flips = |n: &Node<'_>| own::page_flips(&n.shape.sheet, n.outer_turn);
    matches!((pose(base), pose(doc)), (Some(a), Some(b)) if pose_rounded(&a, &b)) && flips(base) == flips(doc)
}

/// Whether two page poses differ by no more than the rounding of cells measured in another frame: the engine keeps the cells of a group's members to nine places, each in the frame of
/// the group around it, so a shape that was not moved is off the file's by that much once its frame is another. A length is held to [`crate::write::elements::groups::tolerance`], a turn to a hundred millionth.
fn pose_rounded(old: &Pose, new: &Pose) -> bool {
    let lengths = [(old.centre.0, new.centre.0), (old.centre.1, new.centre.1), (old.size.0, new.size.0), (old.size.1, new.size.1)];
    lengths.iter().all(|&(a, b)| rounded(a, b)) && old.lin.iter().zip(&new.lin).all(|(a, b)| (a - b).abs() <= 1e-8)
}

/// [`pose_rounded`] for the two ends of a line or a connector.
fn ends_rounded(old: &[(f64, f64); 2], new: &[(f64, f64); 2]) -> bool {
    old.iter().zip(new).all(|(p, q)| rounded(p.0, q.0) && rounded(p.1, q.1))
}

fn rounded(a: f64, b: f64) -> bool {
    let off = (a - b).abs();
    off.is_finite() && off <= elements::groups::tolerance(a.abs().max(b.abs()))
}

/// Whether the cells that make a shape's place are the same cells in both sheets: the same value, or number, of each.
fn pose_cells_same(a: &diacraft_doc::Sheet, b: &diacraft_doc::Sheet) -> bool {
    own::POSE_CELLS.iter().all(|name| match (a.cell(name), b.cell(name)) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.formula == y.formula && (x.value == y.value || x.value.as_ref().and_then(|v| v.number()) == y.value.as_ref().and_then(|v| v.number()))
        }
        _ => false,
    })
}

fn classify(pair: &Pair<'_>, work: &mut WriteWork) -> Result<Option<ShapeDiff>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let one_d = b.sheet.cell("BeginX").is_some();
    let connector = b.sheet.cell("ShapeRouteStyle").is_some();
    let group = d.kind == ShapeType::Group;
    let classify_shape::ShapeEdits { style, text, geo, delta, alt } = classify_shape::shape_edits(pair, connector, work)?;
    let style = classify_shape::decide_style(pair, style, work);
    let (shadow, style) = classify_shape::shown_shadow(pair, style);
    classify_shape::check_end_formula(pair, connector)?;
    let (rebuilt, onto, delta) = classify_shape::rebuilt_ends(pair, connector, delta);
    classify_shape::check_group_turn(pair, group)?;
    classify_shape::check_group_key(group, &delta)?;
    classify_shape::check_group_frame(pair, group, &delta)?;
    let delta = if group { None } else { delta };
    let geo = classify_shape::group_outline(group, geo);
    let delta = classify_shape::carried_outline(pair, &geo, delta, work);
    let delta = classify_shape::line_flips(pair, one_d, delta);
    let (frame, flip) = classify_shape::frame_and_flip(pair, one_d, group)?;
    let (route, file_route) = classify_shape::route_change(pair, connector, &frame, work);
    let fixed_unglued = classify_shape::fixed_unglued(pair);
    let glue_rows = classify_shape::changed_glue_rows(pair, (one_d, connector, group), work);
    let delta = classify_shape::connection_rows(pair, (one_d, group), delta, work);
    let (delta, extrusion) = classify_shape::extrusion_edit(pair, (one_d, group), delta, work);
    let parts = classify_shape::ShapeParts {
        one_d,
        connector,
        group,
        frame,
        route,
        file_route,
        style,
        text,
        geo,
        alt,
        tier2: None,
        glue_rows,
        flip,
        extrusion: extrusion.edit,
        shown: extrusion.shown,
        shown_before: extrusion.shown_before,
        inherited: extrusion.inherited,
        delta,
        onto,
        rebuilt,
        shadow,
        fixed_unglued,
    };
    if classify_shape::unchanged(pair, &parts) {
        return Ok(None);
    }
    Ok(Some(classify_shape::finish(pair, parts)))
}

/// The flips of a 2-D shape of the file whose frame is written again, `pose` being the pose it has now ([`Flip`]).
fn flip_of(pair: &Pair<'_>, pose: &Pose) -> Result<Flip, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let was = own::page_flips(b, pair.base.outer_turn).ok_or(words.clone())?;
    let now = own::page_flips(d, pair.doc.outer_turn).ok_or(words)?;
    let turn = own::turn_of(&own::unflipped(pose, now)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let mirrors = |f: (f64, f64)| (f.0 == -1.0, f.1 == -1.0);
    let text_turn = own::cell_number(d, "TxtAngle").map(f64::to_degrees).filter(|t| t.is_finite());
    let points = (was != now)
        .then(|| {
            let frame = geometry::GlueFrame::on_page(d, pair.doc.own_turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame);
            Some(PointsEdit { now: geometry::glue_points_of(d)?, was: Vec::new(), frame: Some(frame?), moved: true })
        })
        .flatten();
    let old = own::pose_2d(b, &pair.base.outer).ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))?;
    let was_turn = own::turn_of(&own::unflipped(&old, was)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let bare = match own::frame(&own::unflipped(&old, was), &own::unflipped(pose, now)) {
        Frame::Same if pair.dh == 0.0 => FrameChange::None,
        Frame::Same => FrameChange::Translate { dx: 0.0, dy: -pair.dh },
        Frame::Translate { dx, dy } => FrameChange::Translate { dx, dy: dy - pair.dh },
        Frame::Reshape(bare) => {
            let angle = own::turn_of(&bare).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
            FrameChange::Reshape { pose: bare, angle }
        }
    };
    let scene_children = pair.base.shape.ext.get().map(|data| data.odf.kept.kept.clone()).unwrap_or_default();
    Ok(Flip {
        now: mirrors(now),
        was: mirrors(was),
        turn,
        was_turn,
        was_size: old.size,
        scene_children,
        outer: pair.doc.outer_turn,
        text_turn,
        points,
        bare,
    })
}

/// What DiaCraft's data has to say of a change of a line's or a connector's `FlipX` and `FlipY`, added to the change `delta`.
fn with_segment_flips(was: &diacraft_doc::Sheet, now: &diacraft_doc::Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let changed: Vec<&str> = ["FlipX", "FlipY"].into_iter().filter(|name| own::cell_number(was, name) != own::cell_number(now, name)).collect();
    if changed.is_empty() {
        return delta;
    }
    let mut delta = delta.unwrap_or_default();
    for name in changed {
        let cell = diacraft_doc::CellName::new(name);
        own::carry(&mut delta, &cell, now.cells.get(&cell));
    }
    Some(delta)
}

/// The `ID`s of the shapes the model made that have two ends, when a connector of the file is glued to a point of a new shape: one look at each new shape.
fn new_one_d_targets(page: &PageDiff, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    if !page.glue.iter().any(|g| g.to.is_some_and(|to| to.part >= 100 && matches!(to.at, Joined::New(_)))) {
        return Ok(HashSet::new());
    }
    work.charge_steps(page.new.len())?;
    Ok(page.new.iter().filter(|n| n.shape.sheet.cell("BeginX").is_some()).map(|n| n.shape.id).collect())
}

/// The ends of the connector of the file that the model glued anew to a point of a shape it made that has two ends: the glue the save carries in the connector's data if the writer
/// writes that shape as a connector (the markup of LibreOffice cannot hold glue to one).
fn glued_onto_new(pair: &Pair<'_>) -> Vec<Glue> {
    pair.glue_now
        .iter()
        .flatten()
        .filter(|g| {
            let anew = pair.glue[usize::from(!g.begin)].flatten().is_some_and(|to| to.target == g.to_sheet && matches!(to.at, Joined::New(_)));
            anew && g.to_part.is_some_and(|part| part >= 100) && pair.new_one_d.contains(&g.to_sheet)
        })
        .cloned()
        .collect()
}

/// The cells of the ends of a connector whose glue the model changed (`glue`: the begin's, then the end's) that the file's glue rebuilds, so that nothing of them is carried: for an end
/// glued to a connection point, a cell holding the formula the reader gives an end glued there ([`crate::read::glue_formula`]); for an end glued to the whole of a shape or to nothing,
/// a plain value; in either case with no error, no attribute of its own and no content beside the value. A cell that is otherwise (a formula of the person's own) is carried as before.
fn rebuilt_end_cells(sheet: &diacraft_doc::Sheet, glue: &[Option<Option<GlueTo>>; 2]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (cells, now) in END_PAIRS.iter().zip(glue) {
        let Some(now) = now else { continue };
        for name in cells {
            let Some(cell) = sheet.cell(name) else { continue };
            let plain = cell.error.is_none() && cell.raw.is_empty() && cell.extra.is_none();
            let formula_ok = match now {
                Some(GlueTo { target, part, .. }) if *part >= 100 => {
                    cell.formula.text() == Some(crate::read::glue_formula(*target, *part - 100).as_str())
                }
                _ => matches!(cell.formula, diacraft_doc::FormulaSlot::Absent),
            };
            if plain && formula_ok {
                out.push(*name);
            }
        }
    }
    out
}

/// The route a connector has in the model: its `Geometry` section 0 on the page, or [`Route::Unreadable`].
fn doc_route(pair: &Pair<'_>) -> Route {
    route::drawn(&pair.doc.shape.sheet, &pair.doc.outer).map_or(Route::Unreadable, Route::Path)
}

/// Whether the ends of a connector are elsewhere on the page than the baseline had them: its own cells, or those of a group around it, moved them. **A change of the
/// page's height moves none** (the ends are in the model's measure, up from the page's bottom, and a height edit keeps `PinY`): the frame is `Ends` for it all the same, to
/// have the ends written against the new height, and this is what tells the two apart.
fn ends_moved(pair: &Pair<'_>, frame: &FrameChange) -> bool {
    let FrameChange::Ends(now) = frame else { return false };
    own::ends(&pair.base.shape.sheet, &pair.base.outer).is_none_or(|was| !own::same_ends(&was, now))
}

/// The corners of the route the **file** holds of the connector, **in the page as this save leaves it**: those the index kept when a save kept the file's path
/// ([`PageShapes::kept_route`]), else the baseline's (the file as it was read, or the model as a save wrote its route). `None` for a route that has none (a curve, a route
/// that is no path). The rows looked at are counted in `steps`.
///
/// **The corners are the same whatever the page's height does**: the file's path is a fixed distance from the page's top, and a save that changes the
/// height shifts every path it keeps by the change (`plan.rs`, `apply_shape`), so the corners, which are measured from the page's bottom, are where
/// they were. The page's width needs no care either: `svg:x` is from the left edge.
fn file_route_of(pair: &Pair<'_>, steps: &mut u64) -> Option<Vec<(f64, f64)>> {
    pair.held.kept_route(pair.base.id).or_else(|| route::corners(&pair.base.shape.sheet, &pair.base.outer, steps))
}

/// What a connector whose ends are as they were makes of its route, when its rows differ between the models (a connector whose rows are the baseline's is no concern of this:
/// its path is the file's, whatever the page's height did, [`classify`]): **nothing** when the corners of its route on the page are the same as those of the route the file
/// holds, `file` (the rows are the engine's spelling of the file's route, or the route without a hop it had), unless the model's route has a hop now, which the `.odg` has no
/// place for: that is said, and the file's own path is kept ([`Route::Unreadable`]). A route whose corners differ, or of which either side has none (a curve, a route
/// that is no path), is the model's route as it stands. The rows looked at are counted in `steps`.
fn spelled_route(pair: &Pair<'_>, file: Option<&[(f64, f64)]>, steps: &mut u64) -> Option<Route> {
    let route = doc_route(pair);
    match (file, route::corners(&pair.doc.shape.sheet, &pair.doc.outer, steps)) {
        (Some(was), Some(now)) if route::same_corners(was, &now) => matches!(route, Route::Unreadable).then_some(route),
        _ => Some(route),
    }
}

/// The change of a shape's frame between the two models.
fn frame_change(pair: &Pair<'_>, one_d: bool) -> Result<FrameChange, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    if one_d {
        let (old, new) = (own::ends(b, &pair.base.outer).ok_or(words.clone())?, own::ends(d, &pair.doc.outer).ok_or(words)?);
        let new = if pair.remeasured && ends_rounded(&old, &new) { old } else { new };
        // A dimension line says one flip on the page by the order of its points (the bullet on flips, item 6).
        let measure = crate::read::is_dimension_line(b);
        let one = |sheet: &diacraft_doc::Sheet, outer: PageTurn| measure && own::page_flips(sheet, outer).is_some_and(|(x, y)| x != y);
        let (was, now) = (one(b, pair.base.outer_turn), one(d, pair.doc.outer_turn));
        let ends = if now { [new[1], new[0]] } else { new };
        return Ok(if own::same_ends(&old, &new) && pair.dh == 0.0 && was == now { FrameChange::None } else { FrameChange::Ends(ends) });
    }
    let (old, new) = (own::pose_2d(b, &pair.base.outer).ok_or(words.clone())?, own::pose_2d(d, &pair.doc.outer).ok_or(words)?);
    let new = if pair.remeasured && pose_rounded(&old, &new) { old } else { new };
    // The flips as the page shows them (a member of a flipped group has mirrors its own cells do not say). A change of them writes the frame whole, whatever else changed (the bullet on
    // flips): even a change that leaves the linear part as it was (both flips and a half turn more) changes the mirrors.
    let was = own::page_flips(b, pair.base.outer_turn).unwrap_or((1.0, 1.0));
    let flips = own::page_flips(d, pair.doc.outer_turn).unwrap_or((1.0, 1.0));
    let flipped = was != flips;
    // A page that grew by `dh` puts every shape that keeps its `PinY` lower by `dh`, down the page: the shift the model sees is `dh` less.
    let reshaped = match own::frame(&old, &new) {
        Frame::Same if !flipped => return Ok(if pair.dh == 0.0 { FrameChange::None } else { FrameChange::Translate { dx: 0.0, dy: -pair.dh } }),
        Frame::Translate { dx, dy } if !flipped => return Ok(FrameChange::Translate { dx, dy: dy - pair.dh }),
        Frame::Reshape(pose) => pose,
        Frame::Same | Frame::Translate { .. } => new,
    };
    // The turn written is the turn of the frame, **not counting the flips**: they are the mirrors of the shape's geometry (`draw:mirror-horizontal`, `draw:mirror-vertical`), which
    // mirror the shape inside its frame before the transform turns it. A shape flipped both ways has a linear part that is itself a turn of half a turn
    // more than its `Angle`, and writing that turn beside the mirrors turned the shape half a turn too far (the milestone-1 class F5). The turn the file holds beside one mirror is
    // minus the model's (`read::turn_beside_mirrors`).
    match own::turn_of(&own::unflipped(&reshaped, flips)) {
        Some(angle) => Ok(FrameChange::Reshape { pose: reshaped, angle: crate::read::turn_beside_mirrors(angle, flips.0 == -1.0, flips.1 == -1.0) }),
        None => Err(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame")),
    }
}

/// The document's fields besides its pages that a save does not write. **In a package, what DiaCraft's document file carries is not among them** (masters, themes,
/// the document's sheet, the colour table and DiaCraft's own data: `ext::docfile`); in a flat drawing (`flat`), which has no such file, the first four are
/// (a change of them is refused in words and never dropped), and DiaCraft's own data is the flat extension's, which the caller compares. The font table is
/// in neither: a drawing read from an `.odg` has an empty one
/// (the file's own faces are declarations the styles name, not a table), and the engine adds a name to it when a run is given a font; the font a run names is
/// written as a `style:font-face` declaration beside the text style that names it, so a name in the table changes nothing that is written, and
/// a save that refused it refused what it could write.
fn document_same(doc: &Document, base: &Document, flat: bool, file: &[crate::ext::docfile::NativeStyle], steps: &mut u64, model_path: bool) -> bool {
    doc.version == base.version
        && (!flat || (doc.title == base.title && props_same(&doc.props, &base.props)))
        // In a package a style sheet added last is carried (`newstyles.rs`); in a flat drawing, which has no document file for what it holds, the styles are
        // compared whole.
        && (if flat { splice::styles::newstyles::styles_same(doc, base) } else { splice::styles::newstyles::plan(doc, base, file, steps, model_path).is_ok() })
        // The package's document file carries Snap & Glue words and the print header/footer; those settings are compared by its own writer;
        // a flat drawing has no such file, so its whole `passthrough` is.
        && (if flat { doc.passthrough == base.passthrough } else { doc.same_but_snap_and_print_settings(base) })
        // A flat drawing has no document file (a package entry): what that file carries has no place in it, and a change of it is refused. DiaCraft's own data
        // (`diacraft`) is no part of this either way: the document file carries it in a package, and a flat drawing's extension is the save's to write.
        && (!flat
            || (doc.masters == base.masters
                && doc.themes == base.themes
                && doc.colors == base.colors
                && own::sheet_same(&doc.sheet, &base.sheet, steps)))
}

/// **What a refusal of a change of the document's own fields says it is** (the one sentence for all of them hid that 1,404 refusals were a core property written as an empty element, not
/// the masters the sentence named): for a package, the first of the document's own fields that [`document_same`] compares and that differs. Every sentence keeps the words "the document's own fields", which
/// callers and tests look for, and is no longer than it must be: the banner of a flat file cuts a long cause and with it the way out. **A flat drawing keeps the sentence that was said of all of them** (its
/// banner holds the way out after it, and what a flat file's change is, its masters, is what the sentence names), and so does a difference none of the fields below is (the Snap & Glue words and the styles
/// are compared as `document_same` does).
fn document_difference(doc: &Document, base: &Document, flat: bool) -> &'static str {
    if flat {
        "a change of the document's own fields, styles or masters"
    } else if doc.version != base.version {
        "a change of the document's own fields (its version)"
    } else if doc.title != base.title {
        "a change of the document's own fields (its title)"
    } else if !props_same(&doc.props, &base.props) {
        "a change of the document's own fields (a property)"
    } else if !doc.same_but_snap_and_print_settings(base) {
        "a change of the document's own fields (the elements of its root)"
    } else {
        "a change of the document's own fields, styles or masters"
    }
}

/// **Whether the document's properties are those of the file, as far as an `.odg` holds them**: every field but the version of the program that wrote the file
/// (`app_version`, a VSDX file's `AppVersion`), which is the producer's, as the generator is. No `.odg` holds another program's version: the model writer leaves it out and the reader
/// of an `.odg` gives none, so a drawing of a VSDX file saved as an `.odg` keeps the version its VSDX file said while the file the save wrote reads with none, and comparing it refused the next
/// save of that drawing, with no edit, as "a change of the document's own fields (a property)". No save writes it and no edit sets it, so leaving it out of the comparison loses nothing a save
/// could have kept. **`modified` is left out for the same reason**: the time of the last save is the save's to write (`WriteOptions::modified`) and no edit sets it, and a drawing
/// that records the time of its last save must save again though the file's own reading does not give it back. **Every other field is compared**: the destructuring names them all, so that a field added to [`diacraft_doc::DocProps`] is compared until it is ruled out by name.
fn props_same(doc: &diacraft_doc::DocProps, base: &diacraft_doc::DocProps) -> bool {
    let diacraft_doc::DocProps {
        subject,
        creator,
        last_modified_by,
        keywords,
        description,
        category,
        company,
        manager,
        hyperlink_base,
        app_version: _,
        created,
        modified: _,
        last_printed,
        language,
        custom,
    } = doc;
    *subject == base.subject
        && *creator == base.creator
        && *last_modified_by == base.last_modified_by
        && *keywords == base.keywords
        && *description == base.description
        && *category == base.category
        && *company == base.company
        && *manager == base.manager
        && *hyperlink_base == base.hyperlink_base
        && *created == base.created
        && *last_printed == base.last_printed
        && *language == base.language
        && (custom == &base.custom || custom.iter().map(model::meta::odf_custom).eq(base.custom.iter().map(model::meta::odf_custom)))
}

/// The page's fields a save does not write besides what DiaCraft's document file carries: its name, background, back page, relationship, attributes and
/// unknown nodes. In a package the page's `ID`, its `NameU` and its sheet are carried (the file holds what the markup does not say; a page's size, margins and
/// orientation are written into its layout by [`page_edit`]); a flat drawing has no such file, so they are compared too (`flat`).
fn page_fields_carried(doc: &Page, base: &Page, flat: bool, steps: &mut u64) -> bool {
    if flat {
        return page_fields_same(doc, base, &PAGE_CELLS, steps);
    }
    // The name is not compared: a page under another name is a rename, which the save writes (`structure`).
    same_page_markup(doc, base)
}

/// Whether the model's page has the page's own fields the file's page has but for its name, its `ID`, its cells and the page it names as its background: whether it is that page, as far as what the
/// file holds of a page's element says (its background, its relationship, the attributes of its element and the nodes it keeps). A change of the background page a page names is written
/// (the master page it names, and DiaCraft's document file).
pub(crate) fn same_page_markup(doc: &Page, base: &Page) -> bool {
    doc.background == base.background
        && doc.rel_id == base.rel_id
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The page's fields besides its shapes and connections, and but for the cells named in `skip` (a save of a package compares the page's fields by
/// [`page_fields_carried`] and its sheet by what the document file carries; a flat drawing's save compares them all).
fn page_fields_same(doc: &Page, base: &Page, skip: &[&str], steps: &mut u64) -> bool {
    doc.id == base.id
        && doc.name == base.name
        && doc.name_u == base.name_u
        && doc.background == base.background
        && doc.back_page == base.back_page
        && doc.rel_id == base.rel_id
        && (if skip.is_empty() { own::sheet_same(&doc.sheet, &base.sheet, steps) } else { own::sheet_same_but(&doc.sheet, &base.sheet, skip, steps) })
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The model's changes since it was read: `doc` against `base`, matched through `held` (the index the caller holds) and `fresh` (the index reading
/// the file again gives). The document's other fields, each page's, and the pages in the same order are compared first. `held` maps a shape of the
/// model to its element's ordinal, and `fresh` maps the baseline's shapes to the same ordinals: so a second save, whose model keeps the first's `ID`s
/// while a delete renumbered the elements, matches each shape to the shape of the file it is.
pub(crate) fn compare(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    compare_with(doc, base, held, fresh, false, limits, work)
}

/// [`compare`], where `flat` says the drawing is a flat one: its document's own DiaCraft data is the save's to write (the flat extension), a
/// change of it is no refusal and no part of the difference, and the caller compares it; and it has no document file, so what that file carries is compared and a
/// change of it is refused ([`document_same`], [`page_fields_carried`]).
pub(crate) fn compare_with(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    flat: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    if !document_same(doc, base, flat, &work.file_styles, &mut work.cells_compared, work.model_path) {
        // A change of the style sheets that is not a sheet added last says what is wrong with it.
        if !flat && let Err(words) = splice::styles::newstyles::plan(doc, base, &work.file_styles, &mut work.cells_compared, work.model_path) {
            return Err(WriteError::Unsupported(words));
        }
        return Err(WriteError::Unsupported(document_difference(doc, base, flat)));
    }
    document::check_page_indexes(held, fresh, base)?;
    let structure = super::structure::of(doc, base, held, fresh, flat, limits, work)?;
    let metadata = !flat && (doc.title != base.title || !props_same(&doc.props, &base.props));
    let mut diff = Diff { structure, metadata, ..Diff::default() };
    document::declare_layers((doc, base), (held, fresh), flat, &mut diff, work)?;
    let fills = Fills::new(doc);
    let (doc_comments, base_comments) = document::comments_by_page(doc, base, work)?;
    let pages = {
        let pass =
            document::PagePass { doc, base, held, fresh, flat, fills: &fills, doc_comments: &doc_comments, base_comments: &base_comments, limits };
        document::compare_pages(&pass, (&diff.structure.matched, diff.structure.elements, &diff.new_layers), work)?
    };
    diff.pages = pages;
    Ok(diff)
}

/// The shapes of `page`, whose place in the model is `at`, as the new shapes of a page the file lacks (what a master page the save writes holds), each placed against the height the
/// page's sheet gives.
pub(in crate::write) fn page_as_new(
    doc: &Document,
    at: usize,
    page: &Page,
    new_layers: &[elements::layers::NewLayer],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    let fills = Fills::new(doc);
    let blank = Page { sheet: std::sync::Arc::clone(&page.sheet), ..Page::new(page.id, &page.name) };
    let none = PageShapes::new(PageSource::MasterPage(usize::MAX));
    let markup = work.new_page_layers.clone();
    let mut diff = compare_page(
        ComparePage {
            fills: &fills,
            at,
            doc: page,
            base: &blank,
            indexes: (&none, &none),
            tier2_in_file: &none,
            size: None,
            markup,
            added: new_layers,
            limits,
        },
        work,
    )?;
    diff.held_at = None;
    Ok(diff)
}

/// The `Layer` section the page `h` of the file had when the drawing was read, DiaCraft's data included: the model a save made or changed the page with, when one did,
/// else the baseline's page.
fn read_layers<'b>(base: &'b Document, held: &'b ShapeIndex, h: usize) -> Option<&'b diacraft_doc::Section> {
    let page: &Page = match held.page(h).and_then(|p| p.saved()) {
        Some(saved) => saved,
        None => base.pages.get(h)?,
    };
    page.sheet.section(&diacraft_doc::SectionKey::new("Layer", None)).map(|s| &**s)
}

fn nodes_of<'a>(
    doc: &'a Page,
    base: &'a Page,
    indexes: (&PageShapes, &PageShapes),
    replaced: &HashSet<u32>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Nodes<'a>, WriteError> {
    let (held, fresh) = indexes;
    // A group written anew is walked as a new shape is: it is no node (`news_of` takes it).
    let doc_nodes = match walk(&doc.shapes, &|id| held.ordinal(id).filter(|_| !replaced.contains(&id)), true, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("a shape of the drawing could not be walked")),
    };
    let base_nodes = match walk(&base.shapes, &|id| fresh.ordinal(id), false, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("the file holds a shape its index does not")),
    };
    let by_ord: HashMap<u32, usize> = base_nodes.iter().enumerate().map(|(i, n)| (n.ord, i)).collect();
    if by_ord.len() != base_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the file have one element"));
    }
    let doc_ords: HashSet<u32> = doc_nodes.iter().map(|n| n.ord).collect();
    if doc_ords.len() != doc_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the drawing have one element"));
    }
    Ok(Nodes { doc: doc_nodes, base: base_nodes, by_ord })
}

/// The page cells that differ between the model's page and the file's, with their values: `None` when the page's size, margins and orientation are
/// as they were. A cell that holds a formula is refused (its formula is tier 2).
pub(crate) fn page_edit(doc: &Page, base: &Page, steps: &mut u64) -> Result<Option<PageEdit>, WriteError> {
    let mut changes: Vec<(&'static str, Option<CellVal>)> = Vec::new();
    for name in PAGE_CELLS {
        *steps = steps.saturating_add(1);
        if own::one_cell_same(&doc.sheet, &base.sheet, name) {
            continue;
        }
        let value = doc.sheet.cell(name).map(CellVal::of).transpose().map_err(WriteError::Unsupported)?;
        changes.push((name, value));
    }
    if changes.is_empty() {
        return Ok(None);
    }
    let number = |p: &Page| p.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number());
    let (height_was, height_now) = (number(base), number(doc));
    let words = WriteError::Unsupported("a page with no height");
    styling::stylemap::page_ops(&changes).map_err(WriteError::Unsupported)?;
    Ok(Some(PageEdit { changes, height_was: height_was.ok_or(words.clone())?, height_now: height_now.ok_or(words)? }))
}

fn compare_page(ctx: ComparePage<'_, '_>, work: &mut WriteWork) -> Result<PageDiff, WriteError> {
    let height_was =
        ctx.base.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number()).ok_or(WriteError::Unsupported("a page with no height"))?;
    let height = ctx.size.as_ref().map_or(height_was, |s| s.height_now);
    let mut page = PageDiff {
        page_at: ctx.at,
        held_at: None,
        source: ctx.indexes.1.source,
        height,
        width: ctx.doc.sheet.cell("PageWidth").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0),
        height_was,
        size: ctx.size.clone(),
        unit: page_unit(ctx.base),
        elements: ctx.indexes.1.elements(),
        shapes: Vec::new(),
        deleted: Vec::new(),
        levels: Vec::new(),
        glue: Vec::new(),
        survivors: Vec::new(),
        new: Vec::new(),
        new_connects: Vec::new(),
        layers: elements::layers::PageLayers::default(),
        unkept: Vec::new(),
        kept_frames: HashMap::new(),
        glued_to_groups: Vec::new(),
        target_flips: HashMap::new(),
        renumber: Vec::new(),
        layer_flags: Vec::new(),
        comments: None,
        tied: Vec::new(),
        faces: Vec::new(),
        stamped: HashSet::new(),
        stamped_groups: Vec::new(),
        regroup: None,
    };
    let replaced = replaced_groups(ctx.doc, ctx.base, ctx.indexes.0, ctx.limits, work)?;
    let nodes = nodes_of(ctx.doc, ctx.base, ctx.indexes, &replaced, ctx.limits, work)?;
    page_compare::lost_and_gained(&ctx, &mut page, (&nodes, &replaced))?;
    page_compare::layers_for_new_shapes(&ctx, &mut page, work)?;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    (page.glue, page.new_connects) = glue_edits(ctx.doc, ctx.base, ctx.indexes, &page.deleted, &new_ids, work)?;
    let (moved, regrouped) = page_compare::named_ids(&ctx, &mut page, (&nodes, &replaced), work)?;
    page_compare::file_shapes_only(ctx.indexes.0, &mut page, &new_ids);
    page_compare::glued_target_flips(&mut page, &nodes, work);
    let glue_of = page_compare::connector_ends(&page);
    let mut run = page_compare::prepare_loop(&ctx, &page, &nodes, moved, regrouped, glue_of, work)?;
    let layers_made = page_compare::compare_shapes(&ctx, &mut page, &nodes, &mut run, work)?;
    page.renumber = renumbered(ctx.doc, ctx.indexes.0, &page.shapes, &page.glue, &new_ids, work)?;
    page_compare::figures_on_layer(&ctx, &mut page, layers_made, work)?;
    page_compare::unkept_groups(&ctx, &mut page, &nodes, &run, work);
    Ok(page)
}

/// The ends of connectors of the file glued to a standard point of a shape of `changes` whose flips changed, but those the save glues anew anyway (`glue`) and those of new connectors:
/// one pass of the page's connections, when any shape's flips changed.
fn renumbered(
    doc: &Page,
    held: &PageShapes,
    changes: &[ShapeDiff],
    glue: &[GlueEdit],
    new_ids: &HashSet<u32>,
    work: &mut WriteWork,
) -> Result<Vec<Renumber>, WriteError> {
    let flipped: HashMap<u32, u32> =
        changes.iter().filter(|c| !c.group && c.flip.as_ref().is_some_and(Flip::changed)).map(|c| (c.id, c.ord)).collect();
    if flipped.is_empty() && !held.has_sides() && work.sides.is_empty() {
        return Ok(Vec::new());
    }
    work.charge_steps(doc.connects.len().saturating_add(glue.len()))?;
    let anew: HashSet<(u32, bool)> = glue.iter().map(|g| (g.ord, g.start)).collect();
    let mut out = Vec::new();
    for c in doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet)) {
        let Some(row) = c.to_part.and_then(|part| part.checked_sub(100)).filter(|row| *row < 4) else { continue };
        let (Some(start), Some(ord)) = (end_named(c.from_cell.as_deref()), held.ordinal(c.from_sheet)) else { continue };
        if anew.contains(&(ord, start)) {
            continue;
        }
        // A group numbered by its sides now and by the fixed map in the file, or the other way round, or by other sides: the end is named by the id it has now.
        let id = side_id_changed(held, (&work.sides, doc.id), c.to_sheet, row);
        let target = if id.is_some() { held.ordinal(c.to_sheet) } else { flipped.get(&c.to_sheet).copied() };
        let Some(target) = target else { continue };
        out.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the connections of a page", max: out.len() as u64 })?;
        out.push(Renumber { ord, start, target, row, id });
    }
    Ok(out)
}

/// The glue id the row `row` of the shape `group` is named by now (`now`: the sides the save gives the groups of the page `page`, else the fixed map) when the file named it another way
/// (`held`: the sides its entry gave, else the fixed map): `None` when the two agree, as they do for every shape that is no group with its sides said.
fn side_id_changed(held: &PageShapes, (now, page): (&crate::write::GroupSides, u32), group: u32, row: u32) -> Option<u32> {
    let at = usize::try_from(row).ok()?;
    let fixed = || elements::shapes::glue_id(row, false);
    let was = held.sides(group).and_then(|sides| sides.get(at).copied()).unwrap_or_else(fixed);
    let is = now.get(&(page, group)).and_then(|sides| sides.get(at).copied()).unwrap_or_else(fixed);
    (was != is).then_some(is)
}

/// What a save does to the figure the group of `pair` draws itself ([`FaceEdit`]), whose element in the file is `file`: **nothing for a group that no cell of its own, of a group round it or
/// of the page changed** (a save with no edit writes the file's bytes), the element written again (or anew) from the model for one that changed and draws a figure now, and taken out for one that
/// changed and draws none. The group's cells are compared as a save compares a shape's ([`own::shape_change`]), its pose with the rest.
fn face_edit(
    pair: &Pair<'_>,
    (file, figure): (Option<u32>, Option<std::sync::Arc<diacraft_doc::Shape>>),
    work: &mut WriteWork,
) -> Result<Option<FaceEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let now = elements::groups::face_of(d, figure.as_deref());
    if file.is_none() && now.is_none() && elements::groups::words_of(d, figure.as_deref()).is_none() {
        return Ok(None);
    }
    let palette = |index: i64| pair.fills.palette(index);
    // The group's own text is no edit of the group's element (`own::shape_change` gives a group none): its words changing is a change of its face.
    let same = matches!(own::shape_change(b, d, false, &palette, &mut work.cells_compared, &mut work.memory_room), own::ShapeChange::Same)
        && crate::ext::text_same(b.text.as_ref(), d.text.as_ref());
    if same && !pair.pose_may_differ {
        return Ok(None);
    }
    // Words that no face can hold (a group whose frame has no size) are refused, and never dropped.
    if now.is_none() && elements::groups::words_of(d, figure.as_deref()).is_some() {
        return Err(WriteError::Unsupported(elements::groups::WORDS_GROUP_TEXT_NO_FACE));
    }
    Ok(Some(FaceEdit {
        group: pair.doc.ord,
        file,
        now: now.map(|face| FaceNow { group: std::sync::Arc::new(d.clone()), figure, outer: pair.doc.outer, outer_turn: pair.doc.outer_turn, face }),
    }))
}

/// What connectors are glued to of a shape of the file the model turned ([`TurnedGlue`]): `None` when its turn is the file's, or no connector is glued to a row of it. The
/// page's connections are put in `glued` by the shape they glue to once, on the first ask (one pass, counted), and each ask is then one look.
fn turned_glue(doc: &Page, pair: &Pair<'_>, glued: &mut Option<HashMap<u32, Vec<u32>>>, work: &mut WriteWork) -> Option<TurnedGlue> {
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let (old, new) = (own::pose_2d(b, &pair.base.outer)?, own::pose_2d(d, &pair.doc.outer)?);
    if old.lin.iter().zip(&new.lin).all(|(x, y)| (x - y).abs() <= 1e-9) {
        return None;
    }
    let map = glued.get_or_insert_with(|| {
        work.order_steps = work.order_steps.saturating_add(doc.connects.len() as u64);
        let mut map: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in &doc.connects {
            if let Some(row) = c.to_part.and_then(|p| p.checked_sub(100)) {
                map.entry(c.to_sheet).or_default().push(row);
            }
        }
        map
    });
    let rows = map.get(&pair.doc.id)?;
    let held = |row: u32| {
        b.sections
            .iter()
            .filter(|s| s.name.as_str() == "Connection")
            .flat_map(|s| s.rows.iter())
            .any(|r| r.ix == Some(row) && r.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue))
    };
    work.order_steps = work.order_steps.saturating_add(rows.len() as u64);
    let standard = rows.iter().any(|r| *r < 4);
    // The file turned the shape off the quarter turns: an outline's standard rows are on the box the turned outline takes up on the page.
    let off_axes = pair.base.own_turn.is_some_and(|t| off_the_quarter_turns(t.angle));
    let outline_turned = standard && off_axes && elements::shapes::AsRead::of(pair.base.shape).is_ok_and(|read| is_outline(&read.element));
    let glue = TurnedGlue { elements: rows.iter().any(|r| held(*r)), standard, outline_turned };
    (glue != TurnedGlue::default()).then_some(glue)
}

/// The `ID`s of the groups of the file whose frame is not the box of their members, **among the groups that this save changed something under**: a member (at any depth)
/// whose pose cells differ from the file's, a member the model took away, or the group's own pose cells. The file holds a group as its members and the reader gives the box
/// of them, so a group the model holds to a size (`LockCalcWH`, a margin) has a frame the file does not keep, which a member that moved or turned makes a different box from
/// the one the last save wrote (the frame is then off by what the member moved). A group that nothing under it changed is not looked at: a note said so when it was written,
/// and a page edited elsewhere says nothing of it. One pass over the page's nodes, last to first (a member comes after its group), each once, **counted in `steps`**; none
/// when nothing changed a pose or took a shape away. The boxes are the leaves' (a member group counts by its own members' box, carried by its own place, and not by its own
/// frame), as for a new group ([`crate::write::elements::groups::spans_inside`]); a group whose frame or whose members' are not numbers is no group to tell of (the comparison refuses what it
/// cannot write).
fn unkept_in_file(
    nodes: &Nodes<'_>,
    changes: &Changes<'_>,
    (page, file): (usize, &PageShapes),
    (figures, page_id): (&crate::write::GroupFigures, u32),
    work: &mut WriteWork,
) -> Vec<u32> {
    if !unkept::has_change(nodes, changes) {
        return Vec::new();
    }
    let n = nodes.doc.len();
    let (changed_own, deleted) = (changes.own, changes.deleted);
    // Something at or under a node changed: its own pose, or a shape the model took away from it.
    let mut below = vec![false; n];
    unkept::deleted_changes(nodes, deleted, &mut below);
    let mut inside = vec![elements::groups::Span::Empty; n];
    if changes.moved {
        unkept::moved_changes(nodes, changes.new, (&mut below, &mut inside), work);
    }
    unkept::fold_to_parents(nodes, (changed_own, &mut below), &mut inside, work);
    unkept::collect(nodes, (page, file), (figures, page_id), (changed_own, &below, &inside), work)
}

/// The connectors glued to a group of the page, to the group itself, as `(group, connector)` sorted and with no pair twice (a connector glued by both ends is one): for the
/// groups of the file in `nodes` and the new groups in `new`. One pass over the page's connections.
fn glued_to_groups(doc: &Page, nodes: &Nodes<'_>, new: &[NewShape]) -> Vec<(u32, u32)> {
    let groups: HashSet<u32> = nodes
        .doc
        .iter()
        .filter(|n| !n.shape.children.is_empty())
        .map(|n| n.id)
        .chain(new.iter().filter(|n| !n.shape.children.is_empty()).map(|n| n.shape.id))
        .collect();
    let mut out: Vec<(u32, u32)> = doc.connects.iter().filter(|c| groups.contains(&c.to_sheet)).map(|c| (c.to_sheet, c.from_sheet)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The ordinals of the baseline's modelled shapes the model no longer has.
fn deleted(nodes: &Nodes<'_>) -> Vec<u32> {
    let doc: HashSet<u32> = nodes.doc.iter().map(|n| n.ord).collect();
    let mut out: Vec<u32> = nodes.base.iter().map(|n| n.ord).filter(|o| !doc.contains(o)).collect();
    out.sort_unstable();
    out
}

/// The levels whose shapes the model has in another order than the baseline had them.
fn levels(nodes: &Nodes<'_>) -> Vec<Level> {
    let group = |list: &[Node<'_>]| {
        let mut by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
        for n in list {
            let parent = match n.home {
                Home::Page => 0,
                Home::File(ord) => ord,
                // A member of a new group is in no level of the file's.
                Home::New => continue,
            };
            by_parent.entry(parent).or_default().push(n.ord);
        }
        by_parent
    };
    let (was, now) = (group(&nodes.base), group(&nodes.doc));
    let mut out = Vec::new();
    for (parent, current) in &now {
        let Some(before) = was.get(parent) else { continue };
        let kept: HashSet<u32> = current.iter().copied().collect();
        let before: Vec<u32> = before.iter().copied().filter(|o| kept.contains(o)).collect();
        if before != *current {
            out.push(Level { parent: *parent, was: before, now: current.clone() });
        }
    }
    out.shared_sort_by_key(|l| l.parent);
    out
}

/// The end of a connector a connection is from: `Some(true)` for the begin (`BeginX`, `BeginY`), `Some(false)` for the end, `None` for any other cell.
pub(crate) fn end_named(from_cell: Option<&str>) -> Option<bool> {
    match from_cell {
        Some("BeginX" | "BeginY") => Some(true),
        Some("EndX" | "EndY") => Some(false),
        _ => None,
    }
}

/// What a connection is glued to, as `ToPart` says it: 3 for the whole shape, 100 and the row for a connection point. Any other part is no glue the file can say.
fn glue_part(to_part: Option<u32>) -> Option<u32> {
    to_part.filter(|part| *part == 3 || *part >= 100)
}

/// The ends of connectors of the file that the model glues otherwise than the file does, and the connections of the new connectors.
///
/// The model's connections that come from a connector the model made are that connector's own, written with it. The others are compared with the file's, **by the elements they join**
/// (the index maps a shape of the model to its element, and the file read again maps the baseline's shapes to theirs), end by end: an end whose connections are the file's is as it was;
/// one that has none now was taken off its shape (a shape the model deleted among them: its connector ends free); one that has one now, other than the file's, is glued to a new
/// place. **Two places for one end** (two rows for the begin that name different shapes or parts) is no glue the file can say and is refused in words. **A group of the file written anew**
/// (`replaced_groups`) is in `new_ids` although the index holds it: its element goes and another is made in its place, so an end glued to it is glued anew, to the new one (the file's connections are the model's even when only that changed).
///
/// The work is a pass over the model's connections and the file's, each end a look in an index made once, and **counted** in the page's steps.
fn glue_edits(
    doc: &Page,
    base: &Page,
    indexes: (&PageShapes, &PageShapes),
    deleted: &[u32],
    new_ids: &HashSet<u32>,
    work: &mut WriteWork,
) -> Result<GlueChanges, WriteError> {
    work.charge_steps(doc.connects.len())?;
    let new_connects: Vec<Connect> = doc.connects.iter().filter(|c| new_ids.contains(&c.from_sheet)).cloned().collect();
    let mine: Vec<&Connect> = doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet)).collect();
    let onto_new = mine.iter().any(|c| new_ids.contains(&c.to_sheet));
    if !onto_new && mine.len() == base.connects.len() && mine.iter().zip(base.connects.iter()).all(|(a, b)| *a == b) {
        return Ok((Vec::new(), new_connects));
    }
    work.charge_steps(mine.len().saturating_add(base.connects.len()).saturating_mul(2))?;
    let (held, fresh) = indexes;
    let now = glue::model_joins(held, new_ids, &mine)?;
    let before = glue::file_joins(fresh, base)?;
    let touched = glue::touched_ends(&now, &before, deleted)?;
    let (glued_now, glued_before) = glue::glued_ends(&now, &before, &touched)?;
    let out = glue::glued_edits(&touched, &glued_now, &glued_before)?;
    Ok((glue::begin_before_end(out), new_connects))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/compare/tests.rs"]
mod tests;
