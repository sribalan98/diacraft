//! New shapes and connectors: the markup the reader rebuilds a shape from (tier 1), and DiaCraft's data on the shape's own style for what that markup
//! cannot say (tier 2) ("add a connector").
//!
//! A 2-D shape is a `draw:custom-shape` with its frame, its layer ([`super::layers`]), its name from `NameU`, its text as `text:p` (empty when it has
//! none) and the 21600 view box with the path of its outline ([`super::geometry::new_outline`]), and new automatic graphic and paragraph styles
//! ([`crate::write::styling::styles::Names`]). A connector is a `draw:connector` with its style, layer, glue, ends and route in LibreOffice's form
//! A shape it names gets `xml:id` and `draw:id`, `id` and the next number after the file's largest, unless it has one. A picture is a
//! `draw:frame` holding a `draw:image` ([`super::picture`]; inline in a flat drawing), its rebuild predicted as a picture
//! frame's (`native::Native::picture`). New shapes are written in the model's order, in the same save as a reorder ([`crate::write::changes::plan`]).

mod args;
mod connector_text;
mod custom;
mod extension;
mod graphic_text;
mod kept_file;
mod line_text;
mod native_style;
mod new_shapes;
pub(in crate::write) mod objects;
mod picture_text;
mod segment;

pub(crate) use crate::write::model::shapes_as_read::entry_name_ok;
use args::{ConnectorText, LineText};

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Connect, Sheet};

pub(crate) use crate::write::model::shapes_as_read::{AsRead, HeadAttrs, held_graphic_names, holds_object_element, writes_kept_markup};

pub(in crate::write) use super::frame::Editor;
use super::own::{self, POSE_CELLS, PageTurn};
use super::picture::{WORDS_GLUE, XLINK_URI};
pub(in crate::write) use crate::ext::native;
use crate::ext::payload;
use crate::index::PageShapes;
use crate::ns::PRESENTATION as PRESENTATION_URI;
use crate::read::values::names::Ns;
use crate::read::{Affine, Placed};
pub(in crate::write) use crate::write::changes::compare::NewShape;
use crate::write::changes::compare::{
    GlueEdit, GlueTo, NamedPoint, PageDiff, PoseWas, WORDS_TURNED_GLUE, is_outline, off_the_quarter_turns, rows_ride, standard_point_moves,
    turn_or_flips_changed,
};
use crate::write::markup::kept::{Need, need_of};
use crate::write::markup::lengths::length_text;
use crate::write::markup::scan::{Fam, ScanPage};
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::escape_value;
use crate::write::splice::shapes::glue::ModelPoints;
use crate::write::splice::shapes::route;
use crate::write::styling::stylemap::{Op, StyleEdit, Val, static_cell};
use crate::write::styling::styles::Written;
use crate::write::{WriteError, markup, model, paragraphs, splice, styling};

/// The most markup of the file a new shape of the model path keeps and writes back, in bytes (a shape of a file holds a few hundred).
pub(in crate::write) const MOST_KEPT_PER_SHAPE: usize = 1 << 20;

/// The words of the refusal of the markup of a file that a new shape keeps past [`MOST_KEPT_PER_SHAPE`].
const WORDS_KEPT_BIG: &str =
    "a new shape that keeps more than 1 MiB of the markup of the file it was read from (its attributes and the elements kept whole)";

const TABLE_URI: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";

/// The words of the refusal of a connector glued to a shape whose id is empty: the reader reads `draw:end-shape=""`
/// as no shape, so the end would come back free.
const WORDS_ID_EMPTY: &str = "a connector glued to a shape whose id is empty (the file would read the glue as no shape's)";

/// The words of the refusal of a connector glued to a shape whose id an earlier shape of the page holds.
const WORDS_ID_HELD: &str =
    "a connector glued to a shape whose id an earlier shape of the page holds (the file would read it as glued to that shape)";

/// The words of the refusal of a new shape whose pin is not where its frame puts it.
pub(crate) const WORDS_PIN_DISAGREES: &str = "a new shape whose pin is not where its size and the place of its pin put the frame (its cells disagree, as when `Width` was set and `LocPinX`, which is half of it, was not calculated again): the file would read it with the frame's centre as its pin";

/// Cells a new connector may hold besides its pose and style: the route's kind and its triggers, which the reader gives every connector.
const CONNECTOR_CELLS: [&str; 4] = ["ShapeRouteStyle", "ConLineRouteExt", "BegTrigger", "EndTrigger"];

/// The cells of a connector the reader rebuilds from the file's own glue: their formulas name the shapes by the `ID`s the reader gives.
const GLUE_CELLS: [&str; 6] = ["BeginX", "BeginY", "EndX", "EndY", "BegTrigger", "EndTrigger"];

/// The outline written for a shape whose rows are not ones the writer writes as a path: a rectangle on the frame, which the shape's `Geometry`, carried
/// as tier 2, replaces when the file is read by DiaCraft.
const PLACEHOLDER_PATH: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z N";

/// The flags a `Geometry` section may hold beside its rows.
const SECTION_FLAGS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

/// The connection points ODF gives a frame: the four sides' middles.
const FRAME_POINTS: u32 = 4;

/// What a new shape of the model path writes of the markup it kept of the file it was read from ([`Editor::kept_markup`]), made before its element and taken by the function that
/// writes it.
#[derive(Debug, Default)]
pub(crate) struct KeptMarkup {
    /// The attributes for its start tag, checked: the name as kept, its value, and the namespace its prefix stands for (`None` for a name with no prefix, which is in no namespace).
    pub(in crate::write) attrs: Vec<(String, String, Option<String>)>,
    /// The declarations its start tag needs for them (prefix and URI): the place binds the prefix to another namespace than the one it was read in.
    declare: Vec<(String, String)>,
    /// The children kept whole, as text, each with the declarations it needs.
    pub(in crate::write) body: String,
    /// The children the ODF 1.4 schema puts **before a shape's text** (the glue points of 93 visits, and a title in 7, were written after it, which the schema
    /// refuses): an accessible title and description (`svg:title`, `svg:desc`), the event listeners (`office:event-listeners`) and the glue points (`draw:glue-point`), in the order
    /// the file had them, which is the schema's in a file it takes. A frame's are in `after`.
    pub(in crate::write) before: String,
    /// A picture frame's kept children that stood after the picture it shows in the file (`Placed::after` 1, which the reader gives a child after the shown one): another
    /// `draw:image` of the frame, written after the frame's own so that the pictures come in the order the file had them.
    behind: String,
    /// A frame's children that the standard puts after its content: its event listeners, its glue points, its title and description. A picture's own glue points go after
    /// its picture, and LibreOffice 26.8.2.2 drops one that comes before the picture (measured), gluing a connector that names it to the frame as a whole.
    pub(in crate::write) after: String,
    /// A custom shape's own `draw:enhanced-geometry`, as text, while its stamp matches and its namespaces are known.
    geometry: Option<String>,
    /// The colour of the sides of an extrusion the element written says, for the shape's style, and the fingerprints of its cells for DiaCraft's data.
    sides: Option<String>,
    extruded: Vec<crate::extrusion::Stamped>,
    /// The record of an extrusion that takes values from a theme, a master or a style sheet, for DiaCraft's data.
    record: Option<String>,
    /// A custom shape's kept words (`text:p`, `text:list`, `table:table`), written before its geometry, where ODF puts a custom shape's text.
    words: String,
    /// What a custom shape kept that ODF allows a custom shape nowhere (the markup of an object a stand-in is written for): carried in DiaCraft's data.
    carried: diacraft_doc::Kept,
    /// The title and the description the shape has (its own, or its master's: `.odg` has no masters), already in `before` or `after` as `svg:title` and `svg:desc`; what the reader gives back as
    /// rows of the `User` section, for the prediction of what DiaCraft's data has to carry (`native::Native::alt`).
    pub(in crate::write) alt: (String, String),
    /// A `draw:image` of the frame's kept children, written, is **the frame's own picture**: it names an entry of the model's that holds the picture's bytes (a carried object's replacement
    /// picture, which the model makes with the entry), so the frame needs no picture of its own ([`Editor::is_the_frames_picture`]). A kept image that is any other picture is another image of the frame.
    image: bool,
    /// A kept `draw:image` after the picture the frame shows is the PNG replacement of an SVG or WebP picture the file held: the frame needs no other.
    replacement: bool,
    /// Whether an image after the picture shown was met, so that only the first one is judged.
    replacement_seen: bool,
    /// Whether the rows of the shape are its own glue points, numbered from its first listed point (`diacraft:glue="own"`), for a shape that writes the geometry element its file held: `Some`
    /// exactly when that element is written ([`rows_are_own`]).
    glue_own: Option<bool>,
    /// The paragraphs a picture's `draw:image` held (the words LibreOffice draws on a picture, kept whole on its foreign data by the reader), as text, each with the declarations it
    /// needs: written back inside the `draw:image` the frame is written with.
    in_image: String,
    /// What it kept that is not written, for the note: attributes, and elements and other nodes.
    left_attrs: usize,
    left_elements: usize,
    /// What the shape held when it was read: the element it was read from, its style name, its units, its layer and its frame, which it is written back with
    /// while their stamps hold. `None` for a shape no `.odg` reader made.
    read: Option<AsRead>,
    /// The mirrors of the custom shape's geometry element as the file had it.
    read_mirrors: (bool, bool),
    /// Whether the shape's `Connection` rows are carried in DiaCraft's data for the pose it has now ([`rows_ride`]).
    pub(in crate::write) rows_ride: bool,
}

/// What a new custom shape a connector is glued to is, and what it keeps of its file's markup, found **before** the shapes are written: a connector names the glue point of
/// its target as the target's numbering says, and whether the target writes the geometry element its file held (which keeps the file's own glue ids) is known only once the markup is made.
/// The function that writes the shape takes this in place of making it again, so each is charged once.
struct Prepared {
    read: Option<AsRead>,
    refused: usize,
    kind: Kind,
    made: KeptMarkup,
}

/// The glue points a custom shape's geometry element lists that the reader makes rows of ([`listed_glue_points`]): how many, and where when the element says it plainly.
#[derive(Debug, Default, PartialEq)]
struct Listed {
    count: usize,
    shares: Option<Vec<(f64, f64)>>,
}

/// What the save wrote of a new shape, for the check of the bytes made: the attributes on its start tag, the paragraphs with the text each reads as,
/// and the attributes on its `draw:enhanced-geometry`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NewWrote {
    pub attrs: Vec<(Ns, &'static str)>,
    pub paras: Vec<(usize, String)>,
    pub kid: Vec<(Ns, &'static str)>,
    /// The outline written is a placeholder rectangle, because the shape's rows are not ones the writer writes as a path: the shape's `Geometry` is tier 2.
    pub outline_approximated: bool,
    /// What the shape carries as tier 2, when it carries any: the check of the bytes made reads the file back and compares what a shape carries with what was
    /// written (and nothing of what is written natively: the file's own markup is checked by the checks of its own).
    pub tier2: Option<std::sync::Arc<payload::Tier2>>,
    /// For a new group: the figure it draws itself was written as one more member of it (`groups::Face`), its first when `true` (behind the members) and its last when `false`.
    pub face: Option<bool>,
    /// For a new group with elements of the file in it: its end, after its members (its figure over them and its end tag). The text given for the shape is then its start
    /// tag and what goes before its members, and the plan puts the members between the two.
    pub tail: Option<String>,
}

/// What the writer knows of the page's new shapes when it writes one: the shapes that are named by glue or by a formula (they keep their `ID`s), the
/// `ID`s of all the new shapes, and the index of the shapes of the file.
pub(in crate::write) struct TierCtx<'a> {
    referenced: &'a HashSet<u32>,
    new_ids: &'a HashSet<u32>,
    held: &'a PageShapes,
    /// The ends of new connectors that are glued to a connector, by the connector they belong to: written free in the markup, with the glue in DiaCraft's data.
    onto: &'a HashMap<u32, Vec<payload::Glue>>,
    /// The shapes of the file that the save gives their `ID`s (`PageDiff::stamped`): a formula of a new shape may name them.
    stamped: &'a HashSet<u32>,
}

/// A shape a connector names: an element of the file, by its ordinal, or one this save makes, by its place among the new shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Target {
    Ord(u32),
    New(usize),
}

/// The names the shapes connectors are glued to are named by on one page, made as the connectors ask for them (`Editor::name_target`): by shape, the name each is named by; the shapes of the
/// file that had none and are given one (their element's ordinal and the id); the first holder of each name among the file's shapes and among the new ones, indexed when the first
/// connector asks; and the number the last id given has.
#[derive(Default)]
struct Names<'n> {
    ids: HashMap<Target, String>,
    to_write: Vec<(u32, String)>,
    holders: Option<HashMap<String, u32>>,
    new_holders: Option<HashMap<&'n str, usize>>,
    next_id: u64,
}

/// Which element a new shape is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum Kind {
    Custom,
    Line,
    Connector,
    /// A new group: a `draw:g` holding its members.
    Group,
    /// A `draw:frame` holding a picture inline: a new picture of a flat drawing.
    Picture,
    /// A shape read from a plain element of an `.odg` (`draw:rect`, `draw:ellipse`, `draw:polygon`, a text frame, ...), written as that element.
    Plain,
    /// A one-dimensional shape of a geometry of its own (a zigzag, a loop), written as the outline it draws: a `draw:polyline`, or a `draw:path` when a row is a curve, on the page
    /// ([`crate::write::splice::shapes::poly`]). Its frame, its ends and its geometry in their own axes are tier 2.
    Poly,
    /// A callout, a dimension line or a 3-D scene, written as its own element again from the element the shape holds (the bullet on objects written again).
    Object,
}

/// A kept element as it is written: its text, the namespace of its name, and the declarations put on it (prefix and URI).
type KeptText = (String, Option<String>, Vec<(String, String)>);

/// A shape's attributes as pairs of name and value.
type Attrs<'a> = Vec<(&'a str, &'a str)>;

/// A new shape's paragraphs: their text as the file holds it, whether the shape holds text, what each paragraph reads as, and the plain characters.
type Paragraphs = (String, bool, Vec<(usize, String)>, String, bool);

/// The text of a new element and what was written in it.
pub(in crate::write) type Element = (String, NewWrote);

/// What a new connector asks of the shapes it is glued to, by `ID`: the id it names each by, and the glue id of a row of each ([`glue_id`], or the row four on for a
/// shape whose rows are its own glue points).
type Targets<'a> = (&'a dyn Fn(u32) -> Option<String>, &'a dyn Fn(u32, u32) -> Option<u32>, &'a dyn Fn(u32) -> bool);

impl Editor<'_, '_> {
    /// The `style:name` of the style a new shape's automatic style names as its parent: the style sheet its three links name, by the name the
    /// file holds it under (`Editor::style_names`), and none for the root. A shape whose links name different style sheets is refused in words, as is one that names a style sheet
    /// the file cannot name (and a flat drawing has none to name: its styles are compared whole).
    pub(in crate::write) fn parent_of(&self, sheet: &Sheet) -> Result<Option<String>, WriteError> {
        let [line, fill, text] = [sheet.links.line, sheet.links.fill, sheet.links.text].map(|l| l.unwrap_or(0));
        if (line, fill, text) == (0, 0, 0) {
            return Ok(None);
        }
        if fill != line || text != line {
            return refuse("a new shape whose links name different style sheets (the file says one parent)");
        }
        self.style_names.get(&line).cloned().map(Some).ok_or(WriteError::Unsupported("a new shape on a style sheet whose name the file cannot say"))
    }

    /// The page's `ID` and the standard glue ids of its groups' rows that the caller gave ([`crate::write::WriteOptions::group_sides`]): none for a flat drawing, whose groups have no entry in a document file
    /// to say them in.
    pub(in crate::write) fn page_sides(&self, diff: &PageDiff) -> (Option<u32>, crate::write::GroupSides) {
        let sides = if self.flat { crate::write::GroupSides::default() } else { self.work.sides.clone() };
        (self.doc.pages.get(diff.page_at).map(|p| p.id), sides)
    }

    fn length(&self, inches: f64) -> Result<String, WriteError> {
        length_text(inches, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))
    }

    /// The ids of the elements of the file that a connector names, read from the tag: `xml:id`, else `draw:id`, **by the name the reader gives them** (a literal tab or
    /// line break is a space, [`TagEdit::read_text`]), which is the name a reference must hold for the reader to find the shape.
    fn id_of(&mut self, scan: &ScanPage, ord: u32) -> Result<Option<String>, WriteError> {
        let shape = scan.shape(ord).ok_or(WriteError::Mismatch("a shape the connector names is not in the part"))?;
        let tag = TagEdit::new(self.bytes, shape.open, shape.scope, self.work)?;
        let at = tag.find(&mut self.scopes, Ns::Xml, "id", self.work).or_else(|| tag.find(&mut self.scopes, Ns::Draw, "id", self.work));
        Ok(at.map(|a| tag.read_text(a)))
    }

    /// The shapes a new connector is glued to at a point whose rows are their own glue points, so that row *r* is glue id *r* + 4 (`diacraft:glue="own"`): a new custom
    /// shape or drawn line written so, and a shape of the file whose style says so (a drawing DiaCraft wrote); one look at the style of each shape of the file a new connector names. And the new custom
    /// shapes a connector is glued to, made ahead of their turn ([`Self::prepare_custom`]), by their place among the new shapes: whether one writes the geometry element its file
    /// held decides how its glue points are numbered, and the connector may stand before it in the page.
    fn glue_numbering(
        &mut self,
        scan: &ScanPage,
        news: &[NewShape],
        glued: &[(u32, u32)],
        target_of: &dyn Fn(u32) -> Result<Target, WriteError>,
    ) -> Result<(HashSet<u32>, HashMap<usize, Prepared>), WriteError> {
        let mut own_glue: HashSet<u32> = HashSet::new();
        let mut prepared: HashMap<usize, Prepared> = HashMap::new();
        let mut judged: HashSet<u32> = HashSet::new();
        // `glued` is each connection's shape and part (`ToPart`): a connection to a connection point (100 and the row) is numbered by the shape it goes to.
        for &(to_sheet, _) in glued.iter().filter(|(_, part)| *part >= 100) {
            if !judged.insert(to_sheet) {
                continue;
            }
            let own = match target_of(to_sheet)? {
                Target::New(i) => match news.get(i) {
                    Some(t) if t.shape.children.is_empty() && !is_new_picture(&t.shape) && t.shape.sheet.cell("BeginX").is_none() => {
                        let made = self.prepare_custom(t, scan)?;
                        // A shape written as the plain element it was read from has no glue points of its own to write.
                        let own = made.kind == Kind::Custom
                            && match (made.made.geometry.as_ref(), made.made.glue_own) {
                                (Some(_), Some(own)) => own,
                                _ => rows_are_own(&t.shape.sheet, None),
                            };
                        prepared.insert(i, made);
                        own
                    }
                    // A line a drawing tool made says its rows as its own glue points.
                    Some(t) => drawn_line_glue(t).is_some(),
                    None => false,
                },
                Target::Ord(o) => self.file_glue_own(scan, o)?,
            };
            if own {
                own_glue.insert(to_sheet);
            }
        }
        Ok((own_glue, prepared))
    }

    /// What a new custom shape held when an `.odg` reader made it and what it keeps of its file's markup, made ahead of its turn in [`Self::new_shapes`] for a shape a connector is glued
    /// to: the same two steps the loop takes for each shape ([`Self::as_read_kind`], [`Self::kept_markup`]), kept for the loop to take, so that each is charged once.
    fn prepare_custom(&mut self, n: &NewShape, scan: &ScanPage) -> Result<Prepared, WriteError> {
        let pfx = markup::emit::Pfx::of(&mut self.scopes, scan.scope, self.work);
        let (read, refused, kind) = self.as_read_kind(n, Kind::Custom)?;
        let frame = read.as_ref().is_some_and(|r| r.element == "frame");
        let made = self.kept_markup(n, (kind, frame), scan, &pfx, read.as_ref())?;
        Ok(Prepared { read, refused, kind, made })
    }

    /// Whether the shape element `ord` of the file is a custom shape or a line whose automatic style says its rows start at 0 with its first glue point of its own (`diacraft:glue="own"`):
    /// a shape DiaCraft wrote so, read back. One look at its start tag and at its style's graphic properties.
    pub(in crate::write) fn file_glue_own(&mut self, scan: &ScanPage, ord: u32) -> Result<bool, WriteError> {
        let Some(shape) = scan.shape(ord) else { return Ok(false) };
        if !matches!(shape.kind, markup::scan::Kind::Custom | markup::scan::Kind::Line) {
            return Ok(false);
        }
        let tag = TagEdit::new(self.bytes, shape.open, shape.scope, self.work)?;
        let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "style-name", self.work) else { return Ok(false) };
        let name = tag.text(at);
        let props = self.book.as_ref().and_then(|b| b.find_def(&name, Fam::Graphic).and_then(|i| b.defs.get(i))).and_then(|d| d.props[0]);
        let Some(props) = props else { return Ok(false) };
        let graphic = TagEdit::new(self.bytes, props.open, props.scope, self.work)?;
        Ok(graphic.find(&mut self.scopes, Ns::Diacraft, "glue", self.work).is_some_and(|a| graphic.text(a) == "own"))
    }

    /// The largest number among the ids of the form `id` and digits (`xml:id` and `draw:id`) that the shapes of the model hold, groups' members included: a walk of every page with a stack of its
    /// own, a step for each shape.
    fn largest_held_id(&mut self) -> Result<u64, WriteError> {
        let doc = self.doc;
        let mut best = 0u64;
        for page in doc.pages.iter() {
            let mut stack: Vec<&diacraft_doc::Shape> = Vec::new();
            stack
                .try_reserve(page.shapes.len())
                .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's shapes", max: page.shapes.len() as u64 })?;
            stack.extend(page.shapes.iter().map(|s| &**s));
            while let Some(shape) = stack.pop() {
                self.work.charge_steps(1)?;
                if let Some(data) = shape.ext.get() {
                    for name in ["xml:id", "draw:id"] {
                        if let Some(number) = data.odf.kept.raw.get(name).and_then(id_number) {
                            best = best.max(number);
                        }
                    }
                }
                stack
                    .try_reserve(shape.children.len())
                    .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's shapes", max: shape.children.len() as u64 })?;
                stack.extend(shape.children.iter().map(|c| &**c));
            }
        }
        Ok(best)
    }

    /// The name a connector gives the new shape `at` of `news`: **the id the shape holds** (the model path writes the ids a shape was read with), or a fresh `id<n>` above the
    /// largest (`next_id`, which only grows). A shape of the file keeps the id it was read with, and a connector names it by that. The reader resolves a name to the first shape of the page that
    /// holds it, and an empty name to none: a connector glued to a shape that is not the first holder of its id, or whose id is empty, would read back glued to another shape, or to none, and is
    /// refused in the words of the file's own shapes. `holders` is the first new shape that holds each name, made when the first connector is glued to a shape that holds one (a step for each
    /// shape).
    fn new_target_id<'n>(
        &mut self,
        news: &'n [NewShape],
        at: usize,
        holders: &mut Option<HashMap<&'n str, usize>>,
        next_id: &mut u64,
    ) -> Result<String, WriteError> {
        let legacy = self.legacy;
        let held = news.get(at).filter(|_| self.work.model_path).and_then(|t| held_name(&t.shape, legacy));
        let Some(name) = held else {
            *next_id = next_id.saturating_add(1);
            return Ok(format!("id{next_id}"));
        };
        if name.is_empty() {
            return refuse(WORDS_ID_EMPTY);
        }
        if holders.is_none() {
            self.work.charge_steps(news.len())?;
            let mut first: HashMap<&'n str, usize> = HashMap::new();
            first
                .try_reserve(news.len())
                .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's new shapes", max: news.len() as u64 })?;
            for (place, t) in news.iter().enumerate() {
                if let Some(held) = held_name(&t.shape, legacy) {
                    first.entry(held).or_insert(place);
                }
            }
            *holders = Some(first);
        }
        if holders.as_ref().and_then(|first| first.get(name)).copied() != Some(at) {
            return refuse(WORDS_ID_HELD);
        }
        self.work.charge_copy(name.len(), self.limits)?;
        Ok(name.to_owned())
    }

    /// Names the shape `target`, once for the page: the name the reader finds it by. A shape of the file keeps its own (`xml:id`, else `draw:id`), and one that has none is given an id of the form
    /// `id` and a number above every one the part holds (`to_write` lists it, for its element is given the attributes). A shape that is not the first holder of its name on the page, or whose
    /// name is empty, is refused in words: the reader would read a connector glued to it as glued to the first holder, or to none. A new shape is named by [`Self::new_target_id`].
    fn name_target<'n>(&mut self, scan: &ScanPage, news: &'n [NewShape], target: Target, names: &mut Names<'n>) -> Result<(), WriteError> {
        if names.ids.contains_key(&target) {
            return Ok(());
        }
        let value = match target {
            Target::Ord(o) => match self.id_of(scan, o)? {
                // The reader resolves a name to the first shape of the page that holds it (`read::shapes::number`): a connector that names an id another
                // shape holds first would read back glued to that shape. No spec says what to write for such a shape, so the save is refused in words.
                // An id that is empty names no shape to the reader (`read::connectors::end_of`): refused in words.
                Some(existing) if existing.is_empty() => return refuse(WORDS_ID_EMPTY),
                Some(existing) if self.first_holder(scan, &existing, &mut names.holders)? != Some(o) => return refuse(WORDS_ID_HELD),
                Some(existing) => existing,
                None => {
                    names.next_id = names.next_id.saturating_add(1);
                    let made = format!("id{}", names.next_id);
                    names
                        .to_write
                        .try_reserve(1)
                        .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's shapes", max: names.to_write.len() as u64 })?;
                    names.to_write.push((o, made.clone()));
                    made
                }
            },
            Target::New(i) => self.new_target_id(news, i, &mut names.new_holders, &mut names.next_id)?,
        };
        names.ids.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the names of a page's shapes", max: names.ids.len() as u64 })?;
        names.ids.insert(target, value);
        Ok(())
    }

    /// The ordinal of the first shape element of the page, in the reader's order, whose `xml:id` (else `draw:id`) is `id`: what the reader resolves a connector's
    /// reference to. The page's ids are read once, into `holders`, the first time one is asked (one look at each shape's start tag, counted as the others are).
    fn first_holder(&mut self, scan: &ScanPage, id: &str, holders: &mut Option<HashMap<String, u32>>) -> Result<Option<u32>, WriteError> {
        if holders.is_none() {
            let mut first: HashMap<String, u32> = HashMap::new();
            first
                .try_reserve(scan.shapes.len())
                .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's shapes", max: scan.shapes.len() as u64 })?;
            for at in 0..scan.shapes.len() {
                let ord = u32::try_from(at + 1).unwrap_or(u32::MAX);
                if let Some(name) = self.id_of(scan, ord)? {
                    first.entry(name).or_insert(ord);
                }
            }
            *holders = Some(first);
        }
        Ok(holders.as_ref().and_then(|first| first.get(id).copied()))
    }

    /// Writes the glue of the connectors of the file that the model changed: each end glued to a shape now names it, and the point of it, as a new connector's end does.
    /// **An end glued to a connector is written free**: the markup names nothing, and the end keeps the place its cells give it.
    fn write_glued_now(
        &mut self,
        scan: &ScanPage,
        glued_now: &[(GlueEdit, GlueTo)],
        (names, glue_of, is_connector_target): Targets<'_>,
    ) -> Result<(), WriteError> {
        for (edit, to) in glued_now {
            let shape = scan.shape(edit.ord).ok_or(WriteError::Mismatch("a connector the model glued is not in the part"))?;
            let name = names(to.target).ok_or(WriteError::Unsupported("a connector glued to a shape the writer cannot name"))?;
            let point = match to.part {
                3 => None,
                part if part >= 100 => Some(
                    glue_of(to.target, part - 100)
                        .ok_or(WriteError::Unsupported("a connector glued to a connection point past the ones a shape can hold"))?,
                ),
                _ => return refuse("a connection of a kind the writer does not know"),
            };
            if is_connector_target(to.target) && to.part >= 100 {
                self.unglue(shape, edit.start)?;
                continue;
            }
            self.write_glue_end(shape, edit.start, &name, point)?;
        }
        Ok(())
    }

    /// The shapes of the file glued to whose element says no flips of its own, by `ID`: their standard points are named by place (R38 under the bullet on flips, item 6).
    fn placed_targets(
        &mut self,
        scan: &ScanPage,
        diff: &PageDiff,
        target_of: &impl Fn(u32) -> Result<Target, WriteError>,
    ) -> Result<HashMap<u32, Placed>, WriteError> {
        let mut placed: HashMap<u32, Placed> = HashMap::new();
        for (&c, &flips) in &diff.target_flips {
            if let Ok(Target::Ord(o)) = target_of(c)
                && let Some(shape) = scan.shape(o)
                && let Some(found) = self.placed_glue(shape, flips)?
            {
                placed.insert(c, found);
            }
        }
        Ok(placed)
    }

    /// Writes the new shapes of a page: their styles at the end of `office:automatic-styles` and the elements where `diff` puts them. Gives, for
    /// each new shape, the attributes written on its start tag, which the check of the bytes made reads back.
    ///
    /// **Nothing is put into the part here**: the text of each new element is given back with what was written in it, and the caller puts each where the
    /// page's order says (`plan::place_new`), in the order the model has them. `zs` is the `draw:z-index` each new shape is written with, when the page's
    /// shapes carry the attribute (ownership R8: written on a new top-level shape when the page's shapes carry it).
    pub(crate) fn new_shapes(
        &mut self,
        scan: &ScanPage,
        diff: &PageDiff,
        held: &PageShapes,
        zs: &[Option<i64>],
    ) -> Result<(Vec<String>, Vec<NewWrote>), WriteError> {
        new_shapes::write(self, scan, diff, held, zs)
    }

    /// A new group's element holds its members: the members come after it in the list, so from the last to the first each group takes the text of its own members
    /// (which are made by then, a member that is a group having taken its own), and they have none of their own to put. **A group with elements of the file in it** (a member of
    /// the file, or a new group in it that has one) keeps its start and its end apart ([`NewWrote::tail`]), and the plan puts its members between them.
    fn close_new_groups(
        &mut self,
        (news, members_of): (&[NewShape], &[Vec<usize>]),
        (texts, wrote_all): (&mut [String], &mut [NewWrote]),
        (diff, scan): (&PageDiff, &ScanPage),
    ) -> Result<(), WriteError> {
        let mut split = vec![false; news.len()];
        for (k, n) in news.iter().enumerate().rev() {
            if n.shape.children.is_empty() {
                continue;
            }
            let mut inside = String::new();
            let own = members_of.get(k).map_or(&[][..], Vec::as_slice);
            self.work.group_members = self.work.group_members.saturating_add(own.len() as u64);
            let held_members = own.len() != n.shape.children.len() || own.iter().any(|m| split.get(*m).copied().unwrap_or(false));
            if let Some(slot) = split.get_mut(k) {
                *slot = held_members;
            }
            if !held_members {
                for &m in own {
                    inside.push_str(&std::mem::take(texts.get_mut(m).ok_or(WriteError::Mismatch("a new group has a member that is not made"))?));
                }
            }
            let open = std::mem::take(texts.get_mut(k).ok_or(WriteError::Mismatch("a new group is not made"))?);
            let pfx = markup::emit::Pfx::of(&mut self.scopes, scope_of_new(n, scan), self.work);
            // A group's title and description are its first children, before its members; its rows are carried by the document file's entry of it.
            let (alt, _) = self.alt_elements(n, &pfx)?;
            // **The figure the group draws itself is one more member**: first behind the members, last over them.
            let (before, after) = self.new_face(n, (diff, scan), &pfx, wrote_all.get_mut(k))?;
            let end = format!("{after}</{}:g>", pfx.draw);
            let whole = if held_members {
                let head = format!("{open}{alt}{before}");
                self.work.charge_copy(head.len().saturating_add(end.len()), self.limits)?;
                if let Some(wrote) = wrote_all.get_mut(k) {
                    wrote.tail = Some(end);
                }
                head
            } else {
                let whole = format!("{open}{alt}{before}{inside}{end}");
                self.work.charge_copy(whole.len().saturating_sub(inside.len()), self.limits)?;
                whole
            };
            if let Some(slot) = texts.get_mut(k) {
                *slot = whole;
            }
        }
        Ok(())
    }

    /// **A callout, a dimension line, a 3-D scene or a form control written as the custom shape or the line that stands in its place says so** (item 4 of the bullet on
    /// objects written again): LibreOffice draws a plain shape in its place.
    fn note_stand_in(&mut self, n: &NewShape, kind: Kind, page: usize) {
        if kind != Kind::Object
            && (crate::write::model::shapes_as_read::holds_object_element(&n.shape) || crate::write::model::shapes_as_read::is_form_control(&n.shape))
        {
            self.notes.push(crate::SaveNote::ObjectStandIn { page, shape: n.shape.id });
        }
    }

    /// The new drawn lines whose points no `draw:glue-point` can say ([`drawn_line_glue`]), by the shape's place in the list: an end glued to one is written free. The points of the others are charged.
    fn unnamed_lines(&mut self, news: &[NewShape]) -> Result<HashSet<usize>, WriteError> {
        let mut unnamed: HashSet<usize> = HashSet::new();
        for (i, n) in news.iter().enumerate().filter(|(_, n)| is_drawn_line(n)) {
            match drawn_line_glue(n) {
                Some((points, _)) => self.work.charge_steps(points.len())?,
                None => {
                    unnamed.insert(i);
                }
            }
        }
        Ok(unnamed)
    }

    /// The `ID`s of the new shapes an end of a connector of the file may be glued to as to a connector, found before the elements of the file are written: the save carries the glue of such an
    /// end in the data of the connector of the file (`Tier2Edit::onto`), which is written with its style.
    pub(crate) fn connector_targets(&mut self, diff: &PageDiff) -> Result<HashSet<u32>, WriteError> {
        let news = &diff.new;
        let mut by_connector: HashMap<u32, Vec<&Connect>> = HashMap::new();
        for c in &diff.new_connects {
            by_connector.entry(c.from_sheet).or_default().push(c);
        }
        let polys = self.polys_of(news, diff, &by_connector)?;
        let unnamed_lines = self.unnamed_lines(news)?;
        Ok(news
            .iter()
            .enumerate()
            .filter(|(i, _)| is_connector_new(news, *i, (&polys, &unnamed_lines), &by_connector))
            .map(|(_, n)| n.shape.id)
            .collect())
    }

    /// The new shapes written as the outline they draw ([`Self::poly_of`]), by the shape's place in the list: **none for a segment glued at an end** (a polyline
    /// has no glue another program keeps, so it is a connector, [`Self::connector_text`]).
    fn polys_of(
        &mut self,
        news: &[NewShape],
        diff: &PageDiff,
        by_connector: &HashMap<u32, Vec<&Connect>>,
    ) -> Result<Vec<Option<splice::shapes::poly::Placed>>, WriteError> {
        let mut polys: Vec<Option<splice::shapes::poly::Placed>> = Vec::new();
        polys.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
        for n in news {
            let glued = by_connector.get(&n.shape.id).is_some_and(|own| !own.is_empty());
            polys.push(if glued { None } else { self.poly_of(n, diff)? });
        }
        Ok(polys)
    }

    /// The route of a new one-dimensional shape **of a geometry of its own**, on the page ([`crate::write::splice::shapes::poly`]); `None` for any other shape. **Only a segment that is not routed**: its route
    /// cells are none, or the fixed geometry's (`ShapeRouteStyle` 16, the style the master of such a figure holds, which a reroute leaves alone, with `ConLineRouteExt` beside it 1 when there is
    /// one: the appearance the engine gives it); that is no group and no picture; and whose geometry is more than the plain line between its ends and is lines and cubic curves of one section (the
    /// points [`crate::write::splice::shapes::poly::outline_of`] takes: lines, cubic curves and arcs, a closed area among them). It may be a member of a group (its points are put on the page by the
    /// groups around it). The rows looked at are charged.
    fn own_route(&mut self, n: &NewShape) -> Result<Option<splice::shapes::poly::Outline>, WriteError> {
        let sheet = &*n.shape.sheet;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        // A route cell is no mark of a fixed figure unless it is the fixed geometry's own number (`ConLineRouteExt` beside it, when there is one, is the appearance the engine gives it).
        let fixed_or_unrouted = match (sheet.cell("ShapeRouteStyle"), sheet.cell("ConLineRouteExt")) {
            (None, None) => true,
            (Some(_), other) => number("ShapeRouteStyle") == Some(16.0) && other.is_none_or(|_| number("ConLineRouteExt") == Some(1.0)),
            (None, Some(_)) => false,
        };
        let plain = is_line_outline(sheet) || is_drawn_line_outline(sheet);
        if !fixed_or_unrouted || sheet.cell("BeginX").is_none() || !n.shape.children.is_empty() || is_new_picture(&n.shape) || plain {
            return Ok(None);
        }
        let mut steps: u64 = 0;
        let route = splice::shapes::poly::outline_of(sheet, &n.outer, &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(route)
    }

    /// Where a new one-dimensional shape of a geometry of its own is written as the outline it draws, and what that is ([`crate::write::splice::shapes::poly`]); `None` for any other shape, which is
    /// written as it otherwise is. **A segment of [`Self::own_route`] that is on the page's top level** (a member of a group is measured from the group) **and is glued at no end** (the caller leaves a
    /// glued one out: a polyline has no glue another program keeps, so it is a connector).
    fn poly_of(&mut self, n: &NewShape, diff: &PageDiff) -> Result<Option<splice::shapes::poly::Placed>, WriteError> {
        if n.parent.is_some() || n.in_group.is_some() || n.outer != Affine::IDENTITY {
            return Ok(None);
        }
        Ok(self.own_route(n)?.and_then(|outline| splice::shapes::poly::placed(&outline.segs, outline.filled, diff.height)))
    }

    /// The text of a new shape from the model (the model path only: a save into a file writes a new shape's text as plain characters and carries the rest), for a shape that has text
    /// in its element: a 2-D shape, a line or a connector.
    fn rich_text_of(
        &mut self,
        n: &NewShape,
        kind: Kind,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
        page_at: usize,
        fitted: bool,
    ) -> Result<Option<model::text_model::Rich>, WriteError> {
        if self.work.model_path && matches!(kind, Kind::Custom | Kind::Line | Kind::Connector | Kind::Plain | Kind::Poly) {
            return self.rich_text(&n.shape, page, pfx, page_at, fitted.then_some(&n.at));
        }
        Ok(None)
    }

    /// A frame has the four connection points ODF gives every shape, and no other this path writes from the rows: a connector glued to a later row of a new picture is
    /// refused in words, **but for a row a `draw:glue-point` of the file made and that is unchanged, on the model path**, which writes that element back with the picture's kept
    /// markup, so the file names the point and the reader makes the row of it again (an end glued to a frame's own glue point follows it).
    fn check_picture_glue(
        &mut self,
        news: &[NewShape],
        new_at: &HashMap<u32, usize>,
        connects: &[Connect],
        file_glue: impl Iterator<Item = GlueTo>,
    ) -> Result<(), WriteError> {
        let pictures: HashSet<u32> = news.iter().filter(|n| is_new_picture(&n.shape)).map(|n| n.shape.id).collect();
        let past: Vec<(u32, u32)> = connects
            .iter()
            .filter(|c| pictures.contains(&c.to_sheet))
            .filter_map(|c| Some((c.to_sheet, past_frame_point(c.to_part)?)))
            .chain(file_glue.filter(|to| pictures.contains(&to.target)).filter_map(|to| Some((to.target, past_frame_point(Some(to.part))?))))
            .collect();
        if past.is_empty() {
            return Ok(());
        }
        let kept = if self.work.model_path { self.held_glue_rows(news, new_at, &past)? } else { HashSet::new() };
        if past.iter().any(|at| !kept.contains(at)) {
            return refuse(WORDS_GLUE);
        }
        Ok(())
    }

    /// The rows among `wanted` (a new shape's `ID` and a row's `IX`) that a `draw:glue-point` of the file made and that are unchanged since (the element held beside the row has the
    /// row's stamp): the model path writes such an element back with the shape's kept markup ([`Self::kept_markup`]), so the file names the point. Each shape named is walked
    /// once, its rows charged as steps.
    fn held_glue_rows(&mut self, news: &[NewShape], new_at: &HashMap<u32, usize>, wanted: &[(u32, u32)]) -> Result<HashSet<(u32, u32)>, WriteError> {
        let shapes: HashSet<u32> = wanted.iter().map(|(id, _)| *id).collect();
        let mut out = HashSet::new();
        for id in shapes {
            let Some(n) = new_at.get(&id).and_then(|i| news.get(*i)) else { continue };
            for section in n.shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection") {
                self.work.charge_steps(section.rows.len())?;
                for row in &section.rows {
                    let held = row.ext.get().and_then(|e| e.odf.held.as_ref());
                    if let (Some(ix), Some(h)) = (row.ix, held)
                        && h.group == diacraft_doc::HeldGroup::Glue
                        && h.stamp == Some(diacraft_doc::stamp_row(row))
                    {
                        out.insert((id, ix));
                    }
                }
            }
        }
        Ok(out)
    }

    /// What a new shape of the **model path** writes of the markup of the file it was read from, which it keeps in its `odf` slot: the attributes the writer does not write
    /// itself, for the start tag ([`Editor::kept_tag`] puts them on it), the children kept whole, for the end, and a custom shape's own
    /// geometry element while its stamp matches. **A save into a file writes none of it** (it says what it left out: [`unwritten`]). What the writer writes in another form
    /// is left out (its own names, ids, `draw:z-index`, the declarations, and a custom shape's geometry element, by its namespace). What a shape keeps comes to at most
    /// [`MOST_KEPT_PER_SHAPE`] bytes of markup: one past it is refused in words.
    ///
    /// **What XML and its namespaces cannot hold is never written**: a name that is no qualified name, or a value with a character
    /// XML 1.0 does not allow, is refused in words. **A prefix is written only where it stands for the namespace the markup was read in** ([`crate::write::markup::kept`]): the one the element
    /// that holds the pages binds it to; a place that binds it otherwise gets a declaration of its own on the markup, and markup whose namespace the model does not know (a prefix the
    /// file bound on the shape's own element, or that only a sibling's kept element declares) is left out and counted for the note.
    fn kept_markup(
        &mut self,
        n: &NewShape,
        (kind, frame): (Kind, bool),
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
        read: Option<&AsRead>,
    ) -> Result<KeptMarkup, WriteError> {
        let mut out = self.kept_markup_of_file(n, (kind, frame), page, pfx, read)?;
        self.put_alt_text(&mut out, n, frame, pfx)?;
        Ok(out)
    }

    /// The new shape's alt text as the elements `svg:title` and `svg:desc`: **before the shape's text** and the other children the schema puts before it
    /// for a shape, after the frame's content and its event listeners and glue points for a frame. The texts are the shape's **effective** ones, its master's where it has none of its own
    /// (`.odg` has no masters), written as they are, escaped, and in any save: a new shape of the model path and one put into a file.
    fn put_alt_text(&mut self, out: &mut KeptMarkup, n: &NewShape, frame: bool, pfx: &markup::emit::Pfx) -> Result<(), WriteError> {
        let (text, texts) = self.alt_elements(n, pfx)?;
        if frame {
            out.after.push_str(&text);
        } else {
            out.before.insert_str(0, &text);
        }
        out.alt = texts;
        Ok(())
    }

    /// The elements `svg:title` and `svg:desc` of a new shape's effective texts, and the texts: the markup and the title and the description it says (empty for none).
    fn alt_elements(&mut self, n: &NewShape, pfx: &markup::emit::Pfx) -> Result<(String, (String, String)), WriteError> {
        let (title, description) = {
            let found = diacraft_doc::alt_text::read(&self.resolver, &diacraft_doc::SheetRef::Shape(n.at.clone()));
            (found.title.text.to_owned(), found.description.text.to_owned())
        };
        let mut text = String::new();
        if title.is_empty() && description.is_empty() {
            return Ok((text, (title, description)));
        }
        self.work.charge_steps(1 + (title.len() + description.len()) / 4096)?;
        for (local, value) in [("title", &title), ("desc", &description)] {
            if !value.is_empty() {
                text.push_str(&splice::shapes::alt::element(&pfx.svg, local, value)?);
            }
        }
        Ok((text, (title, description)))
    }

    /// The paragraphs of a picture's `draw:image`, each written as a child kept whole is, with the declarations it needs; one whose namespaces are not known is left out and
    /// counted. Bounded and counted as the shape's own children are.
    fn kept_in_image(&mut self, n: &NewShape, page: &ScanPage, pfx: &markup::emit::Pfx, out: &mut KeptMarkup) -> Result<(), WriteError> {
        let Some(held) = n.shape.foreign.as_deref().and_then(|f| f.ext.get()).filter(|held| !held.odf.kept.is_empty()) else { return Ok(()) };
        let nodes: Vec<&diacraft_doc::RawNode> = held.odf.kept.iter().map(|placed| &placed.node).collect();
        self.work.charge_steps(nodes.len())?;
        if !model::bounded(nodes.iter().copied(), MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(WORDS_KEPT_BIG));
        }
        for node in nodes {
            let diacraft_doc::RawNode::Element(el) = node else {
                out.left_elements = out.left_elements.saturating_add(1);
                continue;
            };
            match self.kept_element(el, page, pfx)? {
                Some((text, _)) => out.in_image.push_str(&text),
                None => out.left_elements = out.left_elements.saturating_add(1),
            }
        }
        Ok(())
    }

    /// [`Editor::kept_markup`] without the alt text: what the shape keeps of the markup of the file it was read from.
    fn kept_markup_of_file(
        &mut self,
        n: &NewShape,
        (kind, frame): (Kind, bool),
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
        read: Option<&AsRead>,
    ) -> Result<KeptMarkup, WriteError> {
        kept_file::kept_markup_of_file(self, n, (kind, frame), page, pfx, read)
    }

    /// **An attribute kept on a shape written as a custom shape that ODF allows no custom shape** ([`custom_takes_attribute`]) is carried in DiaCraft's data, `locals`
    /// the namespaces the reader kept for prefixes and `size` the bytes kept of the shape so far. Gives whether the attribute `name` is taken care of: carried, or left out as one whose
    /// namespace is not known.
    fn carry_attribute(
        &self,
        kind: Kind,
        (name, value): (&str, &str),
        locals: &HashMap<&str, &str>,
        (page, pfx): (&ScanPage, &markup::emit::Pfx),
        (out, size): (&mut KeptMarkup, &mut usize),
    ) -> Result<bool, WriteError> {
        if kind != Kind::Custom {
            return Ok(false);
        }
        let bound = match name.split_once(':') {
            None => None,
            Some((prefix, _)) => match self.need(page, prefix, pfx, (true, locals.get(prefix).copied())) {
                Need::Bound(uri) => Some((uri, None)),
                Need::Declare(uri) => Some((uri.clone(), Some((prefix, uri)))),
                Need::Unknown => {
                    out.left_attrs = out.left_attrs.saturating_add(1);
                    return Ok(true);
                }
            },
        };
        if custom_takes_attribute(bound.as_ref().map(|(uri, _)| uri.as_str()), local_of(name)) {
            return Ok(false);
        }
        *size = size.saturating_add(name.len()).saturating_add(value.len());
        if *size > MOST_KEPT_PER_SHAPE {
            return refuse(WORDS_KEPT_BIG);
        }
        // (A prefix the place does not bind is declared beside the attribute, as the shape's own tag would declare it.)
        if let Some((prefix, uri)) = bound.and_then(|(_, declare)| declare) {
            let declaration = format!("xmlns:{prefix}");
            if out.carried.raw.get(&declaration).is_none() {
                out.carried.raw.push(&declaration, &uri);
            }
        }
        out.carried.raw.push(name, value);
        Ok(true)
    }

    /// A custom shape's own `draw:enhanced-geometry` `el`, written back while its namespaces are known (else the outline is made again from the rows, as for an edited one), into `out`; its
    /// handles say their place as ODF 1.4 asks, the version the part says. **A shape whose rows are its own glue points lists every row again** (as the splice
    /// writes it): the element it kept lists the points its file had, and the session may have added rows or moved one. Gives the row the glue point elements start at (past the four standard
    /// ones and the points the geometry lists), `None` for a shape whose rows are its own, which has none, and for a geometry that is not written.
    fn held_geometry_markup(
        &mut self,
        el: &diacraft_doc::RawElement,
        (n, style): (&NewShape, Option<&str>),
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
        out: &mut KeptMarkup,
    ) -> Result<Option<usize>, WriteError> {
        let stated = handles_of_1_4(el);
        let el = stated.as_ref().unwrap_or(el);
        let listed = listed_glue_points(el);
        let own = rows_are_own(&n.shape.sheet, Some(&listed));
        self.work.charge_steps(listed.count)?;
        let relisted = if own { splice::shapes::glue::relisted(el, &n.shape.sheet) } else { None };
        let el = relisted.as_ref().map_or(el, |(element, _)| element);
        // **The element says the mirrors and the text turn the shape has now**: its stamp covers the rows and the equations, not the flips the session may have given the shape
        // since the file was read, which the reader gives back from the mirrors the element says.
        let flipped = self.mirrors_made(el, n)?;
        let el = flipped.as_ref().unwrap_or(el);
        // **And the extrusion its effect cells make now**: an element whose cells did not change is written as it was.
        let extruded = self.held_extrusion(el, n, style, page, pfx)?;
        let el = extruded.element.as_ref().unwrap_or(el);
        out.geometry = match self.kept_element(el, page, pfx) {
            Ok(found) => found.map(|(text, _)| text),
            Err(WriteError::Unsupported(_)) => None,
            Err(other) => return Err(other),
        };
        out.glue_own = Some(own);
        if out.geometry.is_some() {
            (out.sides, out.extruded, out.record) = (extruded.colour, extruded.stamped, extruded.record);
        }
        Ok((!own && out.geometry.is_some()).then_some(listed.count.saturating_add(4)))
    }

    /// Whether the automatic style a picture of a file named mirrors it (`style:mirror` among the attributes it keeps that no cell reads).
    fn held_style_mirrors(&mut self, asread: Option<&AsRead>) -> Result<bool, WriteError> {
        let Some(name) = asread.and_then(|r| r.style.as_deref()).filter(|name| !name.is_empty()) else { return Ok(false) };
        let kept = self.remainder_of(name)?;
        Ok(kept.is_some_and(|k| {
            k.attrs.iter().any(|(ns, local, value)| *ns == Ns::Style && local == "mirror" && crate::read::mirrors_said(value) != (false, false))
        }))
    }

    /// The held geometry element `el` with the mirrors and the turn of its text that `shape` has now ([`crate::write::splice::shapes::mirrors::mirrored`]), `None` when it says them already. The
    /// copy is charged by the nodes it holds. A shape whose flips are not numbers is refused as every new shape of the model path is, and **so is a text on an object geometry the reader
    /// does not draw** (a fontwork), since it reads none from the shape. Its mirrors are written and read like any other's; its text turn is left as it is.
    fn mirrors_made(&mut self, el: &diacraft_doc::RawElement, n: &NewShape) -> Result<Option<diacraft_doc::RawElement>, WriteError> {
        let shape = &*n.shape;
        let sheet = &*shape.sheet;
        // The mirrors as the page shows them.
        let flips = own::page_flips(sheet, n.outer_turn).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        // A turn that is no number (or no finite one) cannot be said as an attribute.
        let txt = own::cell_number(sheet, "TxtAngle")
            .map(f64::to_degrees)
            .filter(|t| t.is_finite())
            .ok_or(WriteError::Unsupported("a new shape whose text turn is not a number"))?;
        let flip = (flips.0 == -1.0, flips.1 == -1.0);
        let object = splice::shapes::mirrors::is_object(el);
        if object && shape.text.as_ref().is_some_and(|t| !t.parts.is_empty()) {
            return Err(WriteError::Unsupported(splice::shapes::mirrors::WORDS_OBJECT_TEXT));
        }
        let txt = (!object).then_some(txt);
        if !splice::shapes::mirrors::differs(el, flip, txt) {
            return Ok(None);
        }
        self.work.charge_steps(1usize.saturating_add(el.children.len()))?;
        Ok(splice::shapes::mirrors::mirrored(el, flip, txt))
    }

    /// The glue point elements the model writer writes of a shape the `.odg` reader made, for the rows the session changed ([`ModelPoints`]): of a custom shape that writes the
    /// geometry its file held, from the row the geometry's own points end at (`held_first`, `None` when the shape's rows are its own glue points, which the geometry lists), and of a rectangle,
    /// an ellipse, a circle or a line of another program, from row 4. `None` for any other shape (a drawn line writes all its rows itself, [`drawn_line_glue`]), and when the rows are not a
    /// list the elements can say.
    /// What the pose a shape of the model path has now says against the one its file gave it, by the two rules a save into the file has too:
    ///
    /// * whether its `Connection` rows are carried in DiaCraft's data, its markup giving them back elsewhere ([`rows_ride`]);
    /// * **the refusal, in the words of a turn of a shape of the file, of a connector glued at a standard point of a polygon, a polyline or a path that LibreOffice would end elsewhere**
    ///   ([`standard_point_moves`]): `glued` is the standard rows connectors are glued at, and whether they are named as the shape's own glue points.
    ///
    /// A shape no `.odg` reader made has no pose of a file, and neither applies; nor to a segment, whose turn is its ends' own.
    fn pose_since_read(&mut self, n: &NewShape, kind: Kind, (glued, listed): (&[u32], bool)) -> Result<bool, WriteError> {
        let Some(read) = self.kept.read.as_ref().filter(|_| n.shape.sheet.cell("BeginX").is_none()) else { return Ok(false) };
        let (angle, flip) = crate::write::model::shapes_as_read::place_as_read(read, self.kept.read_mirrors);
        let Some(page) = n.outer_turn.then(&n.shape.sheet) else { return Ok(false) };
        let Some(now) = super::geometry::GlueFrame::on_page(&n.shape.sheet, page, crate::read::Boxed::Frame) else { return Ok(false) };
        if is_outline(&read.element) && turn_or_flips_changed((angle, flip), (now.place.angle, now.place.flip)) {
            for &row in glued {
                let point = match kind {
                    Kind::Plain => NamedPoint::Outline,
                    _ if listed => NamedPoint::Listed { inside: row_inside(&n.shape.sheet, row, &now) },
                    _ => NamedPoint::FrameSide { turned_outline: off_the_quarter_turns(angle) },
                };
                if standard_point_moves(point) {
                    return Err(WriteError::Unsupported(WORDS_TURNED_GLUE));
                }
            }
        }
        let was = PoseWas { angle, flip, size: crate::write::model::shapes_as_read::size_as_read(read).unwrap_or(now.size) };
        let mut steps = 0;
        let ride = rows_ride(&n.shape.sheet, &read.element, was, &now, &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(ride)
    }

    fn model_points(
        &mut self,
        n: &NewShape,
        kind: Kind,
        read: Option<&AsRead>,
        held_first: Option<usize>,
        read_mirrors: (bool, bool),
        pfx: &markup::emit::Pfx,
    ) -> Result<Option<ModelPoints>, WriteError> {
        use crate::read::{Kindof, glue_box};
        let Some(read) = read else { return Ok(None) };
        let (first, boxed) = match (kind, read.element.as_str()) {
            (Kind::Custom, _) => match held_first {
                Some(first) => (first, glue_box(Kindof::Custom, None)),
                None => return Ok(None),
            },
            (Kind::Plain, "rect") => (4, glue_box(Kindof::Rect, None)),
            (Kind::Plain, element @ ("ellipse" | "circle")) => {
                let draw_kind = read.outline.iter().find(|(name, _)| local_of(name) == "kind").map(|(_, value)| value.as_str());
                (4, glue_box(if element == "ellipse" { Kindof::Ellipse } else { Kindof::Circle }, draw_kind))
            }
            (Kind::Line, "line") if drawn_line_glue(n).is_none() => (4, glue_box(Kindof::Line, None)),
            _ => return Ok(None),
        };
        // The elements are in the page's axes: from the turn and flips the page shows the shape with.
        let page = n.outer_turn.then(&n.shape.sheet).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let line = kind == Kind::Line;
        let frame = if line {
            super::geometry::GlueFrame::of_line(&n.shape.sheet, page)
        } else {
            super::geometry::GlueFrame::on_page(&n.shape.sheet, page, boxed)
        };
        let Some(frame) = frame else { return Ok(None) };
        let rows: usize = n.shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").map(|s| s.rows.len()).sum();
        self.work.charge_steps(rows)?;
        // A turn or a flip made since the file was read leaves the elements it held in the old page axes: they are written again. A line holds no turn of its own:
        // its ends say it, and its elements are the file's while they are where the file had them.
        let moved = if line {
            !own::ends(&n.shape.sheet, &n.outer).is_some_and(|ends| self.ends_as_read(read, ends))
        } else {
            let (was_turn, was_flip) = crate::write::model::shapes_as_read::place_as_read(read, read_mirrors);
            let turned = frame.place.angle - was_turn;
            frame.place.flip != was_flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0
        };
        let Some(points) = ModelPoints::of(&n.shape.sheet, first, &frame, moved, pfx) else { return Ok(None) };
        self.work.charge_copy(points.made.len(), self.limits)?;
        Ok(Some(points))
    }

    /// The `xlink:href` of the kept element `el`, when it is a `draw:image` and the attribute is XLink's, by the prefixes where the shape is written on `page`.
    fn image_href<'e>(&self, el: &'e diacraft_doc::RawElement, page: &ScanPage, pfx: &markup::emit::Pfx) -> Option<(&'e str, &'e str)> {
        if local_of(&el.name) != "image" {
            return None;
        }
        let (name, href) = el.attrs.iter().find(|(name, _)| name.contains(':') && local_of(name) == "href")?;
        let namespace_of = |prefix: &str| match markup::kept::own_binding(&el.attrs, prefix) {
            Some(uri) => Some(uri.to_owned()),
            None => match self.need(page, prefix, pfx, (false, None)) {
                Need::Bound(uri) | Need::Declare(uri) => Some(uri),
                Need::Unknown => None,
            },
        };
        let element_prefix = el.name.split_once(':').map_or("", |(p, _)| p);
        let attribute_prefix = name.split_once(':').map_or("", |(p, _)| p);
        (namespace_of(element_prefix).as_deref() == Some(markup::scan::DRAW_URI) && namespace_of(attribute_prefix).as_deref() == Some(XLINK_URI))
            .then_some((name, href))
    }

    /// Whether the kept `draw:image` `el` of the frame `n` is **the frame's own picture**: its link names an entry of the model's (`Document::parts`) that holds the same bytes as
    /// the picture the frame shows, as a carried object's replacement picture does (`write::model::objects`: the model makes the entry and the image that names it). Any other image the frame
    /// kept is a picture of its own the reader does not draw, an SVG or a PDF, and the frame still writes its picture beside it.
    fn is_the_frames_picture(
        &mut self,
        n: &NewShape,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<bool, WriteError> {
        let Some(media) = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) else { return Ok(false) };
        let Some((_, href)) = self.image_href(el, page, pfx) else { return Ok(false) };
        let Some(at) = self.part_named(href)? else { return Ok(false) };
        let Some(part) = self.doc.parts.get(at) else { return Ok(false) };
        if std::sync::Arc::ptr_eq(&part.bytes, &media.bytes) {
            return Ok(true);
        }
        if part.bytes.len() != media.bytes.len() {
            return Ok(false);
        }
        self.work.charge_scan(part.bytes.len(), self.limits).map_err(|_| WriteError::Limit {
            what: "bytes of pictures compared with the entry a kept image names",
            max: self.limits.max_write_bytes,
        })?;
        Ok(part.bytes[..] == media.bytes[..])
    }

    /// The place of the entry of the model (`Document::parts`) that the link `href` names: the names are collected at the first ask, each entry a step, and held in the save's
    /// memory room.
    fn part_named(&mut self, href: &str) -> Result<Option<usize>, WriteError> {
        if self.part_names.is_none() {
            let parts = &self.doc.parts;
            let cost = super::picture::index_cost(parts.iter().map(|p| &*p.name));
            self.work.charge_steps(parts.len())?;
            self.work.hold(cost, "memory for the names of the entries the model holds")?;
            let index = parts.iter().enumerate().map(|(at, p)| (p.name.to_string(), at)).collect();
            self.part_names = Some(index);
        }
        Ok(self.part_names.as_ref().and_then(|index| crate::package::href_entry(href, index)))
    }

    /// Notes whether the first image kept after the picture a frame shows (`behind`) is a PNG: the replacement of an SVG or WebP one.
    fn note_replacement(
        &mut self,
        out: &mut KeptMarkup,
        behind: bool,
        n: &NewShape,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<(), WriteError> {
        if behind && !out.replacement_seen && local_of(&el.name) == "image" {
            out.replacement_seen = true;
            out.replacement = self.is_png_image(n, el, page, pfx)?;
        }
        Ok(())
    }

    /// Whether the kept `draw:image` `el`, after the picture the frame shows, is a PNG: the entry its link names holds one (or is the entry the stand-in of the picture was read
    /// from), or, in a flat drawing, its inline data begins as a PNG's does.
    fn is_png_image(&mut self, n: &NewShape, el: &diacraft_doc::RawElement, page: &ScanPage, pfx: &markup::emit::Pfx) -> Result<bool, WriteError> {
        let Some((_, href)) = self.image_href(el, page, pfx) else {
            // The first characters of the base64 of a PNG's first eight bytes.
            let png = |data: &diacraft_doc::RawElement| {
                data.children.iter().find_map(|t| match t {
                    diacraft_doc::RawNode::Text(t) => Some(t.trim_start().starts_with("iVBORw0KGg")),
                    _ => None,
                })
            };
            return Ok(el
                .children
                .iter()
                .any(|c| matches!(c, diacraft_doc::RawNode::Element(data) if local_of(&data.name) == "binary-data" && png(data) == Some(true))));
        };
        let decoded = crate::package::percent_decode(href);
        let name = decoded.strip_prefix("./").unwrap_or(&decoded);
        let stands = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).and_then(|m| self.doc.stand_ins.png(m));
        if stands.is_some_and(|png| &*png.part == name) {
            return Ok(true);
        }
        self.work.charge_steps(1)?;
        self.work.replacement_compares = self.work.replacement_compares.saturating_add(1);
        let at = self.part_named(href)?;
        Ok(at.and_then(|at| self.doc.parts.get(at)).is_some_and(|p| p.bytes.starts_with(&[0x89, b'P', b'N', b'G'])))
    }

    /// Whether the link `href` names the entry a picture of the model was read from (`Media::part`, the name it is written under): the names are collected at the first ask, by a walk of the
    /// model's shapes (pages and master pages, groups down to `MAX_SHAPE_DEPTH`), each shape a step, and held in the save's memory room (the names are the model's own `Arc`s).
    fn names_a_picture_of_the_model(&mut self, href: &str) -> Result<bool, WriteError> {
        if self.picture_names.is_none() {
            let doc = self.doc;
            let mut names: std::collections::HashSet<std::sync::Arc<str>> = std::collections::HashSet::new();
            let mut stack: Vec<(&diacraft_doc::ShapeList, usize)> =
                doc.pages.iter().map(|p| (&p.shapes, 0)).chain(doc.masters.iter().map(|m| (&m.shapes, 0))).collect();
            while let Some((list, depth)) = stack.pop() {
                for shape in list.iter() {
                    self.work.charge_steps(1)?;
                    if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                        self.work.hold(media.part.len() as u64 + 96, "memory for the names of the entries the model's pictures were read from")?;
                        names.insert(std::sync::Arc::clone(&media.part));
                    }
                    if depth < diacraft_doc::MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                        stack.push((&shape.children, depth + 1));
                    }
                }
            }
            self.picture_names = Some(names);
        }
        let decoded = crate::package::percent_decode(href);
        let normalised = decoded.strip_prefix("./").unwrap_or(&decoded);
        let as_written = href.strip_prefix("./").unwrap_or(href);
        Ok(self.picture_names.as_ref().is_some_and(|names| names.contains(normalised) || names.contains(as_written)))
    }

    /// The kept `draw:image` `el` with its link made a link **out of the package**, when it is one a package has no entry for: a flat drawing's frame of two images has the
    /// picture the reader does not draw (an SVG or a PDF) as a link to a file beside the document (`plan.svg`, `Pictures/p1.svg`), kept as the file spells it, and the same text in a package names
    /// an entry the package has not (ODF resolves an IRI with no `../` inside the package, and LibreOffice 26.8.2 then says a load error). The link stays a link: `../plan.svg`, as a program
    /// writes a link to a file beside a package. A link that names an entry of the package, one that is not a path in it (`http:`, `../x`, `#x`) and an image that holds its picture are
    /// written as they were; so is every link of a flat drawing (its pictures are inline, and a relative link is a file beside the document there too). `None` when `el` is none of that.
    fn link_out_of_the_package(
        &mut self,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<Option<diacraft_doc::RawElement>, WriteError> {
        if self.flat {
            return Ok(None);
        }
        let Some(book) = self.pictures.as_deref() else { return Ok(None) };
        let Some((name, href)) = self.image_href(el, page, pfx) else { return Ok(None) };
        if book.holds_name(href) {
            return Ok(None);
        }
        let Some(out) = super::picture::out_of_the_package(href) else { return Ok(None) };
        // A link to the picture another frame of the model shows names an entry the save has yet to write (the picture is written under the name it was read from).
        if self.names_a_picture_of_the_model(href)? {
            return Ok(None);
        }
        // The copy made here is the element's own size again, charged as the text of a kept element is (it is bounded by the caller: [`MOST_KEPT_PER_SHAPE`] for the shape's children).
        self.work.charge_steps(el.attrs.len().saturating_add(1))?;
        self.work.charge_copy(model::element_total(el, MOST_KEPT_PER_SHAPE).unwrap_or(MOST_KEPT_PER_SHAPE), self.limits)?;
        let attrs =
            diacraft_doc::RawAttrs::from_pairs(el.attrs.iter().map(|(n, v)| (n.to_owned(), if n == name { out.clone() } else { v.to_owned() })));
        Ok(Some(diacraft_doc::RawElement { name: el.name.clone(), attrs, children: el.children.clone() }))
    }

    /// What `prefix` of the markup a new shape kept needs where the shape is written on `page` ([`crate::write::markup::kept::need_of`]): the namespace it was read in is the one the element that holds
    /// the pages binds it to, as far as the model knows it, and the place binds it as the page's own declarations do over those, or, for one of the writer's own prefixes, to the ODF
    /// namespace the writer writes under it (`on_tag`: the markup goes on the writer's own start tag, where a declaration would bind the writer's names too).
    ///
    /// `local` is the namespace the reader kept for the prefix beside the attribute that uses it, when an element above the shape declared the prefix on its own start tag: the
    /// markup was read in that namespace, whatever the element that holds the pages binds the prefix to.
    pub(in crate::write) fn need(&self, page: &ScanPage, prefix: &str, pfx: &markup::emit::Pfx, (on_tag, local): (bool, Option<&str>)) -> Need {
        if prefix == "xml" {
            return Need::Bound(markup::kept::XML_URI.to_owned());
        }
        let Some(own) = page.ns.as_deref() else { return Need::Unknown };
        let held = self.scopes.holder_binding(prefix);
        let read = local.or(held);
        let writer = writer_uri(pfx, prefix);
        let here = match writer {
            Some(uri) => Some(uri),
            None => match own.iter().rev().find(|(p, _)| p == prefix) {
                Some((_, uri)) => Some(uri.as_str()).filter(|u| !u.is_empty() || prefix.is_empty()),
                None => held,
            },
        };
        need_of(read, here, writer.is_some() && on_tag)
    }

    /// The namespace the name of the kept element `el` is in where the shape is written on `page`: the one it declares itself, or the one [`Editor::need`] finds for its prefix.
    fn name_uri(&self, el: &diacraft_doc::RawElement, page: &ScanPage, pfx: &markup::emit::Pfx) -> Option<String> {
        let prefix = el.name.split_once(':').map_or("", |(p, _)| p);
        if let Some(uri) = markup::kept::own_binding(&el.attrs, prefix) {
            return Some(uri.to_owned());
        }
        match self.need(page, prefix, pfx, (false, None)) {
            Need::Bound(uri) | Need::Declare(uri) => Some(uri),
            Need::Unknown => None,
        }
    }

    /// The text of the kept element `el` where the shape is written on `page`, with the declarations it needs (each prefix it uses and does not declare itself that the place binds
    /// otherwise than it was read), and the namespace of its own name; `None` when the namespace of a prefix it uses is not known. Markup that holds a name or a declaration XML
    /// Namespaces does not allow, or what XML cannot hold, is refused in words. The walk and the copy are charged before the text is made.
    pub(crate) fn kept_element(
        &mut self,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<Option<(String, Option<String>)>, WriteError> {
        Ok(self.kept_element_declaring(el, page, pfx)?.map(|(text, uri, _)| (text, uri)))
    }

    /// [`Self::kept_element`], with the declarations put on the element.
    fn kept_element_declaring(
        &mut self,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<Option<KeptText>, WriteError> {
        let Some(free) = markup::kept::free_prefixes(el) else { return refuse(splice::WORDS_XML_CHAR) };
        self.work.charge_steps(free.steps)?;
        let own = el.name.split_once(':').map_or("", |(p, _)| p);
        let mut declare: Vec<(String, String)> = Vec::new();
        let mut name_uri = markup::kept::own_binding(&el.attrs, own).map(str::to_owned);
        for prefix in &free.prefixes {
            let uri = match self.need(page, prefix, pfx, (false, None)) {
                Need::Bound(uri) => uri,
                Need::Declare(uri) => {
                    declare.push((prefix.clone(), uri.clone()));
                    uri
                }
                Need::Unknown => return Ok(None),
            };
            if prefix == own {
                name_uri = Some(uri);
            }
        }
        if own == "xml" {
            name_uri = Some(markup::kept::XML_URI.to_owned());
        }
        // What the text comes to, as the bound counts it (the caller bounded it), and the declarations put on it: charged before it is made.
        let estimate = model::element_total(el, MOST_KEPT_PER_SHAPE).unwrap_or(MOST_KEPT_PER_SHAPE);
        let declared = declare.iter().fold(0usize, |sum, (p, u)| sum.saturating_add(p.len()).saturating_add(u.len()).saturating_add(10));
        self.work.charge_copy(estimate.saturating_add(declared), self.limits)?;
        let text = markup::kept::element_text(el, &declare).ok_or(WriteError::Unsupported(splice::WORDS_XML_CHAR))?;
        Ok(Some((text, name_uri, declare)))
    }

    /// Puts the attributes the shape kept ([`KeptMarkup`]) on its start tag `tag`, which holds the writer's own: the declarations they need first, then each of them, **but one whose
    /// namespace and local name the tag holds already** (one the writer writes itself under another prefix, or a kept one twice: an element with two attributes of one namespace and
    /// local name is not namespace-well-formed, and the reader takes the first). What is left out so is counted for the note.
    pub(in crate::write) fn kept_tag(&mut self, tag: &mut String, pfx: &markup::emit::Pfx) -> Result<(), WriteError> {
        let attrs = std::mem::take(&mut self.kept.attrs);
        let declare = std::mem::take(&mut self.kept.declare);
        if attrs.is_empty() && declare.is_empty() {
            return Ok(());
        }
        // The writer's own names on the tag, by namespace and local name: the tag is read back as it stands.
        let probe = format!("{tag}>");
        self.work.charge_attribute_bytes(probe.len())?;
        let mut spans = Vec::new();
        diacraft_container::xml_scan::tag_attributes(probe.as_bytes(), 0, probe.len(), &mut spans)
            .ok_or(WriteError::Mismatch("a new shape's start tag that the writer cannot read back"))?;
        let mut names: HashSet<(String, String)> = HashSet::new();
        for span in &spans {
            let Some(name) = probe.get(span.name.0..span.name.1) else { continue };
            if markup::kept::declared_by(name).is_some() {
                continue;
            }
            let key = match name.split_once(':') {
                Some(("xml", l)) => (markup::kept::XML_URI.to_owned(), l.to_owned()),
                Some((p, l)) => (writer_uri(pfx, p).map_or_else(|| format!("?{p}"), str::to_owned), l.to_owned()),
                None => (String::new(), name.to_owned()),
            };
            names.insert(key);
        }
        let mut text = String::new();
        for (prefix, uri) in &declare {
            text.push_str(&format!(" xmlns:{prefix}=\"{}\"", escape_value(uri, b'"')));
        }
        for (name, value, uri) in attrs {
            if !names.insert((uri.unwrap_or_default(), local_of(&name).to_owned())) {
                self.kept.left_attrs = self.kept.left_attrs.saturating_add(1);
                continue;
            }
            text.push_str(&format!(" {name}=\"{}\"", escape_value(&value, b'"')));
        }
        tag.push_str(&text);
        Ok(())
    }

    /// The start tag of a new group's `draw:g`: its name when it has one (the reader gives it to `Name` and `NameU`), the `xml:id` and `draw:id` a connector that names
    /// it needs, and the `draw:z-index` of a shape of the top level on a page that carries it. The group has no style of its own, and no layer, **but in a flat drawing whose
    /// group has a frame to keep (`kept`)**: its box, its frame and its turn ride on an automatic style of its own, which is made here. Its members follow, and its end tag
    /// is put after them.
    fn group_open(
        &mut self,
        n: &NewShape,
        pfx: &markup::emit::Pfx,
        (id, z): (Option<&str>, Option<i64>),
        kept: Option<super::groups::KeptFrame>,
    ) -> Result<Element, WriteError> {
        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(splice::has_bad_char) || n.shape.name.as_deref().is_some_and(splice::has_bad_char) {
            return refuse(splice::WORDS_XML_CHAR);
        }
        // **A group the file read with an automatic style of its own** (`draw:style-name`) is written with it, as a shape of the file is: the style it named, its cells written
        // natively and what the file's style kept beside them, on the style sheet its links name. The cells it says are the markup's, and DiaCraft's document file carries no entry for them
        // (`groups::style_cells`). A group that names no style is a new group: it has none, and a link to a style sheet is refused.
        // The record of the style it named is made and checked as a shape's is (`AsRead::of_group`): a name XML cannot carry is refused in words, here, and not by the splice that would meet it later.
        let named = if self.work.model_path {
            match AsRead::of_group(&n.shape) {
                Ok(read) => read,
                Err(_) => return refuse(splice::WORDS_XML_CHAR),
            }
        } else {
            None
        };
        let dia = kept.map(|frame| frame.attrs()).unwrap_or_default();
        let graphic = if let Some(read) = named {
            let parent = self.parent_of(sheet)?;
            let (_, mut ops, mut said) = native_style_as(sheet, &[], true, true);
            styling::held::graphic_ops_said(&n.shape, &mut ops, &mut said);
            let ops = self.in_cell_units(ops, sheet);
            self.graphic_style((Some(&read), &n.shape), ops, &dia, parent.as_deref())?
        } else {
            if sheet.links.line.is_some_and(|l| l != 0) || sheet.links.fill.is_some_and(|l| l != 0) || sheet.links.text.is_some_and(|l| l != 0) {
                return refuse("a new group on a style sheet (its links are written with a later task)");
            }
            if dia.is_empty() { None } else { self.graphic_style((None, &n.shape), Vec::new(), &dia, None)? }
        };
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{0}:g{1}", pfx.draw, pfx.declare);
        tag.push_str(&self.head_attrs(HeadAttrs { n, pfx, styles: (graphic.as_deref(), None, None), z, id, wrote: &mut wrote }));
        self.work.charge_attribute(self.limits)?;
        // The attributes the file kept on the group, and its own glue points, the children that go before its members (the model path: `kept_markup`).
        self.kept_tag(&mut tag, pfx)?;
        let points = std::mem::take(&mut self.kept.body);
        Ok((format!("{tag}>{points}"), NewWrote { attrs: wrote, ..NewWrote::default() }))
    }

    /// Whether the new group `n` is written with a face ([`super::groups::face_of`]), judged by the figure the caller resolved for it or by its own sheet and text.
    fn has_face(&self, n: &NewShape) -> bool {
        let figure = match n.at.owner {
            diacraft_doc::Owner::Page(page) => self.work.figures.get(&(page, n.shape.id)),
            _ => None,
        };
        super::groups::face_of(&n.shape, figure.map(|f| &**f)).is_some()
    }

    /// The element of the face of the new group `n` ([`Self::face_text`]), as the text to put before its members and the text to put after them (one is empty, and both are for a group that
    /// has no face), with where it went said in `wrote` (`NewWrote::face`). The figure and the words are the caller's resolved shape of the group ([`crate::write::WriteOptions::group_figures`]), or the
    /// group's own.
    fn new_face(
        &mut self,
        n: &NewShape,
        (diff, scan): (&PageDiff, &ScanPage),
        pfx: &markup::emit::Pfx,
        wrote: Option<&mut NewWrote>,
    ) -> Result<(String, String), WriteError> {
        let figure = match n.at.owner {
            diacraft_doc::Owner::Page(page) => self.work.figures.get(&(page, n.shape.id)).cloned(),
            _ => None,
        };
        let Some(face) = super::groups::face_of(&n.shape, figure.as_deref()) else { return Ok((String::new(), String::new())) };
        let text = self.face_text((&n.shape, figure.as_deref()), (&n.outer, n.outer_turn), &face, (diff, scan), pfx)?;
        if let Some(w) = wrote {
            w.face = Some(face.behind);
        }
        Ok(if face.behind { (text, String::new()) } else { (String::new(), text) })
    }

    /// **The element of a group's face** ([`super::groups::Face`]): a custom shape on the group's frame, placed on the page by `outer` (the map
    /// of the groups round the group) as a member is. For a face that holds the group's figure, its `draw:enhanced-path` is the group's own `Geometry` and its new automatic style says what the
    /// figure's sheet says natively (its fill, its line, its shadow, its margins), with `diacraft:face="1"`; for a text face, the path is the frame's rectangle and the style has no fill and no line
    /// (and the margins and the vertical alignment of the text), with `diacraft:face="text"`. Either is on the style sheet its links name, has the group's layer (from `group`), no name and no id.
    /// **Its text is the group's words** ([`super::groups::words_of`]: the caller's resolved figure, or the group's own text): runs, paragraphs and fields as their shown text on the model path
    /// (`write/model/text_model.rs`), plain characters in a save into a file; its text block is the custom shape's `draw:text-areas` when it is not the whole frame, and its turn
    /// `draw:text-rotate-angle`. **DiaCraft's data of the words rides on the face's own style** ([`Self::face_words_tier2`]): the text as the model has it and its rows, stamped by the characters
    /// written, so that DiaCraft reads them back as they were while another program has not changed the words. The group's other data rides in its entry of DiaCraft's document file.
    /// The rows the path was made from are charged as steps, and the text made as bytes copied.
    pub(in crate::write) fn face_text(
        &mut self,
        (group, figure): (&diacraft_doc::Shape, Option<&diacraft_doc::Shape>),
        (outer, outer_turn): (&Affine, PageTurn),
        face: &super::groups::Face,
        (diff, scan): (&PageDiff, &ScanPage),
        pfx: &markup::emit::Pfx,
    ) -> Result<String, WriteError> {
        self.work.charge_steps(face.rows)?;
        let sheet: &Sheet = figure.map_or(&group.sheet, |f| &f.sheet);
        let pose = own::pose_2d(sheet, outer).ok_or(WriteError::Unsupported("a new group whose frame is not numbers"))?;
        // The group's page pose: the face is written as a custom shape with that turn and those flips is.
        let (angle, flip) = turn_and_flips(sheet, &pose, outer_turn)?;
        let words = super::groups::words_of(group, figure).filter(|_| face.words);
        let parent = self.parent_of(sheet)?;
        let ops = match face.path {
            Some(_) => native_style_as(sheet, &[], false, true).1,
            None => text_face_ops(words.map_or(sheet, |w| &w.sheet)),
        };
        let (paragraphs, plain) = match words {
            Some(w) => self.face_paragraphs(w, scan, pfx, diff.page_at)?,
            None => (format!("<{}:p/>", pfx.text), String::new()),
        };
        let mut dia = vec![(super::groups::FACE_ATTR.to_owned(), face.mark().value().to_owned())];
        if let Some(w) = words {
            dia.extend(self.face_words_tier2(&group.sheet, w, &plain)?);
        }
        let (graphic, paragraph) = self.new_styles_on(ops, words.is_some(), &dia, parent.as_deref())?;
        let layer = diff.layers.of_shape(&group.sheet);
        let mut wrote = Vec::new();
        let mut tag = format!("<{0}:custom-shape{1}", pfx.draw, pfx.declare);
        tag.push_str(&pfx.attr(Ns::Draw, "style-name", &graphic));
        tag.push_str(&pfx.attr(Ns::Draw, "text-style-name", &paragraph));
        tag.push_str(&pfx.attr(Ns::Draw, "layer", &layer.name));
        let (w, h) = pose.size;
        for (local, v) in [("width", w), ("height", h)] {
            tag.push_str(&pfx.attr(Ns::Svg, local, &self.length(v)?));
        }
        self.place(&mut tag, &mut wrote, pfx, &pose, crate::read::turn_beside_mirrors(angle, flip.0, flip.1), diff.height)?;
        self.work.charge_attribute(self.limits)?;
        // The mirrors the page shows the group with, then the text's block and its turn from the sheet that holds the words (the frame is the group's in both): the half turn of a text beside
        // `FlipY` is the one a single shape's writer gives.
        let mut more = String::new();
        for (on, local) in [(flip.0, "mirror-horizontal"), (flip.1, "mirror-vertical")] {
            if on {
                more.push_str(&pfx.attr(Ns::Draw, local, "true"));
            }
        }
        let text_turn = words.and_then(|w| own::cell_number(&w.sheet, "TxtAngle")).map(f64::to_degrees).filter(|t| t.is_finite()).unwrap_or(0.0);
        let file_turn = splice::shapes::mirrors::file_text_turn(text_turn, flip.0, flip.1);
        if file_turn != 0.0 {
            more.push_str(&pfx.attr(Ns::Draw, "text-rotate-angle", &file_turn.to_string()));
        }
        if let Some(area) = words.and_then(|w| super::geometry::face_text_area(&w.sheet)) {
            more.push_str(&pfx.attr(Ns::Draw, "text-areas", &area));
        }
        let text = format!(
            "{tag}>{paragraphs}<{0}:enhanced-geometry{1}{2}{3}{4}/></{0}:custom-shape>",
            pfx.draw,
            pfx.attr(Ns::Svg, "viewBox", "0 0 21600 21600"),
            pfx.attr(Ns::Draw, "type", "non-primitive"),
            pfx.attr(Ns::Draw, "enhanced-path", face.path.as_deref().unwrap_or(super::groups::TEXT_FACE_PATH)),
            more,
        );
        self.work.charge_copy(text.len(), self.limits)?;
        Ok(text)
    }

    /// The paragraphs of a face's words (`w`, the shape [`super::groups::words_of`] gave), and the plain characters written: the model writer's text on the model path (runs, paragraphs,
    /// lists and fields as their shown text, with the note a field written as its text gives), and in a save into a file the plain characters, as a new shape's.
    fn face_paragraphs(
        &mut self,
        w: &diacraft_doc::Shape,
        scan: &ScanPage,
        pfx: &markup::emit::Pfx,
        page_at: usize,
    ) -> Result<(String, String), WriteError> {
        if self.work.model_path
            && let Some(rich) = self.rich_text(w, scan, pfx, page_at, None)?
        {
            return Ok((rich.xml, rich.plain));
        }
        let (xml, _, _, plain, _) = self.plain_paragraphs(w.text.as_deref(), pfx)?;
        Ok((xml, plain))
    }

    /// **DiaCraft's data of a face's words**: the attributes of the extension, on the face's own style, that carry the text as the model has it (its
    /// markers and its fields) and its rows (`Character`, `Paragraph`, `Tabs` and `Field`), stamped by the characters written (`plain`) and, in a save into a file, by the formatting a plain text
    /// says (tier 3). The reader puts them over what the face's markup gives while the characters are the ones written, and the markup's words stand once another program changed them. No `ID`
    /// rides with them: the face is no shape of the model. The bytes made are charged as copied.
    fn face_words_tier2(&mut self, own: &Sheet, w: &diacraft_doc::Shape, plain: &str) -> Result<Vec<(String, String)>, WriteError> {
        let mut t = payload::Tier2 { text: w.text.as_deref().cloned(), ..payload::Tier2::default() };
        // **The rows are the group's own** (`own`), and a kind of row the group has none of is said gone: the group gives the rest from its master, so the file read again gives the group the
        // rows it held, and no more (the face's markup says the merged rows, which the group made its own read back, and a save of what was read then wrote them into its entry).
        self.work.charge_steps(own.sections.len().saturating_add(super::groups::TEXT_SECTIONS.len()))?;
        t.sections = own.sections.iter().filter(|s| super::groups::TEXT_SECTIONS.contains(&s.name.as_str())).cloned().collect();
        for name in super::groups::TEXT_SECTIONS {
            if !own.sections.iter().any(|s| s.name.as_str() == name) {
                t.gone.push(crate::ext::names::Gone::Section(diacraft_doc::SectionKey::new(name, None)));
            }
        }
        let format = if self.work.model_path {
            None
        } else {
            Some(crate::ext::fingerprint::plain_format_fp(u64::try_from(plain.chars().count()).unwrap_or(u64::MAX)))
        };
        crate::ext::tier3::stamp_new(
            &mut t,
            plain,
            format,
            None,
            None,
            None,
            crate::ext::tier3::Written { native: &[], display: &[], unjudged: &[], shadow: None },
        );
        let attrs = match payload::encode(&t) {
            Ok(Some(attrs)) => attrs,
            Ok(None) => return refuse(splice::WORDS_XML_CHAR),
            Err(words) => return refuse(words),
        };
        self.work.charge_copy(attrs.iter().map(|(k, v)| k.len().saturating_add(v.len())).fold(0, usize::saturating_add), self.limits)?;
        Ok(attrs)
    }

    /// A new automatic graphic style that sets `ops` (the style cells written natively) and carries the attributes of DiaCraft's extension `dia` (tier 2:
    /// none for a shape that has none), and a new paragraph style: their names. The shape's own style is made for each new shape, so a tier-2 shape has
    /// one that no other element names. The automatic graphic style names `parent` as its parent (`parent_of`): the style sheet a new shape's three links name.
    fn new_styles_on(
        &mut self,
        mut ops: Vec<Op>,
        holds_text: bool,
        dia: &[(String, String)],
        parent: Option<&str>,
    ) -> Result<(String, String), WriteError> {
        self.note_markers(&ops);
        if holds_text {
            ops.push(Op { prop: 0, ns: Ns::Draw, local: "auto-grow-height", val: Val::Text("false".to_owned()) });
        }
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        let (graphic, paragraph) = (book.names.next(Fam::Graphic), book.names.next(Fam::Paragraph));
        let mut style_attrs = Vec::new();
        let text = self.new_style(&graphic, parent, &ops, dia, &mut style_attrs)?;
        self.put_style(text)?;
        let scope =
            self.book.as_ref().and_then(|b| b.auto.as_ref()).map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
        let pfx = markup::emit::Pfx::of(&mut self.scopes, scope, self.work);
        self.put_style(format!("<{0}:style {0}:name=\"{1}\" {0}:family=\"paragraph\"{2}/>", pfx.style, escape_value(&paragraph, b'"'), pfx.declare))?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        book.written.push(Written { name: graphic.clone(), family: Fam::Graphic, attrs: style_attrs.clone(), prop: 0 });
        book.written.push(Written { name: paragraph.clone(), family: Fam::Paragraph, attrs: Vec::new(), prop: 0 });
        Ok((graphic, paragraph))
    }

    /// The fingerprint of the formatting of the text written for the new shape `n` (`fingerprint::format_fp`), for the tier-2 item that carries the text: **a text written as plain characters
    /// has the plain text's**, and **the model writer's text has what a read of the file a first pass made gives** (`WriteWork::formats`, by the page's place in the model and the shape's `ID`), which
    /// the first pass has not (`None`: the item is judged by its characters alone, as it was). A text the file says whole carries no item.
    pub(in crate::write) fn format_written(
        &self,
        diff: &PageDiff,
        n: &NewShape,
        plain: &str,
        text_native: bool,
    ) -> Option<crate::ext::fingerprint::Fp> {
        if text_native {
            return None;
        }
        if self.work.model_path {
            return self.work.formats.get(&(diff.page_at, n.shape.id)).copied();
        }
        Some(crate::ext::fingerprint::plain_format_fp(u64::try_from(plain.chars().count()).unwrap_or(u64::MAX)))
    }

    /// The text of the paragraphs of a new shape: on the **model path** the text the model writer made before the element (runs, paragraphs, lists, headings and fields:
    /// `write/model/text_model.rs`); in a save into a file its text as R24 writes it, or one empty paragraph, plain characters only (no run, no row: a text's
    /// formatting and its markers are tier 2, `ext::native`). Gives the text as the file holds it, whether the shape holds text, what each paragraph
    /// reads as, and the plain characters written (the shown text of a field among them).
    pub(in crate::write) fn paragraphs_text(&mut self, n: &NewShape, pfx: &markup::emit::Pfx) -> Result<Paragraphs, WriteError> {
        // **A hidden text is written as no characters**: the shape's text is carried in DiaCraft's data (tier 2: the characters written, none, differ from the
        // model's), so a program that draws the characters of the markup draws none, as DiaCraft does.
        if self.hides_text(n) {
            self.rich = None;
            return self.plain_paragraphs(None, pfx);
        }
        // The model writer's text, made before the element: runs, paragraphs, lists, headings and fields as the file has them, and a carriage return as a break.
        if let Some(rich) = self.rich.take() {
            return Ok((rich.xml, true, rich.read, rich.plain, rich.native));
        }
        self.plain_paragraphs(n.shape.text.as_deref(), pfx)
    }

    /// [`Self::paragraphs_text`], **with the size the text has when it states none said**: LibreOffice draws text that says no size at 18 points where the root says 12,
    /// and takes no size from a default or a shape's style, so each paragraph's characters are put in a span of one shared style that says it. A text whose rows all state their size is written as it was,
    /// and so is the text of a shape read from a file (`as_read`): another program's text is drawn as it draws it.
    fn paragraphs_sized(&mut self, n: &NewShape, pfx: &markup::emit::Pfx, as_read: bool) -> Result<Paragraphs, WriteError> {
        let mut made = self.paragraphs_text(n, pfx)?;
        if as_read || !made.1 {
            return Ok(made);
        }
        let Some(inches) = self.unsized_run_size(n) else { return Ok(made) };
        let style = self.default_size_style(inches)?;
        made.0 = paragraphs::text::wrap_paragraphs(&made.0, &pfx.text, &style);
        Ok(made)
    }

    /// The size the text of the new shape `n` has where a row it is on states none, from the root or the master (`inherited_run_size`), in inches: `None` when the text has no characters, when each row it is
    /// on has a `Size` of its own, and when the first that has none comes to no size of the root's or the master's.
    fn unsized_run_size(&self, n: &NewShape) -> Option<f64> {
        use std::collections::BTreeSet;
        let text = n.shape.text.as_deref()?;
        // The rows the characters are on: row 0 until a marker names another.
        let (mut row, mut used) = (0u32, BTreeSet::new());
        for part in &text.parts {
            match part {
                diacraft_doc::TextPart::Cp(ix) => row = *ix,
                diacraft_doc::TextPart::Chars(c) if !c.is_empty() => {
                    used.insert(row);
                }
                diacraft_doc::TextPart::Fld { text, .. } if !text.is_empty() => {
                    used.insert(row);
                }
                _ => {}
            }
        }
        let sheet = &*n.shape.sheet;
        let stated = |ix: u32| {
            let addr = diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(ix), "Size");
            matches!(sheet.lookup(&addr), diacraft_doc::Lookup::Found(cell) if cell.value.is_some())
        };
        let ix = used.into_iter().find(|ix| !stated(*ix))?;
        let at = diacraft_doc::SheetRef::Shape(n.at.clone());
        let cell = model::text_model::inherited_run_size(&self.resolver, &at, ix)?;
        cell.value.as_ref()?.number().filter(|v| v.is_finite() && *v > 0.0)
    }

    /// Whether the text of the new shape `n` is hidden (`HideText`, [`crate::write::WriteOptions::hidden_text`]): the caller says it for the shape's page and `ID`, or the shape holds a `HideText` cell of its own
    /// that is not 0. A shape with no text has none to hide.
    fn hides_text(&self, n: &NewShape) -> bool {
        if n.shape.text.is_none() {
            return false;
        }
        let page = match n.at.owner {
            diacraft_doc::Owner::Page(id) => Some(id),
            diacraft_doc::Owner::Master(_) => None,
        };
        page.is_some_and(|page| self.work.hidden_text.contains(&(page, n.shape.id)))
            || own::cell_number(&n.shape.sheet, "HideText").is_some_and(|hidden| hidden != 0.0)
    }

    /// The paragraphs of `text` as R24 writes a new shape's in a save into a file, or one empty paragraph: plain characters only (no run, no row). As [`Self::paragraphs_text`] gives them.
    fn plain_paragraphs(&mut self, text: Option<&diacraft_doc::Text>, pfx: &markup::emit::Pfx) -> Result<Paragraphs, WriteError> {
        let empty = || (format!("<{}:p/>", pfx.text), false, vec![(0, String::new())], String::new(), false);
        let Some(t) = text else { return Ok(empty()) };
        let piece = |p: &diacraft_doc::TextPart| -> usize {
            match p {
                diacraft_doc::TextPart::Chars(c) => c.len(),
                diacraft_doc::TextPart::Fld { text, .. } => text.len(),
                _ => 0,
            }
        };
        // The text is copied (as characters, then written), so a text of more than the retext's bound is not written.
        let bytes: usize = t.parts.iter().map(piece).fold(0, usize::saturating_add);
        if bytes > paragraphs::text::MOST_EDITED_TEXT {
            return refuse("a new shape with more than 16 MiB of text");
        }
        let mut whole = String::new();
        for part in &t.parts {
            let chars: &str = match part {
                diacraft_doc::TextPart::Chars(c) => c,
                diacraft_doc::TextPart::Fld { text, .. } => text,
                _ => continue,
            };
            splice::writable_text(chars).map_err(WriteError::Unsupported)?;
            whole.push_str(chars);
        }
        if whole.is_empty() {
            return Ok(empty());
        }
        let mut out = String::new();
        let mut read: Vec<(usize, String)> = Vec::new();
        for (index, para) in whole.split('\n').enumerate() {
            let body = paragraphs::text::encode(para, &pfx.text, "");
            out.push_str(&if body.is_empty() { format!("<{}:p/>", pfx.text) } else { format!("<{0}:p>{body}</{0}:p>", pfx.text) });
            read.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a new shape", max: index as u64 })?;
            read.push((index, para.to_owned()));
        }
        Ok((out, true, read, whole, false))
    }

    /// Writes a 2-D shape's place on the tag of its element: its corner (`svg:x`, `svg:y`) when it is not turned, and a turned one as LibreOffice writes it, `rotate` then
    /// `translate` and no `svg:x` or `svg:y`. The corner after the turn is the centre less the turned half diagonal, as the reader's map takes (0, 0) of the frame.
    /// A custom shape and a picture frame are placed alike (the reader reads the one frame of both).
    fn place(
        &mut self,
        tag: &mut String,
        wrote: &mut Vec<(Ns, &'static str)>,
        pfx: &markup::emit::Pfx,
        pose: &own::Pose,
        angle: f64,
        page_height: f64,
    ) -> Result<(), WriteError> {
        let (w, h) = pose.size;
        let centre = (pose.centre.0, page_height - pose.centre.1);
        if angle == 0.0 {
            for (local, v) in [("x", centre.0 - w / 2.0), ("y", centre.1 - h / 2.0)] {
                tag.push_str(&pfx.attr(Ns::Svg, local, &self.length(v)?));
                wrote.push((Ns::Svg, static_name(local)));
            }
        } else {
            let (s, c) = angle.sin_cos();
            let (hx, hy) = (w / 2.0 * c + h / 2.0 * s, -w / 2.0 * s + h / 2.0 * c);
            let text = super::transform::turned(angle, centre.0 - hx, centre.1 - hy, self.unit)
                .ok_or(WriteError::Unsupported("a length too large to write"))?;
            tag.push_str(&pfx.attr(Ns::Draw, "transform", &text));
            wrote.push((Ns::Draw, "transform"));
        }
        Ok(())
    }

    /// The tier 2 of a new shape, and the attributes of the extension that carry it (none when it has none): what of the shape the rebuild from what is
    /// written natively does not give (`ext::native`). A formula of it that names a shape of the file is written, and the shape it names is given its `ID` (`PageDiff::stamped`):
    /// the reader numbers shapes without a DiaCraft id by their place, which a new shape before it moves. One that names a shape the save does not give an `ID` to is refused in words.
    pub(in crate::write) fn extension_of(
        &mut self,
        n: &NewShape,
        native: &native::Native<'_>,
        tc: &TierCtx<'_>,
    ) -> Result<(payload::Tier2, Vec<(String, String)>), WriteError> {
        extension::extension_of(self, n, native, tc)
    }

    fn custom_text(
        &mut self,
        n: &NewShape,
        diff: &PageDiff,
        pfx: &markup::emit::Pfx,
        (id, z): (Option<&str>, Option<i64>),
        tc: &TierCtx<'_>,
        area: Option<&str>,
    ) -> Result<Element, WriteError> {
        custom::custom_text(self, n, diff, pfx, (id, z), tc, area)
    }

    /// A new picture: a `draw:frame` holding a `draw:image`, with its style, its layer, its name and its frame as a custom shape has, and no text (a text on a
    /// picture is refused in words). **In a package** the image names a new entry under `Pictures/` by its `xlink:href` and holds no data;
    /// the entry and its manifest row are the save's ([`super::picture`]). **In a flat drawing** it carries the picture inline: `draw:mime-type` says what the picture
    /// is, and `office:binary-data` holds it, base64 in lines of 72 characters separated by line feeds, with no `xlink:href`, since a flat document has no `Pictures/`
    /// to name.
    ///
    /// What the frame's native markup does not say is **tier 2** as a custom shape's is ([`native_style`], [`Self::extension_of`]): the cells no style attribute says,
    /// the `Img` cells, a layer, the links to a master, sections beside the four connection rows the reader gives every frame. The prediction of the rebuild is a
    /// picture frame's (`native::Native::picture`): the reader gives it no `Geometry` section whatever it was written with, so a model's `Geometry` is carried.
    fn picture_text(
        &mut self,
        n: &NewShape,
        diff: &PageDiff,
        pfx: &markup::emit::Pfx,
        id: Option<&str>,
        z: Option<i64>,
        tc: &TierCtx<'_>,
    ) -> Result<Element, WriteError> {
        picture_text::picture_text(self, n, diff, pfx, id, z, tc)
    }

    /// A `draw:image` that holds `media` inline (a flat drawing's), with its MIME type, and `inside` after its data.
    fn inline_image(&mut self, media: &diacraft_doc::Media, pfx: &markup::emit::Pfx, mime: &str, inside: &str) -> Result<String, WriteError> {
        // The picture's characters are charged before they are made: four for three bytes, and a line feed for each 72.
        self.work.charge_copy(media.bytes.len().saturating_mul(3).div_ceil(2), self.limits)?;
        let data = splice::package::convert::base64_lines(&media.bytes)?;
        // The office prefix the document's root children are written under, else a declaration of the namespace on the element.
        let (office, declare) = match &self.office {
            Some(prefix) => (prefix.clone(), String::new()),
            None => ("office".to_owned(), format!(" xmlns:office=\"{}\"", crate::ns::OFFICE)),
        };
        Ok(format!(
            "<{0}:image{1}><{2}:binary-data{3}>{data}</{2}:binary-data>{inside}</{0}:image>",
            pfx.draw,
            pfx.attr(Ns::Draw, "mime-type", mime),
            office,
            declare
        ))
    }

    /// A new line drawn with the line tool: a `draw:line` holding its two ends, flipped by R2,
    /// with its layer, its name, an empty `text:p` and a new automatic graphic style and paragraph style. It has no geometry element, and no
    /// `draw:auto-grow-height` (R48 asks that of custom shapes). What else it holds (a text, a layer, a master, other sections) is tier 2.
    fn line_text(&mut self, args: LineText<'_, '_>) -> Result<Element, WriteError> {
        line_text::line_text(self, args)
    }

    /// The `draw:glue-point` elements of a drawn line's points ([`drawn_line_glue`]), row r with the id r + 4: they go after the title and the description and before the text.
    fn line_glue_elements(
        &mut self,
        points: &[super::geometry::GluePoint],
        frame: &super::geometry::GlueFrame,
        pfx: &markup::emit::Pfx,
    ) -> Result<String, WriteError> {
        let mut out = String::new();
        for (row, point) in points.iter().enumerate() {
            let element = splice::shapes::glue::element_text(pfx, false, row.saturating_add(4), point, frame)
                .ok_or(WriteError::Unsupported("a connection point of a line past the places a glue point can say"))?;
            self.work.charge_attribute(self.limits)?;
            out.push_str(&element);
        }
        self.work.charge_copy(out.len(), self.limits)?;
        Ok(out)
    }

    fn connector_text(&mut self, args: ConnectorText<'_, '_>) -> Result<Element, WriteError> {
        connector_text::connector_text(self, args)
    }

    /// Rebuild the display inset from the label cells after an ODG is reopened and saved from its model.
    fn label_padding(
        &mut self,
        sheet: &Sheet,
        outer: &Affine,
        segs: &[route::Seg],
        read: Option<&AsRead>,
        held_route: bool,
    ) -> Result<Option<[f64; 2]>, WriteError> {
        if let Some(read) = read
            && !self.kept_label_is_centered(read)?
        {
            return Ok(None);
        }
        if !held_route {
            return Ok(connector_label_padding(sheet, outer, segs));
        }
        // A held path bypassed the route builder. Only the four rows of the supported bend are needed here.
        self.work.charge_steps(sheet.sections.len().saturating_mul(2).saturating_add(4))?;
        let key = diacraft_doc::SectionKey::new("Geometry", Some(0));
        if !sheet.section(&key).is_some_and(|section| section.rows.len() == 4) {
            return Ok(None);
        }
        Ok(route::drawn(sheet, outer).and_then(|route| connector_label_padding(sheet, outer, &route)))
    }
}

pub(in crate::write) fn refuse<T>(words: &'static str) -> Result<T, WriteError> {
    Err(WriteError::Unsupported(words))
}

/// Whether ODF allows a `draw:custom-shape` the attribute `local` of the namespace `uri` (the schema's `draw-custom-shape`): one of the standard's namespaces that it lists, or one of a namespace
/// that is not the standard's (foreign markup, which a consumer takes out). A name with no prefix is none of them.
fn custom_takes_attribute(uri: Option<&str>, local: &str) -> bool {
    let Some(uri) = uri else { return false };
    if uri == markup::kept::XML_URI {
        return local == "id";
    }
    if !crate::ext::odf14::is_standards_namespace(uri) {
        return true;
    }
    let allowed: &[&str] = match uri {
        markup::scan::DRAW_URI => {
            &["caption-id", "class-names", "data", "engine", "id", "layer", "name", "style-name", "text-style-name", "transform", "z-index"]
        }
        markup::scan::SVG_URI => &["x", "y", "width", "height"],
        markup::scan::TEXT_URI => &["anchor-page-number", "anchor-type"],
        TABLE_URI => &["end-cell-address", "end-x", "end-y", "table-background"],
        PRESENTATION_URI => &["class-names", "style-name"],
        _ => &[],
    };
    allowed.contains(&local)
}

/// Whether the element `local` of the namespace `uri` is of the words a `draw:custom-shape` holds before its geometry (the schema's `draw-text`).
fn custom_takes_words(uri: Option<&str>, local: &str) -> bool {
    matches!((uri, local), (Some(markup::scan::TEXT_URI), "p" | "list") | (Some(TABLE_URI), "table"))
}

/// **A child of ODF's namespaces kept on a shape written as a custom shape**, written as `text`: words go before the geometry, where ODF puts a custom shape's text, and any other element is carried
/// in DiaCraft's data.
fn place_in_custom(
    kind: Kind,
    out: &mut KeptMarkup,
    (el, stood_after): (&diacraft_doc::RawElement, u32),
    (text, uri, declared): (&str, Option<&str>, &[(String, String)]),
) -> bool {
    if kind != Kind::Custom || !uri.is_some_and(crate::ext::odf14::is_standards_namespace) {
        return false;
    }
    if custom_takes_words(uri, local_of(&el.name)) {
        out.words.push_str(text);
    } else {
        out.carried.kept.push(stood_after, diacraft_doc::RawNode::Element(with_declarations(el, declared)));
    }
    true
}

/// `el` with the declarations `declared` on it, ahead of its attributes: the element as a read of its markup gives it.
fn with_declarations(el: &diacraft_doc::RawElement, declared: &[(String, String)]) -> diacraft_doc::RawElement {
    let mut out = el.clone();
    if !declared.is_empty() {
        let declarations = declared.iter().map(|(prefix, uri)| (format!("xmlns:{prefix}"), uri.clone()));
        let own = el.attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned()));
        out.attrs = diacraft_doc::RawAttrs::from_pairs(declarations.chain(own));
    }
    out
}

/// **A new object, and a new text box that holds more than its text, are written unflipped with their flips in DiaCraft's data**, so that their standard points are named by place, as those of a
/// shape of the file whose element says no flips of its own are (item 7 of the bullet on objects written again): `placed` gets the shapes among `prepared`,
/// which are the new shapes a connector is glued to at a point, that are written so.
fn placed_new_targets(placed: &mut HashMap<u32, Placed>, news: &[NewShape], prepared: &HashMap<usize, Prepared>, diff: &PageDiff) {
    for (i, made) in prepared {
        let Some(n) = news.get(*i) else { continue };
        let by_place = made.kind == Kind::Object
            || (made.kind == Kind::Plain && made.read.as_ref().is_some_and(crate::write::model::shapes_as_read::text_box_keeps_element));
        if let (true, Some(&across)) = (by_place, diff.target_flips.get(&n.shape.id)) {
            placed.insert(n.shape.id, Placed { beside: false, across });
        }
    }
}

/// The number of glue points a geometry element lists **that the reader makes rows of**: the pairs of numbers of its `draw:glue-points`, but none for a geometry the reader stops at before
/// it reads them (a fontwork, a view box with no width or height: [`crate::read::reads_no_glue_points`]). The shape then has the four standard rows and the points it lists
/// make no row, so the rows a file's `draw:glue-point` elements did not make are not "the listed points from row 0" (the rows were counted as if they were, the marker was
/// written and a connector's end went 4 on).
fn listed_glue_points(el: &diacraft_doc::RawElement) -> Listed {
    let value = |local: &str| el.attrs.iter().find(|(name, _)| local_of(name) == local).map(|(_, value)| value);
    if crate::read::reads_no_glue_points(value("text-path"), value("viewBox")) {
        return Listed { count: 0, shares: None };
    }
    let Some(points) = value("glue-points") else { return Listed { count: 0, shares: None } };
    let count = points.split_ascii_whitespace().count() / 2;
    // Where they are, as shares of the frame, when the element's view box and its numbers say so plainly (a point that is `$0` or an equation is no place here): what tells a shape whose
    // rows start with them from one that has the four standard rows first (`rows_are_own`).
    let shares = value("viewBox").and_then(|text| crate::read::elements::geometry::view_box(text)?.ok()).and_then(|vb| {
        let numbers: Option<Vec<f64>> = points.split_ascii_whitespace().map(|t| t.parse::<f64>().ok().filter(|n| n.is_finite())).collect();
        let numbers = numbers?;
        (numbers.len() == 2 * count).then(|| numbers.as_chunks::<2>().0.iter().map(|[x, y]| vb.share(*x, *y)).collect())
    });
    Listed { count, shares }
}

/// The geometry element `el` with each `draw:handle` given the attributes ODF 1.4 asks a handle for: **`draw:handle-position-x` and `-y`**, or, for a polar handle
/// (one that has `draw:handle-polar`), **`draw:handle-polar-pole-x` and `-y`** with `draw:handle-polar-radius` and `-angle`, from the two values of the deprecated `draw:handle-position`
/// and `draw:handle-polar` that ODF 1.2 and the programs that write it give (ODF 1.4 Part 3 §19.191 to §19.196). The package is written as ODF 1.4, and its schema
/// has a handle state those (the handles of 164 visits were refused); the deprecated attributes stay as they were, so a program that reads them reads the same handle.
/// `None` when no handle lacks them (the element is written as it is), and for a handle whose values are not two.
pub(crate) fn handles_of_1_4(el: &diacraft_doc::RawElement) -> Option<diacraft_doc::RawElement> {
    fn two(value: &str) -> Option<(&str, &str)> {
        let mut parts = value.split_ascii_whitespace();
        let (a, b) = (parts.next()?, parts.next()?);
        parts.next().is_none().then_some((a, b))
    }
    fn stated(handle: &diacraft_doc::RawElement) -> Option<diacraft_doc::RawAttrs> {
        let prefix = handle.name.split_once(':').map(|(p, _)| p)?;
        let get = |local: &str| handle.attrs.get(&format!("{prefix}:{local}"));
        let position = get("handle-position").and_then(two);
        let mut add: Vec<(String, String)> = Vec::new();
        match get("handle-polar").and_then(two) {
            Some((x, y)) if get("handle-polar-pole-x").is_none() && get("handle-polar-pole-y").is_none() => {
                add.push((format!("{prefix}:handle-polar-pole-x"), x.to_owned()));
                add.push((format!("{prefix}:handle-polar-pole-y"), y.to_owned()));
                if let Some((radius, angle)) = position {
                    if get("handle-polar-radius").is_none() {
                        add.push((format!("{prefix}:handle-polar-radius"), radius.to_owned()));
                    }
                    if get("handle-polar-angle").is_none() {
                        add.push((format!("{prefix}:handle-polar-angle"), angle.to_owned()));
                    }
                }
            }
            Some(_) => {}
            None => {
                let (x, y) = position?;
                if get("handle-position-x").is_some() || get("handle-position-y").is_some() {
                    return None;
                }
                add.push((format!("{prefix}:handle-position-x"), x.to_owned()));
                add.push((format!("{prefix}:handle-position-y"), y.to_owned()));
            }
        }
        if add.is_empty() {
            return None;
        }
        let mut attrs = handle.attrs.clone();
        for (k, v) in add {
            attrs.push(&k, &v);
        }
        Some(attrs)
    }
    let mut changed = false;
    let mut children = el.children.clone();
    for child in &mut children {
        let diacraft_doc::RawNode::Element(handle) = child else { continue };
        if local_of(&handle.name) != "handle" {
            continue;
        }
        if let Some(attrs) = stated(handle) {
            handle.attrs = attrs;
            changed = true;
        }
    }
    changed.then(|| diacraft_doc::RawElement { name: el.name.clone(), attrs: el.attrs.clone(), children })
}

/// Whether a shape's child of the namespace `uri` and the local name `local` is one the ODF 1.4 schema puts before the shape's text (`common-draw-shape-accessibility`, then
/// `office-event-listeners`, then `draw-glue-point`, in `draw-rect`, `draw-custom-shape`, `draw-line` and the others; after the content in `draw-frame`).
pub(crate) fn goes_before_text(uri: Option<&str>, local: &str) -> bool {
    matches!(
        (uri, local),
        (Some(markup::scan::SVG_URI), "title" | "desc")
            | (Some(markup::scan::OFFICE_URI), "event-listeners")
            | (Some(markup::scan::DRAW_URI), "glue-point")
    )
}

/// The ODF namespace the writer's own prefix `prefix` stands for on a new element, by the prefixes it writes it under.
fn writer_uri(pfx: &markup::emit::Pfx, prefix: &str) -> Option<&'static str> {
    [
        (&pfx.draw, markup::scan::DRAW_URI),
        (&pfx.svg, markup::scan::SVG_URI),
        (&pfx.fo, markup::scan::FO_URI),
        (&pfx.style, markup::scan::STYLE_URI),
        (&pfx.text, markup::scan::TEXT_URI),
    ]
    .into_iter()
    .find(|(p, _)| p.as_str() == prefix)
    .map(|(_, uri)| uri)
}

/// The local name of a name as written.
fn local_of(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// The number in an id of the form `id` and digits (`id12`): the ids the writer makes are of that form, and a new one is given the number above the largest the file holds.
/// An id with more than 18 digits, or with none, has no number (the part scan of a file has the same rule: [`crate::write::markup::scan`]).
pub(crate) fn id_number(id: &str) -> Option<u64> {
    id.strip_prefix("id")
        .filter(|digits| !digits.is_empty() && digits.len() <= 18 && digits.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|digits| digits.parse().ok())
}

/// The name the reader gives a shape of the file as the model writer writes it: its `xml:id`, else its `draw:id`, as it was read. A shape that holds neither has none.
///
/// **A `draw:id` that stands alone is written beside an `xml:id` of the same value** in a part of ODF 1.2 or later, which is every part the model writer makes: the schema of ODF 1.2 and later
/// takes `draw:id` only there (a file of ODF 1.0 or 1.1 has no `xml:id` to say it with, so a visit of one raised it to 1.4 with the `draw:id` alone). Both are an NCName in every version, and
/// **a value that is none is no id**: it is written in neither attribute, the shape has no name, and a connector glued to it is given one of the writer's own. A part that declares ODF 1.0 or
/// 1.1 (`legacy`) says `draw:id` as the shape held it.
fn held_name(shape: &diacraft_doc::Shape, legacy: bool) -> Option<&str> {
    let raw = &shape.ext.get()?.odf.kept.raw;
    match (raw.get("xml:id"), raw.get("draw:id")) {
        (Some(xml), _) => Some(xml),
        (None, Some(draw)) if legacy || markup::kept::is_ncname(draw) => Some(draw),
        _ => None,
    }
}

/// The attributes a shape kept, **with the `xml:id` a `draw:id` that stands alone needs beside it** (see [`held_name`]): put before the `draw:id`, equal to it, as the splice
/// writes the pair, in a part of ODF 1.2 or later (`legacy` is false) and for a shape that holds no `xml:id` of its own. A `draw:id` that is no NCName is left out, and counted (the second
/// of the pair that is given back): it is written in neither attribute. The list is made by `try_reserve`.
fn with_paired_ids(raw: &diacraft_doc::RawAttrs, legacy: bool) -> Result<(Attrs<'_>, usize), WriteError> {
    let pair = !legacy && raw.get("xml:id").is_none();
    let mut held: Vec<(&str, &str)> = Vec::new();
    held.try_reserve(raw.len().saturating_add(1))
        .map_err(|_| WriteError::Limit { what: "memory for the attributes of a new shape", max: raw.len() as u64 })?;
    let mut left = 0usize;
    for (name, value) in raw.iter() {
        if name == "draw:id" && pair {
            if !markup::kept::is_ncname(value) {
                left = left.saturating_add(1);
                continue;
            }
            held.push(("xml:id", value));
        }
        held.push((name, value));
    }
    Ok((held, left))
}

/// The namespace scope a new shape is written under: a shape put into a group of the file is a child of that element, under what it binds, and any other of the page.
fn scope_of_new(n: &NewShape, scan: &ScanPage) -> u32 {
    n.in_group.and_then(|g| scan.shape(g)).map_or(scan.scope, |g| g.scope)
}

/// Whether a one-dimensional shape is a figure of a fixed geometry that is not routed: its route cells are the fixed geometry's own, `ShapeRouteStyle` 16 with
/// `ConLineRouteExt` 1 or none beside it (the style the master of such a figure holds, which a reroute leaves alone).
fn is_fixed_figure(sheet: &Sheet) -> bool {
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    sheet.cell("BeginX").is_some()
        && number("ShapeRouteStyle") == Some(16.0)
        && sheet.cell("ConLineRouteExt").is_none_or(|_| number("ConLineRouteExt") == Some(1.0))
}

/// Whether the `Geometry` of a line is the line between its ends as a drawn line writes it (the reference's own rows): one section of its
/// flags, with a move to `Width*0` and `Y` 0 and a line to `Width*1` and `Y` 0. It is written as a `draw:line` at any angle; the reader's form for that
/// element ([`is_line_outline`]) has the value 0 for the first `X`, so the rows ride in DiaCraft's data.
fn is_drawn_line_outline(sheet: &Sheet) -> bool {
    let sections: Vec<&std::sync::Arc<diacraft_doc::Section>> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    let [section] = sections.as_slice() else { return false };
    if section.ix != Some(0) || section.cells.keys().any(|name| !SECTION_FLAGS.contains(&name.as_str())) || section.rows.len() != 2 {
        return false;
    }
    let (Some(a), Some(b)) = (section.rows.first(), section.rows.get(1)) else { return false };
    let formula = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned);
    let zero = |row: &diacraft_doc::Row, cell: &str| {
        row.cells.get(cell).is_some_and(|c| c.formula.text().is_none() && c.value.as_ref().and_then(|v| v.number()) == Some(0.0))
    };
    a.row_type.as_deref() == Some("MoveTo")
        && b.row_type.as_deref() == Some("LineTo")
        && formula(a, "X").as_deref() == Some("Width*0")
        && zero(a, "Y")
        && formula(b, "X").as_deref() == Some("Width*1")
        && zero(b, "Y")
        && a.cells.len() == 2
        && b.cells.len() == 2
}

/// Whether the `Geometry` of a line is what the reader gives a `draw:line`: one section with a move to the origin and a line along the frame.
fn is_line_outline(sheet: &Sheet) -> bool {
    let sections: Vec<&std::sync::Arc<diacraft_doc::Section>> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    let [section] = sections.as_slice() else { return false };
    if section.ix != Some(0) || !section.cells.is_empty() || section.rows.len() != 2 {
        return false;
    }
    let number = |row: &diacraft_doc::Row, cell: &str| {
        row.cells.get(cell).and_then(|c| match c.formula {
            diacraft_doc::FormulaSlot::Absent => c.value.as_ref()?.number(),
            _ => None,
        })
    };
    let (Some(a), Some(b)) = (section.rows.first(), section.rows.get(1)) else { return false };
    let formula = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned);
    a.row_type.as_deref() == Some("MoveTo")
        && b.row_type.as_deref() == Some("LineTo")
        && number(a, "X") == Some(0.0)
        && number(a, "Y") == Some(0.0)
        && formula(b, "X").as_deref() == Some("Width*1")
        && number(b, "Y") == Some(0.0)
        && a.cells.len() == 2
        && b.cells.len() == 2
}

/// The turn of a new 2-D shape (radians, counterclockwise, in (-pi, pi]) and its mirrors (`FlipX`, `FlipY`) as the frame `parent` shows them (the product of the shape's own flips
/// and of every group's round it), from its pose. The linear part of a pose is the turn after the flips (`own::local_to_parent`), so with the flips undone it is the turn alone; what is
/// neither (a scale or a shear) is refused in words.
pub(in crate::write) fn turn_and_flips(sheet: &Sheet, pose: &own::Pose, parent: PageTurn) -> Result<(f64, (bool, bool)), WriteError> {
    let words = WriteError::Unsupported("a new shape whose frame is not numbers");
    let flips = own::page_flips(sheet, parent).ok_or(words)?;
    let angle = own::turn_of(&own::unflipped(pose, flips)).ok_or(WriteError::Unsupported("a new shape that is scaled or sheared"))?;
    Ok((angle, (flips.0 == -1.0, flips.1 == -1.0)))
}

/// The frame a read rebuilds a shape in, from its own cells (`here`, its pose in its parent's frame): the centre and the size in that frame, and the shape's own turn and flips. The group round a
/// shape that is turned or flipped is read back turned or flipped, and takes its members into its frame; where it is not, the markup's page pose is what is read, and what DiaCraft's
/// data carries is written as the page shows it (`ext::native::turn_cells_on_page`).
pub(in crate::write) fn own_frame(sheet: &Sheet, here: &own::Pose, (w, h): (f64, f64)) -> Result<native::Frame, WriteError> {
    let (angle, flip) = turn_and_flips(sheet, here, PageTurn::NONE)?;
    Ok(native::Frame::TwoD { cx: here.centre.0, cy: here.centre.1, w, h, angle, flip })
}

/// The glue id ODF gives the row `row` of a shape: the four side middles map as DiaCraft's basic shapes order them, and beside exactly one flip of a shape
/// whose standard points LibreOffice numbers on the frame it draws (`flipped`: `read::connectors::glue_row_beside`), rows 1 and 3 are its points 1 and 3.
pub(crate) fn glue_id(row: u32, flipped: bool) -> u32 {
    crate::read::glue_row_beside(row, flipped)
}

/// The glue id of row `row` of the group `group` of the page `page` when the caller says the group's first four rows are on the sides in an order of their own ([`crate::write::WriteOptions::group_sides`]);
/// `None` for any other shape and for a row past the fourth.
fn side_glue_id(sides: &crate::write::GroupSides, page: Option<u32>, group: u32, row: u32) -> Option<u32> {
    sides.get(&(page?, group))?.get(usize::try_from(row).ok()?).copied()
}

/// The glue id a connector names the row `row` of a shape by: the row four on for a shape whose rows are its own glue points (`own`), the side the caller says the row is on (`side`,
/// [`side_glue_id`]: a group whose rows are the four side middles in an order of their own), a standard point by its place for a shape whose element says no flips of its own (`placed`), else
/// [`glue_id`]'s.
fn glue_point(row: u32, own: bool, side: Option<u32>, placed: Option<&Placed>, flipped: bool) -> Option<u32> {
    match placed {
        _ if own => row.checked_add(4),
        _ if side.is_some() => side,
        Some(placed) if row < 4 => Some(placed.id(row)),
        _ => Some(glue_id(row, flipped)),
    }
}

/// Whether a new 2-D shape is written with its connection points as its geometry's own glue points: a custom shape whose rows are not
/// the four side middles the reader gives every shape, and that [`super::geometry::glue_points_text`] can write.
fn writes_own_glue(sheet: &Sheet) -> bool {
    !standard_connection(sheet) && super::geometry::glue_points_text(sheet).is_some()
}

/// Whether the rows of a new custom shape are numbered from its first listed glue point, so that glue id *r* + 4 is row *r* and the shape's style says so (`diacraft:glue="own"`).
/// `held` is the number of glue points the geometry element the file held lists (`Some` when the shape writes that element back as it was, which keeps the file's glue
/// ids), and `None` when the geometry is made from the rows.
///
/// **A shape that writes its file's geometry has the numbering its file had**: a custom shape of a file that lists *k* glue points has either the four standard rows and
/// the listed ones from row 4 (the reader's numbering: glue id *g* is row *g*) or, when its style said `own`, the listed ones from row 0. The rows apart from those a `draw:glue-point`
/// element of the file made tell which: the first are 4 + *k* and the second are *k*. A shape that makes its geometry from the rows numbers them as its own when it writes them so.
fn rows_are_own(sheet: &Sheet, held: Option<&Listed>) -> bool {
    match held {
        Some(listed) => listed.count > 0 && (rows_beside_held_glue(sheet) == listed.count || listing_leads_the_rows(sheet, listed)),
        None => writes_own_glue(sheet),
    }
}

/// Whether the rows of a shape that writes the geometry its file held **start with the points that geometry lists**: the first rows are those points, in place, and the
/// rows 4 on are not (a shape whose rows are the four standard ones and then the listed points has them from row 4). Which a count cannot tell once the session added rows: a shape
/// of *k* listed points that was doubled has more rows than the *k* the count asks for, and was taken for one with the four standard rows first, its marker dropped and its connectors' glue
/// numbered as the other kind's. A shape with a row a `draw:glue-point` of the file made is judged by the count alone, and so is one whose geometry says its points otherwise
/// than as plain numbers.
fn listing_leads_the_rows(sheet: &Sheet, listed: &Listed) -> bool {
    let Some(shares) = listed.shares.as_ref().filter(|shares| shares.len() == listed.count) else { return false };
    let Some(points) = super::geometry::glue_points_of(sheet) else { return false };
    if rows_beside_held_glue(sheet) != points.len() {
        return false;
    }
    let near = |p: f64, q: f64| (p - q).abs() <= 1e-6;
    let at = |from: usize| {
        points
            .get(from..from.saturating_add(listed.count))
            .is_some_and(|rows| rows.iter().zip(shares).all(|(p, (x, y))| near(p.x, *x) && near(p.y, *y)))
    };
    at(0) && !at(4)
}

/// Whether the connection rows of a shape the `.odg` reader made are **its own glue points**, listed from row 0 by its geometry (`diacraft:glue="own"`): the shape keeps the
/// `draw:enhanced-geometry` its file had, which lists *k* glue points, and the rows no `draw:glue-point` element made are *k* in number. Such a shape has no standard rows 0 to 3, so
/// the four standard points LibreOffice puts a connector glued to the whole of the shape on are not its rows (the engine's takes the middles of the frame's sides). The
/// answer is the writer's own rule for the shape ([`rows_are_own`]): the count of the rows no element made, and, once a doubling has put the count out, the places the geometry lists (
/// a halving that leaves fewer rows than the geometry lists still puts it out until the file is read again).
pub fn rows_are_listed_glue(shape: &diacraft_doc::Shape) -> bool {
    let Some(el) = styling::held::enhanced_geometry(shape, |e| local_of(&e.name) == "enhanced-geometry") else { return false };
    rows_are_own(&shape.sheet, Some(&listed_glue_points(el)))
}

/// How many rows of the `Connection` section a `draw:glue-point` element of the file did not make (the row has no held element, or the element's stamp is not the row's now).
fn rows_beside_held_glue(sheet: &Sheet) -> usize {
    let mut count = 0usize;
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Connection") {
        for row in &section.rows {
            let made_by_element = row
                .ext
                .get()
                .and_then(|e| e.odf.held.as_ref())
                .is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue && h.stamp == Some(diacraft_doc::stamp_row(row)));
            if !made_by_element {
                count = count.saturating_add(1);
            }
        }
    }
    count
}

/// The scan's kinds of element whose four standard glue points LibreOffice numbers on the frame it draws (`read::shapes::glue_flipped`).
fn glue_on_frame(kind: markup::scan::Kind) -> bool {
    use crate::write::markup::scan::Kind as K;
    matches!(kind, K::Custom | K::Rect | K::Ellipse | K::Circle | K::Frame)
}

/// Whether the point of the `Connection` row `row` is inside the box the shape's turned frame takes up on the page, where LibreOffice leaves a custom shape's own glue point
/// ([`NamedPoint::Listed`]): its share of that box from the box's centre is no more than a half each way, to a thousandth. A row that is no place is not inside.
fn row_inside(sheet: &Sheet, row: u32, frame: &super::geometry::GlueFrame) -> bool {
    let found = sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter()).find(|r| !r.del && r.ix == Some(row));
    let number = |name: &str| found?.cells.get(name)?.value.as_ref()?.number();
    let (Some(x), Some(y)) = (number("X"), number("Y")) else { return false };
    frame.place.page_share((x, y), frame.size).is_some_and(|(across, down)| across.abs() <= 0.501 && down.abs() <= 0.501)
}

/// Whether the sheet's `Connection` rows are DiaCraft's four side middles: then they come back as they are.
fn standard_connection(sheet: &Sheet) -> bool {
    sheet.sections.iter().find(|s| s.name.as_str() == "Connection").is_some_and(|section| standard_rows(&section.rows))
}

/// Whether the sheet's `Connection` rows come back as they are: DiaCraft's four side middles ([`standard_connection`]), or, **on the model path**, the four followed by rows that a
/// `draw:glue-point` of the file made and that are unchanged since (the element held beside each row has the row's stamp), which the model path writes back with the shape's kept markup
/// ([`Editor::kept_markup`]) and the reader reads again as the same rows with the same elements held (such a section was carried whole in tier 2, and the rows read back
/// from it had lost their elements, which the check after the save named as a connection that differs).
pub(in crate::write) fn rebuilt_connection(sheet: &Sheet, model_path: bool) -> bool {
    if standard_connection(sheet) {
        return true;
    }
    let Some(section) = sheet.sections.iter().find(|s| s.name.as_str() == "Connection").filter(|_| model_path) else { return false };
    let (standard, held) = section.rows.split_at(section.rows.len().min(4));
    standard_rows(standard) && crate::ext::docfile::held_glue_rows(held)
}

/// Whether `rows` are DiaCraft's four side middles, in order.
fn standard_rows(rows: &[std::sync::Arc<diacraft_doc::Row>]) -> bool {
    let shares = [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)];
    if rows.len() != 4 {
        return false;
    }
    let share = |row: &diacraft_doc::Row, cell: &str, axis: &str| -> Option<f64> {
        let c = row.cells.get(cell)?;
        match c.formula.text() {
            None => c.value.as_ref()?.number().filter(|n| *n == 0.0).map(|_| 0.0),
            Some(f) if f == axis => Some(1.0),
            Some(f) => f.strip_prefix(axis)?.strip_prefix('*')?.parse::<f64>().ok(),
        }
    };
    // The reader's rows hold the directions a connector leaves by and `Type` 0 as well, and nothing else: rows that hold other
    // cells, or other directions, are not what the reader rebuilds. A row that says none of the three is the shares alone (the engine's new shapes):
    // the reader gives it the standard ones, which is what the model's silence means.
    let directions = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
    let constant = |row: &diacraft_doc::Row, cell: &str, want: f64| {
        row.cells.get(cell).is_some_and(|c| {
            matches!(c.formula, diacraft_doc::FormulaSlot::Absent)
                && c.extra.is_none()
                && c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(want)
        })
    };
    rows.iter().zip(shares).zip(directions).all(|((row, (x, y)), (dx, dy))| {
        share(row, "X", "Width") == Some(x)
            && share(row, "Y", "Height") == Some(y)
            && (!row.cells.contains_key("DirX") || constant(row, "DirX", dx))
            && (!row.cells.contains_key("DirY") || constant(row, "DirY", dy))
            && (!row.cells.contains_key("Type") || constant(row, "Type", 0.0))
            && row.cells.keys().all(|name| matches!(name.as_str(), "X" | "Y" | "DirX" | "DirY" | "Type"))
    })
}

/// Sets the numbers a line end's attributes are worked out from (`own::decide_line_end`), **as the file will hold them**: the width of a marker is the mark's spread times a size
/// that is the class's base plus the line's weight, and the reader works the class back from the width and the weight *the file* gives the line. A line weight that is not written
/// natively (a formula, the cell of a style sheet, any value no attribute says) is tier 2, so the file's line has the weight its style gives and not the model's: the marker is made
/// for that weight, or the class read back is another (a size of 4 beside a line weight that was a formula read back as 2).
fn line_end_numbers(edit: &mut StyleEdit, sheet: &Sheet) {
    own::decide_line_end(edit, sheet, |_| None);
    if !edit.changes.iter().any(|(c, _)| *c == "LineWeight") {
        edit.line.retain(|(name, _)| *name != "LineWeight");
    }
    // The same for the cap, which the form of a dash follows: a cap the file does not state is the round one for the dash's name, as the reader's is.
    if !edit.changes.iter().any(|(c, _)| *c == "LineCap") {
        edit.line.retain(|(name, _)| *name != "LineCap");
    }
}

/// Whether the style cell `name` is a line end's size that no end stands beside in `sheet`: the end's cell is none, or is the number 0 (no end). The file's markers cannot say
/// such a size, so it is not a cell written natively.
fn sizes_nothing(sheet: &Sheet, name: &str) -> bool {
    let end = match name {
        "BeginArrowSize" => "BeginArrow",
        "EndArrowSize" => "EndArrow",
        _ => return false,
    };
    sheet.cell(end).and_then(|c| c.value.as_ref()?.number()).is_none_or(|n| n == 0.0)
}

/// [`native_style`], for a shape an `.odg` reader made when `read` (its colours are in capitals: [`native::style_reproduced_read`]). **With `fx`, a gradient or a hatch the cells say is
/// written as a display form of DiaCraft's own** ([`crate::write::styling::fx`]): its attributes come last, and the cells that stand for it are written or carried as it says.
pub(crate) fn native_style_as(sheet: &Sheet, allowed: &[&str], read: bool, fx: bool) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    native_style::native_style_as(sheet, allowed, read, fx)
}

/// The note a new shape makes whose line is drawn with a master as its pattern (`LinePattern` 254): the file holds a solid line for it. `None` for any other shape.
fn line_pattern_note(page: usize, shape: &diacraft_doc::Shape) -> Option<crate::SaveNote> {
    (shape.sheet.cell("LinePattern").and_then(|c| c.value.as_ref()?.number()) == Some(254.0))
        .then_some(crate::SaveNote::LinePatternSolid { page, shape: shape.id })
}

/// The style of a text face ([`super::groups::FaceMark::Text`]): no fill and no line, so that the face draws only the words, and what the sheet that holds the words says of
/// them natively, its margins and the vertical alignment of its text.
fn text_face_ops(sheet: &Sheet) -> Vec<Op> {
    let mut only = Sheet::default();
    for name in ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "VerticalAlign"] {
        if let Some(cell) = sheet.cells.get(name) {
            only.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
        }
    }
    let (_, mut ops, _) = native_style_as(&only, &[], false, false);
    for local in ["fill", "stroke"] {
        ops.retain(|o| !(o.ns == Ns::Draw && o.local == local));
        ops.push(Op { prop: 0, ns: Ns::Draw, local, val: Val::Text("none".to_owned()) });
    }
    ops
}

/// Whether the new shape `t` is a connector that an end may be glued to: one with begin and end cells that is not written as the outline it draws (`poly`) and has a route, or glue
/// of its own (`linked`), which is what makes a new one-dimensional shape a connector and not a line.
fn is_new_connector(t: &NewShape, poly: bool, linked: bool) -> bool {
    let sheet = &*t.shape.sheet;
    sheet.cell("BeginX").is_some() && !poly && (sheet.cell("ShapeRouteStyle").is_some() || sheet.cell("ConLineRouteExt").is_some() || linked)
}

/// Whether a new shape is a line a drawing tool made: a 1-D shape of its own, of no master, whose rows are a drawn line's.
fn is_drawn_line(t: &NewShape) -> bool {
    let sheet = &*t.shape.sheet;
    sheet.cell("BeginX").is_some() && t.shape.master.is_none() && t.shape.children.is_empty() && is_drawn_line_outline(sheet)
}

/// The points a drawn line writes as its `draw:glue-point` elements, and the frame LibreOffice measures them in: one
/// for each row of its `Connection` section, row r with the id r + 4. The line's style then says its rows are its own (`diacraft:glue="own"`), so that the reader gives it no standard rows.
/// `Some` with none for a line with no row: it is marked too, so that a point added to it later, in a save into the file, is numbered the same way. `None` for any other shape, and for a
/// drawn line whose rows no element can say (the four side middles every line is read with among them): an end glued to such a line is written free.
fn drawn_line_glue(n: &NewShape) -> Option<(Vec<super::geometry::GluePoint>, super::geometry::GlueFrame)> {
    let sheet = &*n.shape.sheet;
    if !is_drawn_line(n) || standard_connection(sheet) {
        return None;
    }
    let frame = super::geometry::GlueFrame::of_line(sheet, n.outer_turn.then(sheet)?)?;
    let has_rows = sheet.sections.iter().any(|s| s.name.as_str() == "Connection" && !s.rows.is_empty());
    let points = if has_rows { super::geometry::glue_points_of(sheet)? } else { Vec::new() };
    let said = points.iter().enumerate().all(|(row, p)| super::geometry::glue_point_attributes(row.saturating_add(4), p, &frame).is_some());
    said.then_some((points, frame))
}

/// Where the new connector `shape` has its begin or its end, on the page in millionths of an inch: what the markup says of an end that is written free is judged by it when the file is read.
/// The markup is the page's, so the cells of a member of a group are taken through the groups round it (`NewShape::outer`).
fn written_place(shape: &NewShape, begin: bool) -> Option<(i64, i64)> {
    let sheet = &*shape.shape.sheet;
    let (x, y) = if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite() && v.abs() < 1.0e9);
    own::place_micro(shape.outer.apply(number(x)?, number(y)?))
}

/// Whether the new shape at `i` is a shape an end may be glued to as to a connector: a new connector, or a drawn line whose points no element can say (`unnamed_lines`). `polys` are the
/// new shapes written as the outline they draw ([`Editor::polys_of`]).
fn is_connector_new(
    news: &[NewShape],
    i: usize,
    (polys, unnamed_lines): (&[Option<splice::shapes::poly::Placed>], &HashSet<usize>),
    by_connector: &HashMap<u32, Vec<&Connect>>,
) -> bool {
    unnamed_lines.contains(&i)
        || news.get(i).is_some_and(|t| is_new_connector(t, polys.get(i).is_some_and(Option::is_some), by_connector.contains_key(&t.shape.id)))
}

/// The glue of the new ends that are glued to a point of a connector, by the connector they belong to: written free where DiaCraft draws them (LibreOffice cannot hold glue to a connector), with the glue carried in DiaCraft's data.
fn glue_onto_connectors(
    by_connector: &HashMap<u32, Vec<&Connect>>,
    is_target: &dyn Fn(u32) -> bool,
    (news, new_at): (&[NewShape], &HashMap<u32, usize>),
) -> HashMap<u32, Vec<payload::Glue>> {
    let mut onto: HashMap<u32, Vec<payload::Glue>> = HashMap::new();
    for (from, list) in by_connector {
        for c in list.iter().filter(|c| c.to_part.is_some_and(|p| p >= 100) && is_target(c.to_sheet)) {
            let Some(to_cell) = c.to_cell.as_deref().filter(|cell| !cell.is_empty()) else { continue };
            let begin = c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin"));
            // The place is what the reader judges the glue by: an end with none is not carried.
            let Some(at) = new_at.get(from).and_then(|i| news.get(*i)).and_then(|n| written_place(n, begin)) else { continue };
            onto.entry(*from).or_default().push(payload::Glue {
                begin,
                to_sheet: c.to_sheet,
                to_part: c.to_part,
                from_part: c.from_part,
                to_cell: to_cell.to_owned(),
                at,
            });
        }
    }
    onto
}

/// Padding for the horizontal displacement of an upright, centred label from the middle leg of
/// the symmetric orthogonal bend in the N3 control.
fn connector_label_padding(sheet: &Sheet, outer: &Affine, route: &[route::Seg]) -> Option<[f64; 2]> {
    use crate::write::markup::lengths::same;
    use route::Seg::{Line, Move};

    let [Move(start), Line(a), Line(b), Line(end)] = route else { return None };
    let x_mid = f64::midpoint(start.0, end.0);
    let y_mid = f64::midpoint(a.1, b.1);
    if !same(a.0, x_mid) || !same(b.0, x_mid) || !same(start.1, a.1) || !same(b.1, end.1) || same(a.1, b.1) {
        return None;
    }
    let number = |name| sheet.cell(name)?.value.as_ref()?.number().filter(|n| n.is_finite());
    let angle = own::cell_number(sheet, "Angle")? + number("TxtAngle")?;
    if !same(angle.sin(), 0.0)
        || !same(angle.cos(), 1.0)
        || ["FlipX", "FlipY", "TextDirection"].into_iter().any(|name| own::cell_number(sheet, name) != Some(0.0))
        || (outer.a, outer.b, outer.c, outer.d) != (1.0, 0.0, 0.0, 1.0)
        || ["LeftMargin", "RightMargin"].into_iter().any(|name| sheet.cell(name).is_some())
        || sheet.cell("VerticalAlign").is_some_and(|_| number("VerticalAlign") != Some(1.0))
    {
        return None;
    }
    for (pin, size) in [("TxtLocPinX", "TxtWidth"), ("TxtLocPinY", "TxtHeight")] {
        if sheet.cell(pin).is_some() && !same(number(pin)?, number(size)? / 2.0) {
            return None;
        }
    }
    let pin = own::local_to_parent(sheet)?.apply(number("TxtPinX")?, number("TxtPinY")?);
    let (x, y) = outer.apply(pin.0, pin.1);
    if !y.is_finite() || !same(y, y_mid) {
        return None;
    }
    centered_padding(x - x_mid, (end.0 - start.0).abs())
}

/// The centre of the padded area moves by half the difference between its left and right insets.
fn centered_padding(offset: f64, width: f64) -> Option<[f64; 2]> {
    let inset = 2.0 * offset;
    (width.is_finite() && inset.abs() < width && !markup::lengths::same(inset, 0.0)).then(|| [inset.max(0.0), (-inset).max(0.0)])
}

/// The row of a frame's own glue point a connection names by its part (`to_part`): the part less 100, from the row past the [`FRAME_POINTS`] ODF gives every frame; `None` for a
/// connection to no part, to one below 100, or to one of the four.
fn past_frame_point(to_part: Option<u32>) -> Option<u32> {
    to_part?.checked_sub(100).filter(|row| *row >= FRAME_POINTS)
}

/// Whether a new shape is a picture: a foreign shape that holds one (a package or a flat drawing writes it as a frame holding the picture).
pub(crate) fn is_new_picture(shape: &diacraft_doc::Shape) -> bool {
    shape.kind == diacraft_doc::ShapeType::Foreign && shape.foreign.as_ref().is_some_and(|f| f.picture.is_some())
}

/// The attributes of the file's own, by the name the reader keeps them under, that a new element of this kind has no place for **and does not
/// miss**: the ones this writer writes itself (so the shape has them, as its own) and the ids it never copies (an id names one element; a copy has
/// the id of the shape it was copied from, and the writer gives a new shape one only when a connector names it).
fn written_attributes(kind: Kind) -> &'static [&'static str] {
    const CUSTOM: &[&str] =
        &["draw:style-name", "draw:text-style-name", "draw:layer", "draw:name", "xml:id", "draw:id", "svg:width", "svg:height", "svg:x", "svg:y"];
    const LINE: &[&str] =
        &["draw:style-name", "draw:text-style-name", "draw:layer", "draw:name", "xml:id", "draw:id", "svg:x1", "svg:y1", "svg:x2", "svg:y2"];
    const CONNECTOR: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "draw:type",
        "draw:start-shape",
        "draw:start-glue-point",
        "draw:end-shape",
        "draw:end-glue-point",
        "svg:x1",
        "svg:y1",
        "svg:x2",
        "svg:y2",
        "svg:d",
        "svg:viewBox",
    ];
    const GROUP: &[&str] = &["draw:name", "xml:id", "draw:id", "draw:z-index"];
    const POLY: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "svg:x",
        "svg:y",
        "svg:width",
        "svg:height",
        "svg:viewBox",
        "draw:points",
        "svg:d",
    ];
    // A callout and a scene have the corner and the size of a custom shape, a dimension line the ends of a line: the one list holds both.
    const OBJECT: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "svg:width",
        "svg:height",
        "svg:x",
        "svg:y",
        "svg:x1",
        "svg:y1",
        "svg:x2",
        "svg:y2",
    ];
    match kind {
        Kind::Poly => POLY,
        Kind::Object => OBJECT,
        Kind::Custom | Kind::Picture | Kind::Plain => CUSTOM,
        Kind::Line => LINE,
        Kind::Connector => CONNECTOR,
        Kind::Group => GROUP,
    }
}

/// Whether a node of a shape's kept children is something this writer writes in another form: the geometry element of a custom shape, which it
/// writes again from the shape's `Geometry` section.
fn written_element(kind: Kind, node: &diacraft_doc::RawNode) -> bool {
    matches!((kind, node), (Kind::Custom, diacraft_doc::RawNode::Element(e)) if &*e.name == "draw:enhanced-geometry")
}

/// What a new shape holds that this save does not write, as a note, or `None` when it holds nothing of the kind.
/// `model_left` is, on the model path, what [`Editor::kept_markup`] left out of the markup the shape kept of its file (attributes, and elements and other nodes), which is all of it that
/// is not written there.
fn unwritten(page: usize, shape: &diacraft_doc::Shape, kind: Kind, model_left: Option<(usize, usize)>) -> Option<crate::SaveNote> {
    let written = written_attributes(kind);
    // (A declaration the shape kept beside an attribute is no attribute of its own.)
    let missing =
        |raw: &diacraft_doc::RawAttrs| raw.iter().filter(|(name, _)| !written.contains(name) && markup::kept::declared_by(name).is_none()).count();
    let nodes = |kept: &diacraft_doc::Passthrough| {
        kept.iter()
            .filter(|p| match &p.node {
                diacraft_doc::RawNode::Text(t) => !t.trim().is_empty(),
                node => !written_element(kind, node),
            })
            .count()
    };
    // What the shape keeps of an `.odg` it was copied from (its `odf` slot) is as unwritten as what a VSDX shape keeps in `raw` and `passthrough`.
    // (The model path writes back what the shape keeps of the file it was read from, and counts what it left out: `Editor::kept_markup`.)
    let (odf_raw, odf_kept) = match model_left {
        Some(left) => left,
        None => shape.ext.get().map_or((0, 0), |d| (missing(&d.odf.kept.raw), nodes(&d.odf.kept.kept))),
    };
    // What the VSDX file held of the shape that no ODF markup says (its attributes and elements, `Data1` to `Data3`, its foreign data) rides in the shape's own style, and is no
    // part of what the file leaves out: only what the shape keeps of an `.odg` it was copied from is.
    let (attributes, elements, data, foreign) = (odf_raw, odf_kept, false, false);
    (attributes > 0 || elements > 0).then_some(crate::SaveNote::NewShapeUnwritten { page, shape: shape.id, attributes, elements, data, foreign })
}

/// The static name of an attribute the writer writes, for the check of the bytes made.
pub(in crate::write) fn static_name(local: &str) -> &'static str {
    match local {
        "x" => "x",
        "y" => "y",
        "width" => "width",
        "height" => "height",
        "x1" => "x1",
        "y1" => "y1",
        "x2" => "x2",
        "y2" => "y2",
        "z-index" => "z-index",
        _ => "d",
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/shapes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/elements/shapes/kani_proofs.rs"]
mod kani_proofs;
