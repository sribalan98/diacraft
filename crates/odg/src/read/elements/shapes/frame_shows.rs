//! What a frame shows: the first child this reader supports, or an object it keeps.

mod shape_read;
mod shape_state;
mod style_read;

use crate::read::{Reader, cost, kept, styling, values};

use super::super::alt;

use crate::read::values::cells::{self, Forms};

use super::super::connectors::{self};

use super::super::custom;

use super::super::geometry::{self};

use crate::read::kept::held;

use crate::read::values::names::{Attrs, Names, Ns};

use crate::read::styling::props::{Out, Serves, View};

use crate::read::styling::styles::{Kind, P, Resolved, StyleSet};

use super::super::text;

use crate::read::values::units::{self, Length};

use crate::error::OdgError;

use crate::ext::docfile::Binding;

use crate::ext::member_positions::{AXES, Positions};

use crate::index::{PageShapes, PageSource};

use crate::package::{Package, percent_decode};

use crate::read::Affine;

use crate::read::Kindof;

use crate::read::elements::shapes::Bounds;

use crate::read::elements::shapes::Built;

use crate::read::elements::shapes::Cx;

use crate::read::elements::shapes::MOST_SHARED;

use crate::read::elements::shapes::MemberPositions;

use crate::read::elements::shapes::PageCx;

use crate::read::elements::shapes::Scope;

use crate::read::elements::shapes::ShapeStyle;

use crate::read::elements::shapes::Transform;

use crate::read::elements::shapes::element_cost;

use crate::read::elements::shapes::flips_said;

use crate::read::elements::shapes::frame_of;

use crate::read::elements::shapes::geometry_sections;

use crate::read::elements::shapes::is_object;

use crate::read::elements::shapes::kept_word;

use crate::read::elements::shapes::lists_own_glue;

use crate::read::elements::shapes::member_positions;

use crate::read::elements::shapes::object_label;

use crate::read::elements::shapes::raw_element_in;

use crate::read::elements::shapes::read_transform;

use crate::read::elements::shapes::rectangle;

use crate::read::elements::shapes::row;

use crate::read::elements::shapes::take_declarations;

use crate::read::elements::shapes::turned;

use crate::write::{elements, elements::groups::FaceMark};

use diacraft_container::base64::sextet;

use diacraft_container::xml::{El, Node};

use diacraft_doc::{Cell, CellName, ForeignData, Kept, Links, Media, Passthrough, RawAttrs, RawNode, Row, RowKey, Section, Shape, Sheet};

use std::collections::HashSet;

use std::rc::Rc;

use std::sync::Arc;

/// The name of the `User` row of a shape whose text holds the frame of an object (a copy of the shape could not carry the object, which the model keeps no part of): its
/// `Value` says what is in the text. The row is the model's, like `ODFObject` is: the file has no place for it and needs none.
pub const TEXT_OBJECT_ROW: &str = "ODFTextObject";

/// The bytes of inline data looked through for the root of an SVG.
const SVG_HEAD: usize = 64 * 1024;

/// What a `Connect` row costs the item cap: its place in the page's list and its two small names, by the law of the memory tests
/// ([`crate::read::cost::CONNECT`]).
const CONNECT_ITEMS: usize = cost::CONNECT;

/// The most groups one inside another that are read: the tree's own depth cap (200) leaves room for about this many under a page.
const MOST_GROUP_DEPTH: usize = 190;

/// The cells of a group's frame and pose, whose formulas its entry holds.
const FRAME_FORMULA_CELLS: [&str; 9] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// How far a group's `Angle` in its entry may be from the one rebuilt and be it still, radians (a member group's `Angle` within 1E-9 radians).
const SAME_FRAME_ANGLE: f64 = 1e-9;

/// The cells of a text's block and of its margins and alignment, which a group with no entry takes from its face: the face's `draw:text-areas` and turn, and its style's padding
/// and vertical alignment.
const FACE_TEXT_CELLS: [&str; 12] = [
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtAngle",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
];

/// The cells of a member's place that the group round it measures from its own corner ([`translate`]).
const PLACES: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// What a frame shows: the first child this reader supports, or an object it keeps.
#[derive(Clone, Copy)]
pub(super) enum FrameShows<'t> {
    Text(&'t El),
    Image(&'t El),
    Object,
}

/// Native positions measured during the writer's read of its actual output. A style is identified in its source part.
pub(crate) struct MemberOutput {
    pub source: PageSource,
    pub ordinal: u32,
    pub styles_part: bool,
    pub style: Arc<str>,
    pub actual: Positions,
    pub written: Option<Positions>,
}

/// The units of a shape's `Width` and `Height`, which the cells written after them take.
#[derive(Clone, Copy)]
pub(in crate::read) struct Units {
    pub width: Option<&'static str>,
    pub height: Option<&'static str>,
}

/// **The words of a group's face**: its text and the rows that format it, which the face read as any custom shape is (its markup, and over it DiaCraft's data
/// of the words on its own style while the characters are the ones written).
struct FaceWords {
    text: Arc<diacraft_doc::Text>,
    pub(super) sections: Vec<Arc<diacraft_doc::Section>>,
}

/// What a custom shape's geometry gave besides its sections.
struct CustomMade {
    glue: Vec<Arc<Row>>,
    standard_glue: bool,
    object: Option<&'static str>,
    /// `draw:text-rotate-angle` in degrees, as the file says it (0 when it says none): the shape's `TxtAngle` is made of it once the flips are known ([`text_turn`]).
    text_turn: f64,
}

/// Which children of a shape [`keep_children`] leaves out: a shape's own text, which was read; or, for a frame, the one child it shows.
#[derive(Clone, Copy)]
enum Keep<'t> {
    NotText,
    AllBut(Option<&'t El>),
    /// A group's: its members and the children between them were kept when the members were read.
    Members,
}

/// What a frame's `draw:image` names, as found.
enum Picture {
    Shown(Arc<Media>),
    /// A flat drawing's `draw:image` with an `xlink:href` and no inline data: a file outside the document, which is never opened.
    Linked,
    Missing,
    OverBudget,
}

/// What reading one shape element takes: its element and kind, bindings, read context, page state, scope and numbering.
pub(super) struct ShapeInput<'a, 'c, 's, 't> {
    pub(super) names: &'a mut Names<'t>,
    pub(super) cx: &'a mut Cx<'c>,
    pub(super) el: &'t El,
    pub(super) kind: Kindof,
    pub(super) pcx: &'a mut PageCx,
    pub(super) sc: &'a mut Scope<'s, 't>,
    pub(super) numbered: (u32, u32, bool, Binding),
}
/// What reading a custom shape's geometry takes: its element and bindings, read context, sheet, size, page state and style.
struct CustomIn<'a, 'c, 't> {
    names: &'a mut Names<'t>,
    cx: &'a mut Cx<'c>,
    el: &'t El,
    sheet: &'a mut Sheet,
    size: (f64, f64, Units),
    pcx: &'a mut PageCx,
    style: &'a ShapeStyle,
}
/// What tier 3 found of a shape: the keys of the stale items, the link to a master that went with them, and the natives it made (kept for the writer).
type Judged = (Vec<crate::ext::fingerprint::Key>, Option<crate::index::MasterLink>, Option<crate::ext::tier3::Natives>);

/// What a group's entry gives besides what is put over its sheet: the formulas of a member group's frame, and its deleted-member markers, each with how many member shapes come before it.
type GroupData = (Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>, Vec<(u32, Arc<Shape>)>);

/// The entries of a page's groups, how one group finds its own in them, the group, and the frame its own style keeps (a flat drawing's).
type GroupKey<'a> = (&'a crate::ext::docfile::PageGroups, Binding, &'a Shape, Option<crate::write::elements::groups::KeptFrame>);
/// What a group's place gives: its width and height, the box it takes up on the page, its face's words and its corners there when turned or flipped.
type GroupPlace = (f64, f64, Bounds, Option<FaceWords>, Option<Box<turned::Corners>>);
impl<'t> FrameShows<'t> {
    /// The child shown, when there is one.
    fn child(self) -> Option<&'t El> {
        match self {
            FrameShows::Text(el) | FrameShows::Image(el) => Some(el),
            FrameShows::Object => None,
        }
    }
}

/// The `xml:id` a shape of a part of ODF 1.0 or 1.1 is held with beside its `draw:id`: the value of the `draw:id` when the shape has no `xml:id` and the value is an NCName, the
/// only kind of value an `xml:id` holds. `None` for a part of ODF 1.2 or later (it says the pair itself or holds what it holds), a shape with an `xml:id`, one with no `draw:id`, and a value that is no name.
fn twin_of_draw_id<'t>(legacy: bool, attrs: &Attrs<'t>) -> Option<&'t str> {
    if !legacy || attrs.peek(Ns::Xml, "id").is_some() {
        return None;
    }
    attrs.peek(Ns::Draw, "id").filter(|id| !id.contains(':') && diacraft_container::xml::is_name(id))
}

/// What the object a frame holds is called: a table when the first of its objects is one (`table:table`), an embedded object otherwise. Called before any child's
/// namespaces are in scope, as [`frame_shows`] is.
fn frame_object_label<'t>(names: &mut Names<'t>, el: &'t El) -> &'static str {
    for child in el.elements() {
        let mark = names.enter(child);
        let table = names.is(child, Ns::Table, "table");
        let object = is_object(names, child);
        names.leave(mark);
        if table {
            return "Table";
        }
        if object {
            break;
        }
    }
    "Embedded object"
}

/// Counts an object DiaCraft does not draw (`object`, the word it is counted under) among what is kept unmodelled, and, for a form control (`kind`), among what the drawing does not hold:
/// a copy written from the model writes it as a plain shape, so the open names it. **A callout, a dimension line and a 3-D scene are not counted**
/// A copy writes each as its own element again, from the element the shape holds. A frame's object is a frame still, and comes
/// back as one.
fn count_object(r: &mut Reader, kind: Kindof, object: Option<&'static str>) {
    if let Some(word) = object {
        r.keep(word);
    }
    if matches!(kind, Kindof::Object("control")) {
        r.not_kept("element_kind", 1);
    }
}

/// An object with no picture to show says what it is, for the placeholder the renderer draws from it: a replacement image the
/// package does not hold is no picture either. `object` is the word the object is counted under, `frame_label` what a frame's object is called.
fn mark_object(
    r: &mut Reader,
    sheet: &mut Sheet,
    shape: &Shape,
    object: Option<&'static str>,
    frame_label: Option<&'static str>,
) -> Result<(), OdgError> {
    let Some(word) = object else { return Ok(()) };
    if shape.foreign.as_ref().is_some_and(|f| f.picture.is_some()) {
        return Ok(());
    }
    r.take_items(cost::SECTION + cost::ROW)?;
    r.take_cells(1)?;
    r.report.object_placeholders = r.report.object_placeholders.saturating_add(1);
    put_object_marker(sheet, frame_label.unwrap_or_else(|| object_label(word)));
    Ok(())
}

/// A text that holds the frame of an object (`holds`): the model keeps nothing of the frame, so the shape says it does, in the row [`TEXT_OBJECT_ROW`]. The
/// row is charged as a section and a row and a cell are, before it is made.
fn mark_text_object(r: &mut Reader, sheet: &mut Sheet, holds: bool) -> Result<(), OdgError> {
    if holds {
        r.take_items(cost::SECTION + cost::ROW)?;
        r.take_cells(1)?;
        put_marker_row(sheet, TEXT_OBJECT_ROW, "Object in text");
    }
    Ok(())
}

/// The `User` row `ODFObject` of an object with no picture: its `Value` holds the words that name it, which the renderer draws in the box that stands for it.
/// The row goes into the shape's `User` section when it has one.
fn put_object_marker(sheet: &mut Sheet, label: &str) {
    put_marker_row(sheet, "ODFObject", label);
}

/// The `User` row `name` with `label` as its `Value`, in the shape's `User` section when it has one. The value is a text and says `STR`, the unit a text carries
/// (`string_unit.rs`), so that a program that reads the `U` of a value takes this one for a text and not for a number it cannot read.
fn put_marker_row(sheet: &mut Sheet, name: &str, label: &str) {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), cells::text(label).with_unit("STR"));
    let row = Arc::new(row);
    match sheet.sections.iter_mut().find(|s| s.name.as_str() == "User" && s.ix.is_none()) {
        Some(section) => Arc::make_mut(section).rows.push(row),
        None => {
            let mut section = Section::new("User", None);
            section.rows.push(row);
            sheet.sections.push(Arc::new(section));
        }
    }
}

/// The first child DiaCraft supports, a `draw:text-box` or a `draw:image` of a format it holds by its signature (SVG and WebP among them); failing
/// those, the first `draw:image` of another format, which draws as a placeholder. A frame holding an object is the object.
pub(super) fn frame_shows<'t>(names: &mut Names<'t>, package: Option<&Package>, el: &'t El) -> FrameShows<'t> {
    let mut first = None;
    let mut first_image = None;
    let mut object = false;
    for child in el.elements() {
        let mark = names.enter(child);
        if is_object(names, child) {
            object = true;
        } else if first.is_none() {
            if names.is(child, Ns::Draw, "text-box") {
                first = Some(FrameShows::Text(child));
            } else if names.is(child, Ns::Draw, "image") {
                if image_supported(names, package, child) {
                    first = Some(FrameShows::Image(child));
                } else if first_image.is_none() {
                    first_image = Some(child);
                }
            }
        }
        names.leave(mark);
    }
    match (object, first.or(first_image.map(FrameShows::Image))) {
        (false, Some(shows)) => shows,
        _ => FrameShows::Object,
    }
}

/// Whether a `draw:image` holds a picture of a format DiaCraft holds, by the signature of its first bytes: the part's, or the first
/// characters of its inline data decoded (an SVG's root is looked for in its first 64 KiB). A part that is not there is not supported.
fn image_supported<'t>(names: &Names<'t>, package: Option<&Package>, image: &'t El) -> bool {
    /// The bytes a signature needs: an EMF's is at 40 to 44.
    const HEAD: usize = 44;
    let data = image.elements().find(|c| names.is(c, Ns::Office, "binary-data"));
    // A flat drawing's picture is its inline data when it has some, and an `xlink:href` beside the data is ignored; one with none
    // is a linked picture, which is not read, so no picture is shown. A package's `draw:image` follows its href when it has one.
    let href = names.attrs(image).peek(Ns::Xlink, "href").filter(|_| package.is_some() || data.is_none());
    match href {
        Some(href) => {
            package.and_then(|package| resolve_href(package, href).and_then(|n| package.part(&n))).is_some_and(|b| signature(b).1.is_some())
        }
        None => {
            let Some(data) = data else { return false };
            // Four characters give three bytes: sixty characters are enough for the signatures at the start, and an SVG's root is looked
            // for further on only when none of them is there.
            let head = |bytes: usize| -> Option<Vec<u8>> {
                let text: String = data
                    .children
                    .iter()
                    .filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None })
                    .flat_map(str::chars)
                    .filter(|c| !c.is_ascii_whitespace())
                    .take(bytes.div_ceil(3) * 4)
                    .collect();
                base64(&text)
            };
            head(HEAD).is_some_and(|b| signature(&b).1.is_some()) || head(SVG_HEAD).is_some_and(|b| diacraft_doc::standin::is_svg(&b))
        }
    }
}

/// The PNG that stands for an SVG or WebP picture a frame shows: the first `draw:image` after the one shown, when it holds a PNG. Its bytes are the
/// package's own (kept as a part of the package all the same), or a flat drawing's inline data, read within the pictures' budget. It is the replacement the renderer draws.
fn replacement<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    frame: &'t El,
    shown: &'t El,
    foreign: &ForeignData,
) -> Result<(), OdgError> {
    let Some(original) = foreign.picture.as_ref().filter(|m| diacraft_doc::standin::Original::of_bytes(&m.bytes).is_some()) else {
        return Ok(());
    };
    let mut after = false;
    for child in frame.elements() {
        if std::ptr::eq(child, shown) {
            after = true;
            continue;
        }
        if !after {
            continue;
        }
        let mark = names.enter(child);
        if !names.is(child, Ns::Draw, "image") {
            names.leave(mark);
            continue;
        }
        let data = child.elements().find(|c| names.is(c, Ns::Office, "binary-data"));
        let href = names.attrs(child).peek(Ns::Xlink, "href").filter(|_| cx.package.is_some() || data.is_none());
        let found = match (href, cx.package, data) {
            (Some(href), Some(package), _) => resolve_href(package, href).and_then(|name| package.part_shared(&name).map(|bytes| (name, bytes))),
            (None, _, Some(data)) => {
                let pieces: Vec<&str> =
                    data.children.iter().filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None }).collect();
                inline_bytes(r, &pieces).map(|bytes| (crate::package::picturetype::INLINE_PART.to_owned(), bytes))
            }
            _ => None,
        };
        names.leave(mark);
        if let Some((name, bytes)) = found
            && bytes.starts_with(&[0x89, b'P', b'N', b'G'])
        {
            r.take_bytes(name.len())?;
            r.take_items(2)?;
            let png = Media { part: Arc::from(name.as_str()), content_type: Arc::from("image/png"), bytes };
            cx.shared.stand_ins.push((Arc::clone(original), Arc::new(png)));
        }
        break;
    }
    Ok(())
}

/// The diacraft id the automatic style of a shape carries, whether it says the shape's rows start at 0 with its first listed glue point
/// (`diacraft:glue="own"`), and what it says the shape is a group's face of (`diacraft:face`, R45: its figure, or its words alone).
/// The frame a flat drawing keeps on a group's own automatic style: the `box`, `frame` and `turn` attributes, read as an entry's are, with the same warnings for ones that do
/// not read. `None` for a group of a package (its frame is its entry's), a style that is a common one, or one that keeps no frame.
fn style_group_frame(r: &mut Reader, cx: &Cx<'_>, graphic: Option<usize>) -> Option<crate::write::elements::groups::KeptFrame> {
    if cx.package.is_some() {
        return None;
    }
    let held = graphic.and_then(|at| cx.set.get(at)).filter(|s| !s.common)?.dia.group_frame.clone();
    let [members, frame, turn] = held;
    crate::ext::docfile::kept_frame_from(r, (members.as_deref(), frame.as_deref(), turn.as_deref()))
}

/// Whether a shape element says no flips in its markup, so that DiaCraft's data is what says them: a caption, a 3-D scene and a frame that shows no picture (the bullet on
/// flips, item 6).
fn flips_ride_in_data(kind: Kindof, shows: Option<FrameShows<'_>>) -> bool {
    matches!(kind, Kindof::Object("caption" | "scene_3d")) || (kind == Kindof::Frame && !matches!(shows, Some(FrameShows::Image(_))))
}

/// Whether the second point of a shape element is the shape's begin: a dimension line says one flip by the order of its points (the bullet on flips, item 6), and DiaCraft's data says it
/// has one.
fn points_reversed<'t>(r: &mut Reader, cx: &Cx<'_>, kind: Kindof, attrs: &values::names::Attrs<'t>) -> Result<bool, OdgError> {
    if kind != Kindof::Object("measure") {
        return Ok(false);
    }
    Ok(flips_said(r, cx, attrs)?.is_some_and(|[x, y]| x.unwrap_or(false) != y.unwrap_or(false)))
}

/// Whether an attribute in `ns` is another producer's: in no namespace the reader reads (LibreOffice's pre-standard `officeooo` included).
fn is_foreign(ns: Ns) -> bool {
    matches!(ns, Ns::Other | Ns::Officeooo | Ns::None)
}

/// The attributes of a shape's element that the reader did not map, kept as the file has them, **but for a `draw:id` of a part of ODF 1.0 or 1.1 that stands alone**, which is held beside an
/// `xml:id` of the same value (the writer writes the pair, as ODF 1.4 takes `draw:id` only so, and the model read from the file written is then the one read from the file
/// visited). The value must be one an `xml:id` can hold, an NCName: another is no id and is kept as it is. Charged, by count and by their bytes, before they are kept (the twin is one more,
/// and no more than the `draw:id` it copies); an attribute whose prefix an element above it declares on its own start tag (a page's, a shape's) is kept with that declaration, which only the
/// file's own start tag held.
fn keep_attributes(r: &mut Reader, names: &Names<'_>, attrs: &Attrs<'_>, legacy: bool) -> Result<RawAttrs, OdgError> {
    let twin = twin_of_draw_id(legacy, attrs);
    let (kept, bytes) = attrs.untaken().fold((0usize, 0usize), |(n, b), a| (n + 1, b.saturating_add(a.name.len() + a.value.len())));
    let (charged, bytes) = (kept + usize::from(twin.is_some()), bytes.saturating_add(twin.map_or(0, |id| "xml:id".len() + id.len())));
    r.take_items(charged.saturating_mul(2))?;
    r.take_bytes(bytes)?;
    let declared = attribute_declarations(r, names, attrs.untaken().map(|a| a.name))?;
    let mut raw = RawAttrs::from_pairs(declared.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    for a in attrs.untaken() {
        if let (Some(id), Ns::Draw, "id") = (twin, a.ns, a.local) {
            raw.push("xml:id", id);
        }
        raw.push(a.name, a.value);
        if is_foreign(a.ns) {
            r.keep("foreign_attribute");
        }
    }
    r.keep_n("attribute", kept as u64);
    Ok(raw)
}

/// The declarations the attributes `names_of` (the names as written, of attributes kept on a shape) need that the model does not hold, one for each prefix in the order the prefixes are
/// first used, as the pairs `xmlns:p` and the URI: an attribute cannot declare its own prefix, so the shape's kept attributes carry the declaration beside them, and the
/// writer puts it on the start tag it writes them on. Charged first.
fn attribute_declarations<'a>(r: &mut Reader, names: &Names<'_>, names_of: impl Iterator<Item = &'a str>) -> Result<Vec<(String, String)>, OdgError> {
    if !names.has_locals() {
        return Ok(Vec::new());
    }
    let mut declared: Vec<(String, String)> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for name in names_of {
        let Some((prefix, _)) = name.split_once(':') else { continue };
        if prefix == "xml" || prefix == "xmlns" || seen.contains(&prefix) {
            continue;
        }
        seen.push(prefix);
        if let Some(uri) = names.local_binding(prefix)
            && crate::write::markup::kept::declaration_ok(prefix, uri)
        {
            declared.push((format!("xmlns:{prefix}"), uri.to_owned()));
        }
    }
    take_declarations(r, &declared)?;
    Ok(declared)
}

/// The turn a shape has in the model (`Angle`, counterclockwise as seen) and the turn its file holds (`rotate` of `draw:transform`, the same direction) beside the mirrors of its
/// geometry: the same number when the shape has both mirrors or none, **and minus the other** when it has exactly one. The model flips the shape in its own
/// frame and then turns it; LibreOffice, whose files are the reference for these, draws a single mirror (`draw:mirror-horizontal` or `draw:mirror-vertical`) on the picture of the
/// frame already turned, across the vertical or the horizontal line through the frame's centre, which is the model's turn the other way round. The map is its own inverse, so the
/// reader and the writer both use it.
pub(crate) fn turn_beside_mirrors(angle: f64, mirror_x: bool, mirror_y: bool) -> f64 {
    if mirror_x != mirror_y { -angle } else { angle }
}

/// The text's own turn a shape has in the model (`TxtAngle`, degrees, counterclockwise) beside its flips (`FlipX`, `FlipY`), of the turn its file gives the text
/// (`draw:text-rotate-angle` of a custom shape's geometry, degrees, counterclockwise; 0 for a shape that has none).
///
/// LibreOffice 26.8.2.2 (a black box) turns a shape's text by the turn of the frame it draws, **half a turn more when the model has `FlipY`** (a
/// `draw:mirror-vertical`, or a transform whose determinant is negative, not undone by the other), and the file's own turn of the text, counterclockwise whatever the
/// mirrors: right triangles with the text "Ab", in each mirror state at 0, 30 and 135 degrees with no text turn, 90 and 180 degrees, and beside `scale (1 -1)` and
/// `scale (-1 1)`, and rectangles and ellipses beside those transforms, each run where its SVG export put it. The model turns a block by `Angle` + `TxtAngle` with no
/// flip or two, and by `Angle` − `TxtAngle` with one, so `TxtAngle` is the file's turn, minus it beside one flip, and half a turn
/// more with `FlipY`, brought into (−180, 180] when it has the half turn. With no `FlipY` it is the file's number itself, or minus it, as the reader read it before.
pub(crate) fn text_turn_beside_flips(file: f64, flip_x: bool, flip_y: bool) -> f64 {
    let turn = if flip_x != flip_y { -file } else { file };
    if !flip_y {
        return turn;
    }
    let r = (turn + 180.0).rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// The box LibreOffice measures a shape's glue points in ([`connectors::Place`]), by its kind and `draw:kind`: a whole ellipse's own, a custom shape's, a rectangle's or
/// a frame's (a text box, a picture: LibreOffice 26.8.2.2 places a frame's `draw:glue-point` as a custom shape's) frame's; a polygon's, a
/// polyline's or a path's is the box of its outline, which its geometry gives (`connectors::outline_extent`, in [`read_shape`]); a line's is the box of its two ends
/// (LibreOffice 26.8.3.1 measures it); any other shape's points are read in its own frame (an arc's are on the box of the arc it draws, not mapped here).
pub(crate) fn glue_box(kind: Kindof, ellipse_kind: Option<&str>) -> connectors::Boxed {
    match kind {
        Kindof::Custom | Kindof::Rect | Kindof::Frame => connectors::Boxed::Frame,
        Kindof::Ellipse | Kindof::Circle if ellipse_kind.is_none_or(|k| k == "full") => connectors::Boxed::Ellipse,
        Kindof::Line => connectors::Boxed::Line,
        _ => connectors::Boxed::Own,
    }
}

/// The text's own turn beside the shape's flips ([`text_turn_beside_flips`]), on the kinds LibreOffice was seen to turn it on: a custom shape (`file`, its
/// `draw:text-rotate-angle`, `None` for an object the reader does not draw), a rectangle, an ellipse or a circle. Gives the place of the shape's glue points.
fn turn_text(r: &mut Reader, sheet: &mut Sheet, kind: Kindof, file: Option<f64>, boxed: connectors::Boxed) -> Result<connectors::Place, OdgError> {
    let file = if matches!(kind, Kindof::Rect | Kindof::Ellipse | Kindof::Circle) { Some(0.0) } else { file };
    let flips = (number_of(sheet, "FlipX") == Some(1.0), number_of(sheet, "FlipY") == Some(1.0));
    if let Some(file) = file {
        let turn = text_turn_beside_flips(file, flips.0, flips.1);
        if turn != 0.0 {
            put(r, sheet, "TxtAngle", cells::angle(turn.to_radians()))?;
        }
    }
    Ok(connectors::Place { angle: number_of(sheet, "Angle").unwrap_or(0.0), flip: flips, boxed })
}

/// An ordinary connector's label reads along the page's positive x-axis. Cancel the turn of
/// its endpoint chord now and whenever the endpoints change.
fn put_connector_label_angle(
    kind: Kindof,
    depth: usize,
    transformed: bool,
    has_text: bool,
    chord: f64,
    put_angle: impl FnOnce(f64) -> Result<(), OdgError>,
) -> Result<(), OdgError> {
    if kind == Kindof::Connector && depth == 0 && !transformed && has_text { put_angle(-chord) } else { Ok(()) }
}

/// [`put_connector_label_angle`] into `sheet` for a connector (`connector`: its kind, depth, whether it is transformed and whether it has text) whose style carries no data of
/// DiaCraft's.
fn put_default_label_angle(
    r: &mut Reader,
    sheet: &mut Sheet,
    carries_data: bool,
    connector: (Kindof, usize, bool, bool),
    chord: f64,
) -> Result<(), OdgError> {
    if carries_data {
        return Ok(());
    }
    let (kind, depth, transformed, has_text) = connector;
    put_connector_label_angle(kind, depth, transformed, has_text, chord, |correction| {
        let angle = r.forms.cell("IF(FlipX=FlipY,1,-1)*(0 deg-Angle)", correction, Some("DEG"));
        put(r, sheet, "TxtAngle", angle)
    })
}

/// The number a cell of the sheet holds.
pub(super) fn number_of(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()?.number())
}

/// The transforms of `draw:transform` composed in the order written, every angle in radians, `rotate(a)` taking
/// (u, v) to (u cos a + v sin a, -u sin a + v cos a). `skewX` and `skewY` are left out (a shear has no cell). `None` for a list that cannot
/// be read: the shape then reads as if it had none, with a warning, and the attribute is kept.
fn parse_transform(r: &mut Reader, text: &str) -> Option<Transform> {
    let mut terms = 0usize;
    let read = read_transform(text, &mut terms);
    r.path_units(terms);
    read
}

/// Puts a cell directly under the sheet, taken from the document's total first.
pub(in crate::read) fn put(r: &mut Reader, sheet: &mut Sheet, name: &'static str, cell: Cell) -> Result<(), OdgError> {
    r.take_cells(1)?;
    sheet.cells.insert(CellName::new(name), cell);
    Ok(())
}

/// What is glued at each end of a connector (`None`, `None` for any other shape): what the element names ([`connectors::end_of`]), but an end that names another connector is glued to a row
/// added at the place the file draws it, and one on a ring of connectors is free.
fn glued_ends<'t>(r: &mut Reader, attrs: &mut Attrs<'t>, (kind, el): (Kindof, &'t El), sc: &Scope<'_, 't>) -> [Option<connectors::Glue>; 2] {
    if kind != Kindof::Connector {
        return [None, None];
    }
    let key = el as *const El as usize;
    let mut ends = [connectors::end_of(r, attrs, connectors::Which::Begin, &sc.ids), connectors::end_of(r, attrs, connectors::Which::End, &sc.ids)];
    for (at, begin) in [(0usize, true), (1, false)] {
        let Some(slot) = ends.get_mut(at) else { continue };
        if let Some(row) = sc.onto.assigned.get(&(key, begin)) {
            *slot = Some(connectors::Glue { target: row.target, row: Some(row.row) });
        } else if sc.onto.free.contains(&(key, begin)) {
            *slot = None;
            r.warn("glue_ring", || "connectors name each other round a ring; the ends that close it are free".to_owned());
        }
    }
    ends
}

/// The rows that ends LibreOffice glued to the connector `el` are given, from row 4: plain values in its frame. None for a shape that is no connector or has none.
fn rows_for_ends(r: &mut Reader, sc: &Scope<'_, '_>, el: &El, line: Option<&connectors::Line>, page_height: f64) -> Result<Vec<Arc<Row>>, OdgError> {
    match (sc.onto.rows.get(&(el as *const El as usize)), line) {
        (Some(places), Some(line)) => onto_rows(r, places, line, page_height),
        _ => Ok(Vec::new()),
    }
}
/// Keeps in `glue` the ends glued to a connector whose carried place the markup still has: an end glued to a connector is written free and its glue is carried, and it holds
/// only while the markup puts the end where the carried cells do. An end another program moved is free at the markup's place, and the carried
/// formula is not taken (the cells win over carried data).
#[expect(clippy::cast_precision_loss, reason = "a carried place is below 1e15 millionths of an inch, below 2^53")]
fn keep_glue_held(tier2: &mut crate::ext::payload::Tier2, sheet: &Sheet, glue: &mut Vec<crate::ext::payload::Glue>) {
    glue.retain(|end| {
        let (x, y) = if end.begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
        // The place the end was written at is in millionths of an inch.
        let near = |name: &str, want: i64| {
            sheet
                .cell(name)
                .and_then(|c| c.value.as_ref()?.number())
                .is_some_and(|v| (v - want as f64 / 1.0e6).abs() <= crate::ext::tier3::FRAME_TOLERANCE)
        };
        let held = near(x, end.at.0) && near(y, end.at.1);
        if !held {
            tier2.cells.remove(x);
            tier2.cells.remove(y);
        }
        held
    });
}

/// Gives each end whose carried glue holds the formula of point glue, as an end the markup glues has it, so that the end follows the shape it is
/// glued to. An end whose cell holds a formula of its own, one whose target the page lacks and a part that names no connection row keep their cells.
fn glue_carried_ends(r: &mut Reader, sheet: &mut Sheet, glue: &[crate::ext::payload::Glue], modelled: &HashSet<u32>) {
    for end in glue.iter().filter(|end| modelled.contains(&end.to_sheet)) {
        let row = end.to_part.and_then(|part| part.checked_sub(100)).filter(|row| (*row as usize) < diacraft_doc::MAX_ROWS_PER_SECTION);
        let Some(row) = row else { continue };
        let formula = connectors::glue_formula(end.to_sheet, row);
        for name in if end.begin { ["BeginX", "BeginY"] } else { ["EndX", "EndY"] } {
            if let Some(cell) = sheet.cells.get_mut(name).filter(|cell| matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)) {
                cell.formula = r.forms.cell(&formula, 0.0, None).formula;
            }
        }
    }
}

/// The rows that ends glued to a connector are given: for each place (the file's, y down), plain `X` and `Y` in the connector's frame (its begin the origin, its line the x axis), `DirX`,
/// `DirY`, `Type` and `AutoGen` 0, numbered from 4 after the four standard ones (the form).
fn onto_rows(r: &mut Reader, places: &[super::super::onto::At], line: &connectors::Line, page_height: f64) -> Result<Vec<Arc<Row>>, OdgError> {
    let (dx, dy) = (line.end.0 - line.begin.0, line.end.1 - line.begin.1);
    let turn = if dx == 0.0 && dy == 0.0 { 0.0 } else { dy.atan2(dx) };
    let (sin, cos) = turn.sin_cos();
    let mut rows = Vec::with_capacity(places.len());
    for (at, place) in places.iter().enumerate() {
        r.take_items(cost::ROW)?;
        let (px, py) = (place.0 - line.begin.0, (page_height - place.1) - line.begin.1);
        let (along, across) = (px * cos + py * sin, -px * sin + py * cos);
        let ix = 4u32.saturating_add(u32::try_from(at).unwrap_or(u32::MAX));
        rows.push(row(
            ix,
            None,
            vec![
                ("X", cells::length(along, line.unit)),
                ("Y", cells::length(across, line.unit)),
                ("DirX", cells::plain(0.0)),
                ("DirY", cells::plain(0.0)),
                ("Type", cells::plain(0.0)),
                ("AutoGen", cells::plain(0.0)),
            ],
        ));
    }
    Ok(rows)
}

/// The four standard connection rows, in the order and form of DiaCraft's basic shapes: top, left, bottom,
/// right, for ODF glue ids 0, 3, 2 and 1.
fn connection(forms: &mut Forms, w: f64, h: f64, u: Units) -> Section {
    let mut section = Section::new("Connection", None);
    let points = [(0.5, 1.0, 0.0, 1.0), (0.0, 0.5, -1.0, 0.0), (0.5, 0.0, 0.0, -1.0), (1.0, 0.5, 1.0, 0.0)];
    for (ix, (fx, fy, dx, dy)) in points.into_iter().enumerate() {
        section.rows.push(row(
            u32::try_from(ix).unwrap_or(u32::MAX),
            None,
            vec![
                ("X", cells::share(forms, "Width", fx, w, u.width)),
                ("Y", cells::share(forms, "Height", fy, h, u.height)),
                ("DirX", cells::plain(dx)),
                ("DirY", cells::plain(dy)),
                ("Type", cells::plain(0.0)),
            ],
        ));
    }
    section
}

/// The `Ellipse` row of a full ellipse or circle.
fn ellipse_section(forms: &mut Forms, circle: bool, w: f64, h: f64, u: Units) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    let m = w.min(h);
    let (a, d) = if circle && w != h {
        (
            forms.cell("Width*0.5+MIN(Width,Height)*0.5", w * 0.5 + m * 0.5, u.width),
            forms.cell("Height*0.5+MIN(Width,Height)*0.5", h * 0.5 + m * 0.5, u.height),
        )
    } else {
        (forms.cell("Width", w, u.width), forms.cell("Height", h, u.height))
    };
    section.rows.push(row(
        1,
        Some("Ellipse"),
        vec![
            ("X", forms.cell("Width*0.5", w * 0.5, u.width)),
            ("Y", forms.cell("Height*0.5", h * 0.5, u.height)),
            ("A", a),
            ("B", forms.cell("Height*0.5", h * 0.5, u.height)),
            ("C", forms.cell("Width*0.5", w * 0.5, u.width)),
            ("D", d),
        ],
    ));
    section
}

/// The length of `attrs`' attribute `local` in `ns`, taken, with the `px` warning.
fn take_len(r: &mut Reader, attrs: &mut values::names::Attrs<'_>, ns: Ns, local: &str) -> Option<Length> {
    let l = attrs.take(ns, local).and_then(units::length)?;
    r.saw_px(l);
    Some(l)
}

/// The picture of the first `draw:image` a frame holds, whatever its format (the replacement image of an object).
fn replacement_image<'t>(names: &mut Names<'t>, el: &'t El) -> Option<&'t El> {
    for child in el.elements() {
        let mark = names.enter(child);
        let is = names.is(child, Ns::Draw, "image");
        names.leave(mark);
        if is {
            return Some(child);
        }
    }
    None
}

/// Reads one shape element. `None` for one this reader keeps unmodelled; the shape, its `draw:z-index` and its box otherwise.
pub(super) fn read_shape<'t>(r: &mut Reader, input: ShapeInput<'_, '_, '_, 't>) -> Result<Option<Built>, OdgError> {
    shape_read::read_shape(r, input)
}

/// Whether a shape of `kind` may hold an extrusion: a custom shape that is drawn (a fontwork is an object, whose extrusion makes no cell).
fn extrudes(kind: Kindof, object: Option<&'static str>) -> bool {
    kind == Kindof::Custom && object.is_none()
}

/// What a stand-in's element takes nowhere goes back beside the markup kept of it (`Tier2::markup`).
fn put_back_markup(tier2: &mut crate::ext::payload::Tier2, kept: &mut Kept) {
    let Some(markup) = tier2.markup.take() else { return };
    for (name, value) in markup.raw.iter() {
        kept.raw.push(name, value);
    }
    for placed in markup.kept.iter() {
        kept.kept.push(placed.after, placed.node.clone());
    }
}

/// Whether a frame shows a text box.
fn shows_text(shows: Option<&FrameShows<'_>>) -> bool {
    matches!(shows, Some(FrameShows::Text(_)))
}

/// Whether tier 2 carries a `Geometry` section, or takes one away: the cells' outline is then not the element's. A guide's takes away the section the
/// placeholder outline of its element makes (else the element would be held as the guide's own: a VSDX file would carry it, and the next `.odg` would
/// write it for the outline and give the guide a rectangle, with DiaCraft's data of the shape judged stale against it).
fn carries_geometry(tier2: &crate::ext::payload::Tier2) -> bool {
    tier2.sections.iter().any(|s| s.name.as_str() == "Geometry")
        || tier2.gone.iter().any(|g| matches!(g, crate::ext::names::Gone::Section(key) if key.name.as_str() == "Geometry"))
}

/// Extra field cells can require carrying the same text and markers the markup supplies. Keep their paragraph and run markup with the stamps of the rows that produced it.
fn keep_field_markup(
    r: &mut Reader,
    set: &StyleSet,
    sheet: &Sheet,
    markup: Option<&diacraft_doc::Text>,
    carried: Option<&mut diacraft_doc::Text>,
    paragraphs: &mut Vec<text::ParaOdf>,
) -> Result<(), OdgError> {
    let Some(carried) = carried else { return Ok(()) };
    // These runs belong to the standard text. Never stamp them against the replacement rows or attach them to different text.
    let native = std::mem::take(paragraphs);
    if markup.is_some_and(|read| read.parts == carried.parts)
        && let Some(odf) = held::text_odf(r, set, sheet, &native)?
    {
        carried.ext.make_mut().odf = odf;
    }
    Ok(())
}

/// The natives of a shape with the fingerprint of its own `draw:name` among them, as the file has it: a save that gives a shape a name (a tier-2 item the file did not
/// carry) stamps the fingerprint of the output it leaves as it is from this, so that a rename in another program is told. A group's names are in
/// the document file. Hashing the name is a pass over bytes the read has charged twice already (`Name` and `NameU`), and the fingerprint is eight bytes.
fn with_name(kind: Kindof, shape: &Shape, natives: Option<crate::ext::tier3::Natives>) -> Option<crate::ext::tier3::Natives> {
    if kind == Kindof::Group {
        return natives;
    }
    let mut natives = natives.unwrap_or_default();
    natives.name.get_or_insert_with(|| crate::ext::fingerprint::name_fp(shape.name_u.as_deref()));
    Some(natives)
}

/// The outline an element of `kind` has, for the fingerprint of its native outputs (`ext::fingerprint`): a custom shape's geometry element, a path's `svg:d`, the
/// points of a polygon or a polyline. The other kinds have none: their outline is their frame, an input.
fn outline_kind(kind: Kindof) -> Option<crate::ext::fingerprint::OutlineKind> {
    use crate::ext::fingerprint::OutlineKind;
    match kind {
        Kindof::Custom => Some(OutlineKind::Custom),
        Kindof::Path => Some(OutlineKind::Path),
        Kindof::Polyline | Kindof::Polygon => Some(OutlineKind::Points),
        _ => None,
    }
}

/// Tier 3 for one shape (`ext::tier3`): the fingerprints of the outputs its markup has now, the judgement of the fingerprints the tier 2 carries, and the items that
/// were stale taken out. Gives the keys that were stale and the link to a master that went with them. The work is charged: an item for each fingerprint, and the
/// bytes of the outline and the text that are hashed.
fn judge_tier2<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Kindof,
    (shape, sheet, other_ends): (&Shape, &Sheet, &[&'static str]),
    tier2: &mut crate::ext::payload::Tier2,
) -> Result<Judged, OdgError> {
    use crate::ext::tier3;
    // A carried frame is judged by the markup's frame, and a carried fingerprint by the markup's outputs: a tier 2 that holds neither, and no item that rests on an
    // output (which the writer will stamp a fingerprint for), has nothing to judge.
    let needs = tier3::needs(tier2);
    if tier2.fps.is_empty() && tier2.cells.is_empty() && needs.count() == 0 {
        return Ok((Vec::new(), None, None));
    }
    r.take_items(tier2.fps.len().saturating_add(tier2.cells.len().min(16)).saturating_add(needs.count()))?;
    // A carried segment's geometry is gone over once more, for the box and the points it draws (`tier3::judge`): its rows are charged again.
    if tier3::carries_segment(tier2) {
        let rows = tier2.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).fold(0, usize::saturating_add);
        r.take_items(rows)?;
    }
    let natives = kept::outputs::natives(r, names, el, outline_kind(kind), (shape, sheet, other_ends), &needs)?;
    let verdict = tier3::judge(tier2, &natives, sheet);
    if verdict.unreadable > 0 {
        r.warn_counted("diacraft_fingerprint_unreadable", verdict.unreadable as u64, || {
            "a fingerprint of DiaCraft's data on a shape is not 16 lowercase hexadecimal digits; the data it was for is read as it is".to_owned()
        });
    }
    if !verdict.stale.is_empty() {
        r.warn_counted("diacraft_stale", verdict.stale.len() as u64, || {
            "DiaCraft's data on a shape is left out where what it was written for changed in another program (its path, text, name, shadow or a line end); the file's own markup is read".to_owned()
        });
    }
    Ok((verdict.stale, verdict.master_link, Some(natives)))
}

/// What DiaCraft's document file says of a group (the shape is one when `kind` says so) is put over the sheet the markup gave it: the entry
/// the numbering pass found for it by the page and the group's name (the shape's `draw:name`) and its number among the groups of that name, or by its name alone
/// when no other group of the page has it, its cells, sections and removals, charged by the sections the overlay walks, and the links to a master it holds go on the
/// shape. (The group's `ID` was given by the numbering pass.) **The formulas the entry holds for the frame and pose cells are put once the group stands in the frame they are read in**
/// ([`put_frame_formulas`]): at once for a group of the page's top level (`top`), and for a member group returned, for the group round it to put once it has measured the member.
fn put_group_entry(
    r: &mut Reader,
    pcx: &mut PageCx,
    (kind, bound): (Kindof, Binding),
    shape: &mut Shape,
    sheet: &mut Sheet,
    (members, top): (&[Built], bool),
) -> Result<GroupData, OdgError> {
    let mut formulas = Vec::new();
    let mut markers = Vec::new();
    if kind != Kindof::Group {
        return Ok((formulas, markers));
    }
    if let Some(mut entry) = bound.take(&mut pcx.groups, shape.name_u.as_deref().unwrap_or_default()) {
        markers = std::mem::take(&mut entry.markers);
        for name in FRAME_FORMULA_CELLS {
            if entry.cells.get(name).is_some_and(|cell| crate::write::elements::groups::rides_as_frame_formula(name, cell))
                && let Some(cell) = entry.cells.remove(name)
            {
                formulas.push((diacraft_doc::CellName::new(name), cell));
            }
        }
        crate::ext::docfile::charge_overlay(r, sheet, &entry.sections, &entry.gone)?;
        crate::ext::payload::overlay(sheet, entry.cells, entry.sections, &entry.gone)?;
        (shape.master, shape.master_shape) = (entry.master, entry.master_shape);
        // The VSDX data of the group, judged by the names of its members: a member another program put in, took out or renamed is a change of what the group is, and the
        // item is stale (the file wins).
        if let Some(item) = entry.item {
            r.take_items(members.len())?;
            // (A marker is no member in the stamp, R28 item 1.)
            let now = crate::ext::items::group_fp(members.iter().filter(|m| !m.shape.del).map(|m| m.shape.name_u.as_deref()));
            let unnamed = shape.name_u.as_deref().is_none_or(str::is_empty);
            match item.fp {
                Some(written) if written != now => {
                    r.report.carry.stale = r.report.carry.stale.saturating_add(1);
                    r.warn_counted("diacraft_stale", 1, || {
                        "DiaCraft's data on a shape is left out where what it was written for changed in another program (its path, text, name, shadow or a line end); the file's own markup is read".to_owned()
                    });
                }
                // The stamp of a group with no name that another such group of the page has too tells neither apart (another program may have put one in the other's
                // place), so the data is no group's.
                Some(written) if unnamed && pcx.ambiguous.contains(&written) => {
                    r.report.carry.left_out = r.report.carry.left_out.saturating_add(1);
                    r.warn_counted("diacraft_group_item_ambiguous", 1, || {
                        "DiaCraft's data of a group with no name is left out: another group of the page with no name has members of the same names, so which group it was written for cannot be told".to_owned()
                    });
                }
                _ => {
                    crate::ext::shell::apply(shape, sheet, &item.shell);
                    r.report.carry.kept = r.report.carry.kept.saturating_add(1);
                }
            }
        }
    }
    if top {
        put_frame_formulas(r, sheet, std::mem::take(&mut formulas))?;
    }
    Ok((formulas, markers))
}

/// The markers the `vsdx` shell of a shape written as one element holds (R28 item 4): its members, each deleted and no deeper than the model holds shapes under `above` groups, else left out with
/// `diacraft_marker_unread`. Their shapes and cells are counted against the document's.
fn shell_markers(r: &mut Reader, shell: Option<&Shape>, above: usize) -> Result<Vec<Arc<Shape>>, OdgError> {
    let Some(shell) = shell else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for member in shell.children.iter() {
        if member.del && crate::delmarkers::fits(member, above.saturating_add(1)) {
            crate::ext::body::count_shape(r, member)?;
            out.push(Arc::clone(member));
        } else {
            r.warn("diacraft_marker_unread", || "a deleted-member marker in DiaCraft's data of a shape does not read, and is left out".to_owned());
        }
    }
    Ok(out)
}

/// The frame formulas of each member group, put over the cells the group round it has just measured in its own frame.
fn put_member_formulas(r: &mut Reader, members: &mut [Built]) -> Result<(), OdgError> {
    for member in members.iter_mut().filter(|member| !member.frame_formulas.is_empty()) {
        let formulas = std::mem::take(&mut member.frame_formulas);
        put_frame_formulas(r, Arc::make_mut(&mut member.shape.sheet), formulas)?;
    }
    Ok(())
}

/// **A group's own frame formulas put over the cells the reader rebuilt**: each takes its place while the value the entry holds for it is the rebuilt one at the precision
/// (the larger of 1E-6 inch and 1E-9 of the group's largest length; an `Angle` within 1E-9 radian; a flip exactly). A value that does not agree, as another program that moved a member and kept the
/// document file makes it, leaves the rebuilt cell without the formula, and the read says so once. Each cell put is charged.
fn put_frame_formulas(r: &mut Reader, sheet: &mut Sheet, formulas: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>) -> Result<(), OdgError> {
    if formulas.is_empty() {
        return Ok(());
    }
    let largest = ["Width", "Height"].iter().filter_map(|name| number_of(sheet, name)).fold(0.0, |m: f64, v| m.max(v.abs()));
    let mut stale = false;
    for (name, cell) in formulas {
        let Some(name) = FRAME_FORMULA_CELLS.into_iter().find(|n| *n == name.as_str()) else { continue };
        // A turn or a flip the reader made no cell for is 0.
        let rebuilt = number_of(sheet, name).unwrap_or(0.0);
        let near = match name {
            "Angle" => SAME_FRAME_ANGLE,
            "FlipX" | "FlipY" => 0.0,
            _ => crate::write::elements::groups::tolerance(largest),
        };
        let held = cell.value.as_ref().and_then(diacraft_doc::Value::number);
        if held.is_some_and(|v| (v - rebuilt).abs() <= near) {
            put(r, sheet, name, cell)?;
        } else {
            stale = true;
        }
    }
    if stale {
        r.report.carry.stale = r.report.carry.stale.saturating_add(1);
        r.warn_once("diacraft_group_frame_stale", || {
            "DiaCraft's frame of a group is left out where another program moved, resized, added or took away a member of the group: the group is read as the box of its members".to_owned()
        });
    }
    Ok(())
}

/// A group's frame: the smallest upright box holding every member's box. The members, read in page coordinates, are put in the
/// group's frame by taking the box's bottom-left corner off their pins and ends; the group gets the frame cells, no angle, no flip.
fn group_frame(
    r: &mut Reader,
    sheet: &mut Sheet,
    members: &mut [Built],
    index: &mut PageShapes,
    ordinal: u32,
) -> Result<(f64, f64, Bounds), OdgError> {
    let bounds = members.iter().map(|m| m.bounds).reduce(Bounds::union).unwrap_or(Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 });
    let (w, h) = (bounds.x1 - bounds.x0, bounds.y1 - bounds.y0);
    let unit = members.first().map(|m| units_of(&m.shape.sheet));
    let (wu, hu) = unit.map_or((None, None), |u| (u.width, u.height));
    for m in members.iter_mut() {
        translate(&mut m.shape, -bounds.x0, -bounds.y0);
        if let Some(positions) = m.positions.take() {
            if positions.written.is_some() && !index.marked_groups.contains(&ordinal) {
                r.take_items(1)?;
                index.marked_groups.insert(ordinal);
            }
            finish_member(r, m, &positions, positions.page.in_group(bounds.x0, bounds.y0), index)?;
            // Kept for a group that takes its face's frame, which judges the places again in that frame ([`judge_against_face`]).
            m.positions = Some(positions);
        }
        m.index_stale(index);
    }
    put(r, sheet, "Width", cells::length(w, wu))?;
    put(r, sheet, "Height", cells::length(h, hu))?;
    let locx = r.forms.cell("Width*0.5", w * 0.5, wu);
    let locy = r.forms.cell("Height*0.5", h * 0.5, hu);
    put(r, sheet, "LocPinX", locx)?;
    put(r, sheet, "LocPinY", locy)?;
    put(r, sheet, "PinX", cells::length((bounds.x0 + bounds.x1) / 2.0, wu))?;
    put(r, sheet, "PinY", cells::length((bounds.y0 + bounds.y1) / 2.0, hu))?;
    Ok((w, h, bounds))
}

/// **The frame DiaCraft's document file keeps for a group** (`write::groups::KeptFrame`) put over the box [`group_frame`] made, `bounds` on the page: the group's
/// size and local pin are the kept ones, its pin is where the kept frame puts it beside the box (the box's lower-left corner less where the box is in the kept frame), and its members,
/// measured from the box's corner, are measured from the kept frame's. **Only while the box is the one the frame was written beside** (the same size, at the precision a save holds):
/// another program that moved, resized, took away or added a member made another group, and the box stands, with a warning. The six cells the box made are replaced, each charged
/// again. The kept size, or `None` when the box stands.
fn keep_group_frame(
    r: &mut Reader,
    sheet: &mut Sheet,
    members: &mut [Built],
    kept: crate::write::elements::groups::KeptFrame,
    bounds: Bounds,
) -> Result<Option<(f64, f64)>, OdgError> {
    if !kept.fits((bounds.x1 - bounds.x0, bounds.y1 - bounds.y0)) {
        r.report.carry.stale = r.report.carry.stale.saturating_add(1);
        r.warn_counted("diacraft_group_frame_stale", 1, || {
            "DiaCraft's frame of a group is left out where another program moved, resized, added or took away a member of the group: the group is read as the box of its members".to_owned()
        });
        return Ok(None);
    }
    let (x0, y0, _, _) = kept.members;
    for m in members.iter_mut() {
        translate(&mut m.shape, x0, y0);
    }
    let ((w, h), (lx, ly)) = (kept.size, kept.pin);
    let unit = members.first().map(|m| units_of(&m.shape.sheet));
    let (wu, hu) = unit.map_or((None, None), |u| (u.width, u.height));
    // A local pin at the middle is the formula the box's is; one elsewhere is a length. "At the middle" is judged at the precision the frame was written with: the size and the pin are
    // written as numbers of twelve places (a model's own may have nine), so half of one may be off the other by a digit (`8.267716535` and `4.133858268`).
    let tolerance = crate::write::elements::groups::tolerance(w.abs().max(h.abs()));
    let locx = if (lx - w * 0.5).abs() <= tolerance { r.forms.cell("Width*0.5", lx, wu) } else { cells::length(lx, wu) };
    let locy = if (ly - h * 0.5).abs() <= tolerance { r.forms.cell("Height*0.5", ly, hu) } else { cells::length(ly, hu) };
    for (name, cell) in [
        ("Width", cells::length(w, wu)),
        ("Height", cells::length(h, hu)),
        ("LocPinX", locx),
        ("LocPinY", locy),
        ("PinX", cells::length(bounds.x0 - x0 + lx, wu)),
        ("PinY", cells::length(bounds.y0 - y0 + ly, hu)),
    ] {
        put(r, sheet, name, cell)?;
    }
    Ok(Some((w, h)))
}

/// The words of the face `face`, when its text holds anything.
fn face_words(face: &Built) -> Option<FaceWords> {
    let text = face.shape.text.as_ref().filter(|_| crate::write::elements::groups::holds_text(&face.shape))?;
    let sections = face.shape.sheet.sections.iter().filter(|s| elements::groups::TEXT_SECTIONS.contains(&s.name.as_str())).cloned().collect();
    Some(FaceWords { text: Arc::clone(text), sections })
}

/// **The group's words are its face's**, whether or not the group has an entry in DiaCraft's document file: the words are the file's own (tier 1), so another
/// program's edit of them stands, and DiaCraft's data of them rides on the face's style. The text and its rows go together: the group's `Character`, `Paragraph`, `Tabs` and `Field` sections, its
/// entry's among them, give way to the face's, so that every marker of the text names a row the group holds. Each section taken is charged.
fn put_face_words(r: &mut Reader, shape: &mut Shape, sheet: &mut Sheet, words: Option<FaceWords>) -> Result<(), OdgError> {
    let Some(words) = words else { return Ok(()) };
    r.take_items(words.sections.len())?;
    sheet.sections.retain(|s| !crate::write::elements::groups::TEXT_SECTIONS.contains(&s.name.as_str()));
    sheet.sections.extend(words.sections);
    shape.text = Some(words.text);
    Ok(())
}

/// The size of a group read, the place it takes in the group round it, and the words of its face: the frame its entry in DiaCraft's document file (a flat drawing's: its own style, `styled`) keeps, put over the box `framed`
/// ([`group_frame`]) by [`keep_group_frame`], or the box's own size when the entry keeps none or the box is not the one it was written beside. **A group's face** (`face`) **gives its
/// frame and its figure only to a group that has no entry** ([`fold_face`]): DiaCraft's entry carries the group's `Geometry` and frame, and wins; the figure
/// is what another program draws, and what a file another program saved without DiaCraft's document file still holds. **Its words are the group's in either case** ([`put_face_words`]).
fn kept_group_frame(
    r: &mut Reader,
    (groups, bound, shape, styled): GroupKey<'_>,
    (sheet, members, index): (&mut Sheet, &mut [Built], &mut PageShapes),
    (w, h, bounds): (f64, f64, Bounds),
    face: Option<(Built, FaceMark)>,
) -> Result<(f64, f64, Bounds, Option<FaceWords>), OdgError> {
    let words = face.as_ref().and_then(|(f, _)| face_words(f));
    let Some(entry) = bound.get(groups, shape.name_u.as_deref().unwrap_or_default()) else {
        // A flat drawing's group keeps its frame on its own style: put over the box, with the face's figure and text block, which a group with no entry takes.
        if let Some(kept) = styled.filter(|kept| kept.turn.is_none())
            && let Some((kw, kh)) = keep_group_frame(r, sheet, members, kept, bounds)?
        {
            if let Some((face, mark)) = &face {
                take_face_figure(r, sheet, face, *mark)?;
            }
            return Ok((kw, kh, bounds, words));
        }
        let (w, h, bounds) = match face {
            Some((face, mark)) => fold_face(r, (sheet, members, index), (face, mark), bounds)?,
            None => (w, h, bounds),
        };
        return Ok((w, h, bounds, words));
    };
    // **A group whose entry keeps no frame takes its face's**: the face is written on the group's frame, so a group the entry cannot keep the frame of (one a connector is glued
    // to whose frame is not its members' box, or one with no name of its own) reads back on it all the same, as an org chart position glued to its links does.
    let (w, h, bounds) = match (entry.frame, face.as_ref()) {
        // A turned frame that the box in its axes does not fit ([`turned::place`], which warned): the box stands upright.
        (Some(kept), _) if kept.turn.is_some() => (w, h, bounds),
        (Some(kept), _) => keep_group_frame(r, sheet, members, kept, bounds)?.map_or((w, h, bounds), |(w, h)| (w, h, bounds)),
        (None, Some((face, _))) => face_frame(r, (sheet, members, index), face, bounds)?.unwrap_or((w, h, bounds)),
        (None, None) => (w, h, bounds),
    };
    Ok((w, h, bounds, words))
}

/// **The group on its face's frame**: the writer writes the face on the group's frame, so the group takes its size and its middle, its pin at the middle and the members
/// measured from its corner; the place the group takes in a group round it is the box of the face and the members. `None` for a face with a shear, which gives the group its box alone, and for a
/// turned or flipped face, whose pose is the group's ([`turned::place`] reads it before this). Each cell put is charged.
fn face_frame(
    r: &mut Reader,
    (sheet, members, index): (&mut Sheet, &mut [Built], &mut PageShapes),
    face: &Built,
    bounds: Bounds,
) -> Result<Option<(f64, f64, Bounds)>, OdgError> {
    let fb = face.bounds;
    let figure = &*face.shape.sheet;
    if face.sheared || crate::write::elements::groups::turn_of_sheet(figure) != [0.0; 3] {
        return Ok(None);
    }
    for m in members.iter_mut() {
        translate(&mut m.shape, bounds.x0 - fb.x0, bounds.y0 - fb.y0);
        judge_against_face(r, m)?;
        m.index_stale(index);
    }
    let (w, h) = (fb.x1 - fb.x0, fb.y1 - fb.y0);
    let u = units_of(figure);
    let locx = r.forms.cell("Width*0.5", w * 0.5, u.width);
    let locy = r.forms.cell("Height*0.5", h * 0.5, u.height);
    for (name, cell) in [
        ("Width", cells::length(w, u.width)),
        ("Height", cells::length(h, u.height)),
        ("LocPinX", locx),
        ("LocPinY", locy),
        ("PinX", cells::length((fb.x0 + fb.x1) / 2.0, u.width)),
        ("PinY", cells::length((fb.y0 + fb.y1) / 2.0, u.height)),
    ] {
        put(r, sheet, name, cell)?;
    }
    Ok(Some((w, h, place_with_face(members, bounds, fb))))
}

/// The place a group takes in the group round it: the box of its face and its members. A group with no member has the face's box alone, since the box of no members is a point at the page's
/// origin.
fn place_with_face(members: &[Built], bounds: Bounds, face: Bounds) -> Bounds {
    if members.is_empty() { face } else { bounds.union(face) }
}

/// **A group's face folded into the group**, for a group that has no entry in DiaCraft's document file: the face's frame is the group's (the
/// writer writes it on the group's frame), so the group takes its size and its middle, its pin at the middle and the members measured from its corner. **A face of the group's figure**
/// ([`FaceMark::Figure`]) gives its `Geometry` sections as the group's own, and the cells its own style gives that a shape's style says (`write::native_style_as`) as the group's look; **a text face**
/// ([`FaceMark::Text`]) gives neither (its rectangle and its want of fill and line are no figure of the group's). Either gives the group its text's block, margins and alignment
/// ([`FACE_TEXT_CELLS`]) when it holds words. The place the group takes in a group round it is the box of the face and the members. (A face that is turned or flipped gives the group its pose, in
/// [`turned::place`]; one with a shear gives nothing but its box: its outline is in a frame the group does not have.) Each section and cell taken is charged.
fn fold_face(
    r: &mut Reader,
    (sheet, members, index): (&mut Sheet, &mut [Built], &mut PageShapes),
    (face, mark): (Built, FaceMark),
    bounds: Bounds,
) -> Result<(f64, f64, Bounds), OdgError> {
    let Some((w, h, all)) = face_frame(r, (sheet, members, index), &face, bounds)? else {
        r.not_kept("group_figure", 1);
        return Ok((bounds.x1 - bounds.x0, bounds.y1 - bounds.y0, place_with_face(members, bounds, face.bounds)));
    };
    take_face_figure(r, sheet, &face, mark)?;
    Ok((w, h, all))
}

/// What a group with no entry takes from its face beside its frame: the figure's `Geometry` and look (a face of the group's figure), and the text's block, margins and alignment (one that holds
/// words). Each section and cell taken is charged.
fn take_face_figure(r: &mut Reader, sheet: &mut Sheet, face: &Built, mark: FaceMark) -> Result<(), OdgError> {
    let figure = &*face.shape.sheet;
    if mark == FaceMark::Figure {
        let geometry: Vec<Arc<diacraft_doc::Section>> = figure.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect();
        r.take_items(geometry.len())?;
        sheet.sections.extend(geometry);
        let (_, _, said) = crate::write::native_style_as(figure, &[], true, true);
        for name in said {
            if let Some(cell) = figure.cells.get(name) {
                put(r, sheet, name, cell.clone())?;
            }
        }
    }
    if crate::write::elements::groups::holds_text(&face.shape) {
        for name in FACE_TEXT_CELLS {
            if let Some(cell) = figure.cells.get(name) {
                put(r, sheet, name, cell.clone())?;
            }
        }
    }
    Ok(())
}

/// The frame of a group on the page, the place it takes in the group round it, its face's words and the points of its place: a group that is turned or flipped is read in the axes of its turn
/// ([`turned::place`], which a face with no entry gives its figure too); any other is the box of its members ([`group_frame`]), over which a kept frame or its face may be put
/// ([`kept_group_frame`]).
fn group_place(
    r: &mut Reader,
    (groups, bound, shape, styled): GroupKey<'_>,
    (sheet, members, index, ordinal): (&mut Sheet, &mut [Built], &mut PageShapes, u32),
    face: Option<(Built, FaceMark)>,
) -> Result<GroupPlace, OdgError> {
    let entry = bound.get(groups, shape.name_u.as_deref().unwrap_or_default());
    let kept = entry.and_then(|entry| entry.frame).or(styled);
    if let Some(placed) = turned::place(r, kept, face.as_ref(), (sheet, members, index, ordinal))? {
        let words = face.as_ref().and_then(|(face, _)| face_words(face));
        if entry.is_none()
            && let Some((face, mark)) = &face
        {
            take_face_figure(r, sheet, face, *mark)?;
        }
        return Ok((placed.w, placed.h, placed.bounds, words, Some(placed.corners)));
    }
    let framed = group_frame(r, sheet, members, index, ordinal)?;
    let (w, h, bounds, words) = kept_group_frame(r, (groups, bound, shape, styled), (sheet, members, index), framed, face)?;
    Ok((w, h, bounds, words, None))
}

/// Leaves out the formula of the place `axis` of a group member, whose value the markup gave anew: the cell is its value, and the formula is told stale.
fn drop_place_formula(
    r: &mut Reader,
    cell: &mut diacraft_doc::Cell,
    stale: &mut Vec<crate::ext::fingerprint::Key>,
    axis: &str,
) -> Result<(), OdgError> {
    r.take_model_bytes(cost::slot(size_of::<crate::ext::fingerprint::Key>()) + cost::held(axis.len()))?;
    cell.formula = diacraft_doc::FormulaSlot::Absent;
    cell.error = None;
    stale.push(crate::ext::fingerprint::Key::Cell(axis.to_owned()));
    Ok(())
}

fn warn_dropped_places(r: &mut Reader, dropped: u64) {
    if dropped > 0 {
        r.warn_counted("diacraft_stale", dropped, || {
            "a group member's position changed in the drawing; its formula for that position was left out".to_owned()
        });
    }
}

/// **A member's place is judged in the frame it is measured in**: a group on its face's frame measures its members from the face's corner, while [`finish_member`] judged them
/// from the corner of the members' box, which members moved together without the face do not change. So the value the member has now is judged against the one DiaCraft's data holds for it, in the
/// same frame, and a formula that no longer gives the place is left out. Only a member DiaCraft wrote a record of its place for is judged.
fn judge_against_face(r: &mut Reader, m: &mut Built) -> Result<(), OdgError> {
    let Some(positions) = m.positions.as_ref().filter(|p| p.written.is_some()) else { return Ok(()) };
    let carried = positions.carried;
    let mut dropped = 0;
    for (axis, was) in AXES.into_iter().zip(carried.0) {
        let Some(was) = was else { continue };
        let Some(cell) = Arc::make_mut(&mut m.shape.sheet).cells.get_mut(axis) else { continue };
        let Some(now) = cell.value.as_ref().and_then(diacraft_doc::Value::number) else { continue };
        if !matches!(cell.formula, diacraft_doc::FormulaSlot::Absent) && crate::ext::member_positions::moved(was, now) {
            drop_place_formula(r, cell, &mut m.stale, axis)?;
            dropped += 1;
        }
    }
    warn_dropped_places(r, dropped);
    Ok(())
}

/// Judge the native outputs only after the immediate group's box is known. During a writer measurement, record those same outputs.
/// `actual`: where the member's places are now, in the frame of the group.
pub(super) fn finish_member(
    r: &mut Reader,
    m: &mut Built,
    positions: &MemberPositions,
    actual: Positions,
    index: &PageShapes,
) -> Result<(), OdgError> {
    if let Some(written) = positions.written {
        let mut dropped = 0;
        for (i, ((axis, now), was)) in AXES.into_iter().zip(actual.0).zip(written.0).enumerate() {
            let (Some(now), Some(was)) = (now, was) else { continue };
            let Some(cell) = Arc::make_mut(&mut m.shape.sheet).cells.get_mut(axis) else { continue };
            if let Some(Some(original)) = positions.pins.get(i) {
                // Tier 3 can derive a new constant pin from a non-centred place. Its value belongs to the native frame.
                cell.formula.clone_from(original);
            }
            if crate::ext::member_positions::moved(was, now) {
                drop_place_formula(r, cell, &mut m.stale, axis)?;
                dropped += 1;
            }
        }
        warn_dropped_places(r, dropped);
    }
    if positions.measured
        && let Some(style) = m.shape.ext.get().and_then(|e| e.odf.style_name.clone())
        && let Some(ordinal) = index.ordinal(m.shape.id)
    {
        r.take_model_bytes(cost::slot(size_of::<MemberOutput>()))?;
        if let Some((_, outputs)) = &mut r.member_outputs {
            outputs.push(MemberOutput {
                source: index.source,
                ordinal,
                styles_part: positions.style_file == styling::styles::File::Styles,
                style,
                actual,
                written: positions.written,
            });
        }
    }
    Ok(())
}

/// **A member's place is what the markup gives**: DiaCraft's data carries the formula of a member's pin (the frame its master gives it) with the value the model had, which is in
/// the group's frame, and the group round the member measures what the markup gave on the page from its own corner ([`group_frame`]). So a carried cell of the place takes the value the markup
/// gave it, and is measured with the rest: its formula and everything else it holds stay DiaCraft's. **A member's `Width` and `Height` with a formula take the markup's value too** (the members'
/// bullet), while the value the data holds is the markup's at the precision; otherwise the markup's value stands without the formula (another program moved or resized the member, or a save into
/// the file changed its group), and the names of such cells are returned. A shape of the page's top level (`member` false) keeps what is carried.
fn keep_markup_places((member, flips_in_data): (bool, bool), markup: &Sheet, tier2: &mut crate::ext::payload::Tier2) -> Vec<&'static str> {
    let mut dropped = Vec::new();
    if !member {
        return dropped;
    }
    keep_markup_turns(markup, tier2, flips_in_data);
    let carried = &mut tier2.cells;
    for name in PLACES {
        let Some(value) = markup.cells.get(name).and_then(|c| c.value.clone()) else { continue };
        if let Some(cell) = carried.get_mut(name) {
            cell.value = Some(value);
        }
    }
    // A line's size is its ends'.
    if markup.cells.contains_key("BeginX") {
        return dropped;
    }
    let largest = ["Width", "Height"].iter().filter_map(|name| number_of(markup, name)).fold(0.0, |m: f64, v| m.max(v.abs()));
    for name in ["Width", "Height"] {
        let (Some(now), Some(cell)) = (markup.cells.get(name).and_then(|c| c.value.clone()), carried.get_mut(name)) else { continue };
        if matches!(cell.formula, diacraft_doc::FormulaSlot::Absent) {
            continue;
        }
        let (Some(was), Some(is)) = (cell.value.as_ref().and_then(diacraft_doc::Value::number), now.number()) else { continue };
        if (was - is).abs() <= crate::write::elements::groups::tolerance(largest) {
            cell.value = Some(now);
        } else {
            carried.remove(name);
            dropped.push(name);
        }
    }
    dropped
}

/// Notes the size formulas of a member that [`keep_markup_places`] left out among the stale items of the shape, and says it (`diacraft_stale`).
fn stale_sizes(r: &mut Reader, dropped: Vec<&'static str>, stale: &mut Vec<crate::ext::fingerprint::Key>) -> Result<(), OdgError> {
    if dropped.is_empty() {
        return Ok(());
    }
    r.warn_counted("diacraft_stale", dropped.len() as u64, || {
        "a group member's size changed in the drawing; its formula for that size was left out".to_owned()
    });
    for name in dropped {
        r.take_model_bytes(cost::slot(size_of::<crate::ext::fingerprint::Key>()) + cost::held(name.len()))?;
        stale.push(crate::ext::fingerprint::Key::Cell(name.to_owned()));
    }
    Ok(())
}

/// **A member's carried turn or flip that the markup says otherwise takes the markup's**: DiaCraft's data carries them as the page showed them, and a save that turns the group of the file
/// writes the members turned and leaves their data, as another program that turns a member does. A turn that is the markup's, a whole turn apart or within what LibreOffice's grid rounds it to
/// ([`crate::ext::tier3::TURN_TOLERANCE`]), stays as it is; its formula stays either way. **Data that says the markup's turn another way stands whole** ([`says_the_markups_pose`]).
fn keep_markup_turns(markup: &Sheet, tier2: &mut crate::ext::payload::Tier2, flips_in_data: bool) {
    if says_the_markups_pose(markup, tier2) {
        return;
    }
    // The markup of a line or a connector says no flips (it says its ends), nor does an element whose flips are DiaCraft's data: what its data carries of them stands.
    let said: &[&str] = if flips_in_data || markup.cells.contains_key("BeginX") { &["Angle"] } else { &["Angle", "FlipX", "FlipY"] };
    let carried = &mut tier2.cells;
    for &name in said {
        let Some(cell) = carried.get_mut(name) else { continue };
        let Some(held) = cell.value.as_ref().and_then(diacraft_doc::Value::number) else { continue };
        let now = number_of(markup, name).unwrap_or(0.0);
        let same = if name == "Angle" {
            crate::write::elements::own::wrap_turn(held - now).abs() <= crate::ext::tier3::TURN_TOLERANCE
        } else {
            (held == 1.0) == (now == 1.0)
        };
        if !same {
            cell.value = Some(cells::number(now));
        }
    }
}

/// Whether the turn and flips DiaCraft's data gives a shape (a cell it carries, 0 for one it says is gone, else the markup's) are the same pose as the markup's: the flips as they are and the
/// same angle, or **both flips the other way and a half turn more**, as the markup of a picture says a `FlipY` (`style:mirror="horizontal"` and the frame turned half a turn).
fn says_the_markups_pose(markup: &Sheet, tier2: &crate::ext::payload::Tier2) -> bool {
    let marked = |name: &str| number_of(markup, name).unwrap_or(0.0);
    let said = |name: &str| {
        if tier2.gone.iter().any(|g| matches!(g, crate::ext::names::Gone::Cell(cell) if cell == name)) {
            return 0.0;
        }
        tier2.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| marked(name))
    };
    let toggled = |name: &str| (said(name) == 1.0) != (marked(name) == 1.0);
    let (x, y) = (toggled("FlipX"), toggled("FlipY"));
    let half = if x && y { std::f64::consts::PI } else { 0.0 };
    x == y && crate::write::elements::own::wrap_turn(said("Angle") - marked("Angle") - half).abs() <= crate::ext::tier3::TURN_TOLERANCE
}

/// Moves a member by (`dx`, `dy`) inches: the cached values of its pin and ends, as they are measured from the frame of the group that
/// holds it. A member's own members are in its own frame and do not move.
fn translate(shape: &mut Shape, dx: f64, dy: f64) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (names, d) in [(["PinX", "BeginX", "EndX"], dx), (["PinY", "BeginY", "EndY"], dy)] {
        for name in names {
            if let Some(cell) = sheet.cells.get_mut(name)
                && let Some(v) = cell.value.as_ref().and_then(diacraft_doc::Value::number)
            {
                cell.value = Some(cells::number(v + d));
            }
        }
    }
}

/// The box LibreOffice measures the glue points of a polygon, a polyline or a path in: the box of the outline its `sections` draw, on the page, at the turn and
/// the flips the frame already has (a polygon has no mirror of its own); `None` when its extent is not worked out (`connectors::outline_extent`).
fn outline_boxed(sheet: &Sheet, sections: &[geometry::Section], size: (f64, f64)) -> Option<connectors::Boxed> {
    let flips = (number_of(sheet, "FlipX") == Some(1.0), number_of(sheet, "FlipY") == Some(1.0));
    connectors::outline_extent(sections, number_of(sheet, "Angle").unwrap_or(0.0), flips, size).map(connectors::Boxed::Outline)
}

/// Whether a shape has the standard rows, and its rows past them: a custom shape or a line whose style says its rows start at 0 with its first glue point of its own
/// (`diacraft:glue="own"`) has none, and glue id 4 + r is its row r. A copy is read without DiaCraft's data.
fn own_glue(cx: &Cx<'_>, (kind, copy, graphic): (Kindof, bool, Option<usize>), standard: bool, rows: Vec<Arc<Row>>) -> (bool, Vec<Arc<Row>>) {
    let own = lists_own_glue(kind) && !copy && graphic.and_then(|g| cx.set.get(g)).is_some_and(|s| !s.common && s.dia.glue_own);
    if own { (false, rows.into_iter().map(own_row).collect()) } else { (standard, rows) }
}

/// A row of a shape whose rows start at 0 with its first listed glue point: glue id 4 + r is row r ([`connectors::own_glue_row`]).
fn own_row(row: Arc<Row>) -> Arc<Row> {
    let mut row = Arc::unwrap_or_clone(row);
    row.ix = row.ix.and_then(connectors::own_glue_row);
    Arc::new(row)
}

/// The connection rows of a shape: the four standard rows, shared by shapes of one size, unless the
/// shape has none (a custom shape of glue-point type `none` that lists no points, or one whose rows are its own), and the rows past them. A shape whose glue points
/// LibreOffice puts on the box of its outline has the standard rows on that box (`connectors::outline_standard_rows`) when it is not the square frame's.
fn connection_rows(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    sheet: &mut Sheet,
    size: (f64, f64, Units),
    (standard, place): (bool, connectors::Place),
    extra: Vec<Arc<Row>>,
) -> Result<(), OdgError> {
    let (w, h, u) = size;
    if standard && let Some(mut section) = connectors::outline_standard_rows(&mut r.forms, place, (w, h), u) {
        r.take_cells(20)?;
        r.take_items(cost::SECTION + 4 * cost::ROW)?;
        for made in extra {
            section.rows.push(made);
        }
        sheet.sections.push(Arc::new(section));
        return Ok(());
    }
    if extra.is_empty() {
        if !standard {
            return Ok(());
        }
        let key = (w.to_bits(), h.to_bits(), u.width, u.height);
        let section = match cx.shared.connections.get(&key) {
            Some(section) => {
                r.take_items(1)?;
                Arc::clone(section)
            }
            None => {
                r.take_cells(20)?;
                r.take_items(cost::SECTION + 4 * cost::ROW)?;
                let section = Arc::new(connection(&mut r.forms, w, h, u));
                if cx.shared.connections.len() < MOST_SHARED {
                    cx.shared.connections.insert(key, Arc::clone(&section));
                }
                section
            }
        };
        sheet.sections.push(section);
        return Ok(());
    }
    let mut section = if standard {
        r.take_cells(20)?;
        r.take_items(cost::SECTION + 4 * cost::ROW)?;
        connection(&mut r.forms, w, h, u)
    } else {
        r.take_items(cost::SECTION)?;
        Section::new("Connection", None)
    };
    for made in extra {
        section.rows.push(made);
    }
    sheet.sections.push(Arc::new(section));
    Ok(())
}

/// The ellipse, circle and their kinds.
fn ellipse_geometry(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    sheet: &mut Sheet,
    kind: Kindof,
    size: (f64, f64),
    u: Units,
) -> Result<(), OdgError> {
    let (w, h) = size;
    let circle = kind == Kindof::Circle;
    let kind_word = attrs.take(Ns::Draw, "kind").unwrap_or("full");
    let start = attrs.take(Ns::Draw, "start-angle").and_then(units::angle_degrees).unwrap_or(0.0);
    let end = attrs.take(Ns::Draw, "end-angle").and_then(units::angle_degrees).unwrap_or(360.0);
    let square = if circle && w > 0.0 && h > 0.0 {
        let s = w.min(h);
        ((w - s) / 2.0 / w, (h - s) / 2.0 / h, s / w, s / h)
    } else {
        (0.0, 0.0, 1.0, 1.0)
    };
    let ratio = if circle || h == 0.0 { 1.0 } else { w / h };
    let sections = if kind_word == "full" { None } else { geometry::kind(kind_word, start, end, square, ratio) };
    match sections {
        Some(sections) => geometry_sections(r, sections, w, h, sheet)?,
        None => {
            if !matches!(kind_word, "full" | "section" | "cut" | "arc") {
                r.keep("property_value");
            }
            let section = ellipse_section(&mut r.forms, circle, w, h, u);
            r.take_cells(6)?;
            r.take_items(2)?;
            sheet.sections.push(Arc::new(section));
        }
    }
    Ok(())
}

/// A `draw:line`'s geometry: `MoveTo` (0, 0) and `LineTo` (`Width*1`, 0).
fn line_geometry(r: &mut Reader, sheet: &mut Sheet, w: f64, u: Units) -> Result<(), OdgError> {
    let mut section = Section::new("Geometry", Some(0));
    section.rows.push(row(1, Some("MoveTo"), vec![("X", cells::length(0.0, u.width)), ("Y", cells::length(0.0, u.width))]));
    section.rows.push(row(2, Some("LineTo"), vec![("X", r.forms.cell("Width*1", w, u.width)), ("Y", cells::length(0.0, u.width))]));
    r.take_cells(4)?;
    r.take_items(cost::SECTION + 2 * cost::ROW)?;
    sheet.sections.push(Arc::new(section));
    Ok(())
}

/// `draw:regular-polygon`'s geometry.
fn regular_polygon_geometry(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    sheet: &mut Sheet,
    pcx: &mut PageCx,
    size: (f64, f64),
) -> Result<(), OdgError> {
    let (w, h) = size;
    let corners = attrs.take(Ns::Draw, "corners").and_then(units::integer).and_then(|n| u32::try_from(n).ok());
    let concave = attrs.take(Ns::Draw, "concave").and_then(units::boolean).unwrap_or(false);
    let sharpness = attrs.take(Ns::Draw, "sharpness").and_then(units::percent).map_or(0.0, |p| p / 100.0);
    // A concave polygon has twice as many points as corners. Its rows, the points and the closing row, are taken from the page's
    // budget before they are made.
    let points = corners.map(|c| if concave { u64::from(c).saturating_mul(2) } else { u64::from(c) });
    let fits = corners.is_some_and(|c| c >= 3) && points.is_some_and(|n| n <= r.limits.max_points as u64);
    let sections = match (corners, points) {
        (Some(c), Some(n)) if fits => {
            pcx.budget.take(usize::try_from(n).unwrap_or(usize::MAX).saturating_add(1))?;
            geometry::regular_polygon(c, concave, sharpness)
        }
        _ => None,
    };
    match sections {
        Some(sections) => geometry_sections(r, sections, w, h, sheet),
        None => {
            r.warn("geometry_unreadable", || "a regular polygon's corners cannot be read; it is drawn as its frame".to_owned());
            geometry_sections(r, geometry::rectangle(), w, h, sheet)
        }
    }
}

/// A connector's geometry and route cells and rerouting marker. Returns whether its public path was read.
fn connector_geometry(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    sheet: &mut Sheet,
    line: &connectors::Line,
    pcx: &mut PageCx,
    w: f64,
    u: Units,
) -> Result<bool, OdgError> {
    for (name, cell) in connectors::route_cells(attrs) {
        put(r, sheet, name, cell)?;
    }
    let path = connectors::route(r, attrs, line, pcx.height, &mut pcx.budget)?;
    let has_path = path.is_some();
    match path {
        Some(section) => sheet.sections.push(Arc::new(section)),
        // No path: the route DiaCraft's router makes is the engine's to make (it routes a connector marked below again); a straight segment
        // stands until then.
        None => line_geometry(r, sheet, w, u)?,
    }
    r.take_items(cost::ROUTE_MARKER)?;
    r.take_cells(1)?;
    sheet.sections.push(Arc::new(connectors::route_marker()));
    Ok(has_path)
}

/// The public bend and the higher-precision copy on its style use the connector's chord as their local x axis.
/// If the public route reaches the current end but the saved bend ends at a different chord length, its waypoints
/// belong to the old frame. Use the public vertices together, keeping the section's flags and the other carried items.
pub(super) fn reconcile_bend(r: &mut Reader, has_path: bool, native: &mut Sheet, tier2: &mut crate::ext::payload::Tier2) -> Result<(), OdgError> {
    if !has_path || number_of(native, "ShapeRouteStyle") != Some(1.0) || number_of(native, "ConLineRouteExt") != Some(1.0) {
        return Ok(());
    }
    let Some(width) = number_of(native, "Width") else { return Ok(()) };
    r.take_items(tier2.sections.len().saturating_add(native.sections.len()))?;
    let route = |s: &&mut Arc<Section>| s.name.as_str() == "Geometry" && s.ix == Some(0) && !s.del;
    let Some(saved) = tier2.sections.iter_mut().find(route) else { return Ok(()) };
    let Some(public) = native.sections.iter_mut().find(route) else { return Ok(()) };
    r.take_items(saved.rows.len().saturating_add(public.rows.len()))?;
    let last = |s: &Section| {
        let (start, legs) = s.rows.split_first()?;
        if start.del || start.row_type.as_deref() != Some("MoveTo") || !legs.iter().all(|row| !row.del && row.row_type.as_deref() == Some("LineTo")) {
            return None;
        }
        let row = legs.last()?;
        let value = |n: &str| row.cells.get(n)?.value.as_ref()?.number();
        Some((value("X")?, value("Y")?))
    };
    if replace_stale_bend(width, last(saved), last(public), || (&mut Arc::make_mut(saved).rows, &mut Arc::make_mut(public).rows)) {
        r.warn("diacraft_stale", || "the drawing's edited path replaced a saved connector bend that no longer reached its end".to_owned());
    }
    Ok(())
}

/// Exchange complete row lists when the saved end belongs to an old chord. Borrowing the rows only on replacement
/// leaves shared sections intact when the manual bend still fits.
pub(super) fn replace_stale_bend<'a, R: 'a>(
    width: f64,
    old_end: Option<(f64, f64)>,
    new_end: Option<(f64, f64)>,
    rows: impl FnOnce() -> (&'a mut R, &'a mut R),
) -> bool {
    use crate::ext::tier3::FRAME_TOLERANCE;

    // An endpoint exactly on the local chord has only a longitudinal displacement.
    let distance = |dx: f64, dy: f64| if dy == 0.0 { dx.abs() } else { dx.hypot(dy) };
    if let (Some((old_x, old_y)), Some((x, y))) = (old_end, new_end)
        && old_y.abs() <= FRAME_TOLERANCE
        && distance(x - width, y) <= FRAME_TOLERANCE
        && distance(old_x - x, old_y - y) > FRAME_TOLERANCE
    {
        let (saved, public) = rows();
        std::mem::swap(saved, public);
        return true;
    }
    false
}

/// The geometry of a custom shape: its `draw:enhanced-geometry`, read into the sheet's sections and cells.
fn custom_geometry<'t>(r: &mut Reader, CustomIn { names, cx, el, sheet, size, pcx, style }: CustomIn<'_, '_, 't>) -> Result<CustomMade, OdgError> {
    let (w, h, u) = size;
    let mut made = CustomMade { glue: Vec::new(), standard_glue: true, object: None, text_turn: 0.0 };
    let mut eg = None;
    for child in el.elements() {
        let mark = names.enter(child);
        let is = names.is(child, Ns::Draw, "enhanced-geometry");
        names.leave(mark);
        if is {
            eg = Some(child);
            break;
        }
    }
    let Some(eg) = eg else {
        // A custom shape with no geometry at all is drawn as its frame's box.
        r.keep("shape_type");
        r.report.boxed_shapes = r.report.boxed_shapes.saturating_add(1);
        rectangle(r, cx, sheet)?;
        return Ok(made);
    };
    let has = style.patterns;
    let mark = names.enter(eg);
    let result = custom::read(r, custom::Geometry { names, eg, space_of: (w, h, u), budget: &mut pcx.budget, has, object_first: true });
    names.leave(mark);
    let custom = result?;
    if let Some(kind) = custom.object {
        r.keep(kind);
        made.object = Some(kind);
        // A flip of a fontwork is its mirrors, as any other custom shape's (the bullet on flips, item 1).
        geometry_mirrors(r, sheet, (custom.mirror_x, custom.mirror_y))?;
        return Ok(made);
    }
    made.glue = custom.glue;
    made.standard_glue = custom.standard_glue;
    if custom.as_box {
        rectangle(r, cx, sheet)?;
    } else {
        sheet.sections.extend(custom.sections);
    }
    geometry_mirrors(r, sheet, (custom.mirror_x, custom.mirror_y))?;
    for (name, cell) in custom.text_block {
        sheet.cells.insert(CellName::new(name), cell);
    }
    made.text_turn = custom.text_turn;
    if let Some(user) = custom.user {
        sheet.sections.push(Arc::new(user));
    }
    if let Some(controls) = custom.controls {
        r.take_items(cost::SECTION)?;
        sheet.sections.push(Arc::new(controls));
    }
    Ok(made)
}

/// The turn and the flips the mirrors of a custom shape's geometry give the model.
///
/// One mirror and a turn: the file's turn is minus the model's ([`turn_beside_mirrors`]), **whatever the frame's own transform does**. LibreOffice 26.8.2.2 draws the
/// mirror across the page's line through the frame's centre after the whole of the transform, so beside a transform that flips the frame itself (a negative
/// determinant, from `scale` or `matrix`: the `FlipY` read already, which a mirror below may undo) the turn is the other way round too (`scale (1 -1)`,
/// `scale (-1 1)` and a reflecting `matrix` by the four mirror states at 0, 30 and 135 degrees, every one drawn as LibreOffice draws it).
fn geometry_mirrors(r: &mut Reader, sheet: &mut Sheet, (mirror_x, mirror_y): (bool, bool)) -> Result<(), OdgError> {
    if mirror_x != mirror_y {
        let turn = sheet.cells.get("Angle").and_then(|c| c.value.as_ref()?.number());
        if let Some(turn) = turn {
            sheet.cells.insert(CellName::new("Angle"), cells::angle(turn_beside_mirrors(turn, mirror_x, mirror_y)));
        }
    }
    flips_of_mirrors(r, sheet, (mirror_x, mirror_y))
}

/// A picture's own mirrors are its style's (`style:mirror`): the model's flips.
fn style_mirrors_of_picture(
    r: &mut Reader,
    cx: &Cx<'_>,
    sheet: &mut Sheet,
    (shows, graphic): (Option<&FrameShows<'_>>, Option<usize>),
) -> Result<(), OdgError> {
    let (Some(FrameShows::Image(_)), Some(graphic)) = (shows, graphic) else { return Ok(()) };
    let mirrors = cx.set.mirror_of(r, graphic);
    flips_of_mirrors(r, sheet, mirrors)
}

/// `FlipX` and `FlipY` for the mirrors of a geometry or a picture. A turn of the frame that already flips it (a negative determinant, `FlipY`) and a vertical mirror together are no flip.
fn flips_of_mirrors(r: &mut Reader, sheet: &mut Sheet, (mirror_x, mirror_y): (bool, bool)) -> Result<(), OdgError> {
    if mirror_x {
        put(r, sheet, "FlipX", cells::plain(1.0))?;
    }
    if mirror_y && sheet.cells.remove("FlipY").is_none() {
        put(r, sheet, "FlipY", cells::plain(1.0))?;
    }
    Ok(())
}

/// Whether the pattern cell `name` (`FillPattern` or `LinePattern`) of a shape with these links and local cells is not 0: its own cell, else its
/// style sheet's, else the root's. The walk up the style sheets is at most [`Sheets::MOST_LINKS`] steps.
fn pattern_on(cx: &Cx<'_>, links: Links, local: &Out, name: &str) -> bool {
    if let Some((_, cell)) = local.direct.iter().find(|(n, _)| *n == name) {
        return cell.value.as_ref().and_then(diacraft_doc::Value::number).is_none_or(|v| v != 0.0);
    }
    let link = if name == "FillPattern" { links.fill } else { links.line };
    cx.sheets.number(link.unwrap_or(0), name).is_none_or(|v| v != 0.0)
}

/// The units the frame cells were given, for the cells written after them.
pub(super) fn units_of(sheet: &Sheet) -> Units {
    let unit = |name: &str| -> Option<&'static str> {
        let u = sheet.cells.get(name)?.unit.as_deref()?;
        ["CM", "MM", "IN", "PT", "P"].into_iter().find(|w| *w == u)
    };
    Units { width: unit("Width").or(unit("BeginX")), height: unit("Height").or(unit("BeginX")) }
}

/// A copy of a conversion's cells.
fn clone_out(out: &Out) -> Out {
    Out {
        direct: out.direct.clone(),
        paragraph: out.paragraph.clone(),
        character: out.character.clone(),
        stops: out.stops.clone(),
        stops_through: out.stops_through,
        tabs: out.tabs.clone(),
        other_ends: out.other_ends.clone(),
    }
}

/// The frame of a 2-D shape: its cells, and its size.
fn read_2d(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    sheet: &mut Sheet,
    kind: Kindof,
    transform: Option<&Transform>,
    pcx: &PageCx,
) -> Result<(f64, f64, Bounds, bool), OdgError> {
    let mut x = take_len(r, attrs, Ns::Svg, "x");
    let mut y = take_len(r, attrs, Ns::Svg, "y");
    let mut w = take_len(r, attrs, Ns::Svg, "width");
    let mut h = take_len(r, attrs, Ns::Svg, "height");
    let mut centre_unit = None;
    // A circle or ellipse given by its centre: these win over the frame attributes.
    if matches!(kind, Kindof::Circle | Kindof::Ellipse) {
        let cx_ = attrs.peek(Ns::Svg, "cx").and_then(units::length);
        let cy_ = attrs.peek(Ns::Svg, "cy").and_then(units::length);
        let radii = if kind == Kindof::Circle {
            attrs.peek(Ns::Svg, "r").and_then(units::length).map(|r| (r, r))
        } else {
            match (attrs.peek(Ns::Svg, "rx").and_then(units::length), attrs.peek(Ns::Svg, "ry").and_then(units::length)) {
                (Some(a), Some(b)) => Some((a, b)),
                _ => None,
            }
        };
        if let (Some(ccx), Some(ccy), Some((rx, ry))) = (cx_, cy_, radii) {
            for local in ["cx", "cy", "r", "rx", "ry"] {
                attrs.take(Ns::Svg, local);
            }
            centre_unit = Some(ccx.unit);
            x = Some(Length { inches: ccx.inches - rx.inches, unit: ccx.unit });
            y = Some(Length { inches: ccy.inches - ry.inches, unit: ccy.unit });
            w = Some(Length { inches: 2.0 * rx.inches, unit: rx.unit });
            h = Some(Length { inches: 2.0 * ry.inches, unit: ry.unit });
        }
    }
    let (xi, yi) = (x.map_or(0.0, |l| l.inches), y.map_or(0.0, |l| l.inches));
    let (wi, hi) = (w.map_or(0.0, |l| l.inches.max(0.0)), h.map_or(0.0, |l| l.inches.max(0.0)));
    let (frame, sheared) = frame_of(xi, yi, wi, hi, transform);
    if sheared {
        r.warn("shear_left_out", || "a shape's transform shears it, which no cell holds; it is read without the shear".to_owned());
    }
    let width_unit = w.and_then(|l| l.unit.word());
    let height_unit = h.and_then(|l| l.unit.word());
    let pin_unit = match centre_unit.or(x.map(|l| l.unit)).or(transform.and_then(|t| t.translate_unit)).or(w.map(|l| l.unit)) {
        Some(u) => u.word(),
        None => None,
    };
    put(r, sheet, "Width", cells::length(frame.width, width_unit))?;
    put(r, sheet, "Height", cells::length(frame.height, height_unit))?;
    let locx = r.forms.cell("Width*0.5", frame.width * 0.5, width_unit);
    let locy = r.forms.cell("Height*0.5", frame.height * 0.5, height_unit);
    put(r, sheet, "LocPinX", locx)?;
    put(r, sheet, "LocPinY", locy)?;
    put(r, sheet, "PinX", cells::length(frame.pin.0, pin_unit))?;
    put(r, sheet, "PinY", cells::length(pcx.height - frame.pin.1, pin_unit))?;
    if frame.angle != 0.0 {
        put(r, sheet, "Angle", cells::angle(frame.angle))?;
    }
    if frame.flip_y {
        put(r, sheet, "FlipY", cells::plain(1.0))?;
    }
    let bounds = Bounds::of_frame((frame.pin.0, pcx.height - frame.pin.1), frame.width, frame.height, frame.angle);
    Ok((frame.width, frame.height, bounds, sheared))
}

/// The cells of a `draw:line`: its ends after `draw:transform`, y flipped, and the 1-D formulas
/// `connector.add` writes.
fn read_line(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    sheet: &mut Sheet,
    transform: Option<&Transform>,
    page_height: f64,
    glue: [Option<connectors::Glue>; 2],
    // The second point of the element is the shape's begin.
    reversed: bool,
) -> Result<(f64, f64, Bounds, connectors::Line), OdgError> {
    let x1 = take_len(r, attrs, Ns::Svg, "x1");
    let y1 = take_len(r, attrs, Ns::Svg, "y1");
    let x2 = take_len(r, attrs, Ns::Svg, "x2");
    let y2 = take_len(r, attrs, Ns::Svg, "y2");
    let (x1, y1, x2, y2) = if reversed { (x2, y2, x1, y1) } else { (x1, y1, x2, y2) };
    let map = transform.map_or(Affine::IDENTITY, |t| t.map);
    let begin = map.apply(x1.map_or(0.0, |l| l.inches), y1.map_or(0.0, |l| l.inches));
    let end = map.apply(x2.map_or(0.0, |l| l.inches), y2.map_or(0.0, |l| l.inches));
    let (bx, by, ex, ey) = (begin.0, page_height - begin.1, end.0, page_height - end.1);
    let bu = x1.and_then(|l| l.unit.word());
    let eu = x2.and_then(|l| l.unit.word());
    let width = (ex - bx).hypot(ey - by);
    let angle = (ey - by).atan2(ex - bx);
    // An end glued to a connection point holds the formula `connector.add` writes, with the end's place as its value; any other end holds
    // its place.
    let end_cell = |r: &mut Reader, glue: Option<connectors::Glue>, v: f64, unit: Option<&str>| -> Cell {
        match glue {
            Some(connectors::Glue { target, row: Some(row) }) => r.forms.cell(&connectors::glue_formula(target, row), v, unit),
            _ => cells::length(v, unit),
        }
    };
    let cells_end = [
        ("BeginX", end_cell(r, glue[0], bx, bu)),
        ("BeginY", end_cell(r, glue[0], by, bu)),
        ("EndX", end_cell(r, glue[1], ex, eu)),
        ("EndY", end_cell(r, glue[1], ey, eu)),
    ];
    for (name, cell) in cells_end {
        put(r, sheet, name, cell)?;
    }
    let f = &mut r.forms;
    let cells_1d = [
        ("Width", f.cell("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", width, bu)),
        ("Height", cells::length(0.0, bu)),
        ("Angle", f.cell("ATAN2(EndY-BeginY,EndX-BeginX)", if angle.is_finite() { angle } else { 0.0 }, Some("DEG"))),
        ("PinX", f.cell("(BeginX+EndX)/2", (bx + ex) / 2.0, bu)),
        ("PinY", f.cell("(BeginY+EndY)/2", (by + ey) / 2.0, bu)),
        ("LocPinX", f.cell("Width*0.5", width * 0.5, bu)),
        ("LocPinY", f.cell("Height*0.5", 0.0, bu)),
    ];
    for (name, cell) in cells_1d {
        put(r, sheet, name, cell)?;
    }
    let line = connectors::Line { begin: (bx, by), end: (ex, ey), unit: bu };
    Ok((width, 0.0, Bounds::of_ends((bx, by), (ex, ey)), line))
}

/// `Rounding` from `draw:corner-radius`, or `svg:rx` and `svg:ry`: one of the two standing for both, both
/// overriding the corner radius, the smaller when they differ (both kept).
fn rounding(r: &mut Reader, attrs: &mut values::names::Attrs<'_>, sheet: &mut Sheet) -> Result<(), OdgError> {
    let rx = attrs.peek(Ns::Svg, "rx").and_then(units::length);
    let ry = attrs.peek(Ns::Svg, "ry").and_then(units::length);
    let corner = attrs.peek(Ns::Draw, "corner-radius").and_then(units::length);
    let radius = match (rx, ry) {
        (Some(a), Some(b)) => {
            if a.inches != b.inches {
                r.keep("corner_radii");
            } else {
                attrs.take(Ns::Svg, "rx");
                attrs.take(Ns::Svg, "ry");
            }
            Some(if a.inches <= b.inches { a } else { b })
        }
        (Some(one), None) => {
            attrs.take(Ns::Svg, "rx");
            Some(one)
        }
        (None, Some(one)) => {
            attrs.take(Ns::Svg, "ry");
            Some(one)
        }
        (None, None) => corner.inspect(|_| {
            attrs.take(Ns::Draw, "corner-radius");
        }),
    };
    if let Some(l) = radius {
        put(r, sheet, "Rounding", cells::length(l.inches.max(0.0), l.unit.word()))?;
    }
    Ok(())
}

/// The geometry of a polyline, polygon or path.
fn poly_geometry(
    r: &mut Reader,
    attrs: &mut values::names::Attrs<'_>,
    kind: Kindof,
    pcx: &mut PageCx,
    size: (f64, f64),
) -> Result<Vec<geometry::Section>, OdgError> {
    let vb = match attrs.peek(Ns::Svg, "viewBox").map(geometry::view_box) {
        Some(Some(Ok(vb))) => vb,
        Some(Some(Err(_))) => {
            r.warn("view_box_empty", || "a shape's view box has a width or height of 0; it is drawn as its frame".to_owned());
            return Ok(geometry::rectangle());
        }
        _ => {
            r.warn("view_box_unreadable", || "a shape's view box is missing or cannot be read; it is drawn as its frame".to_owned());
            return Ok(geometry::rectangle());
        }
    };
    attrs.take(Ns::Svg, "viewBox");
    if kind == Kindof::Path {
        let Some(d) = attrs.peek(Ns::Svg, "d") else {
            r.warn("geometry_unreadable", || "a path has no path data; it is drawn as its frame".to_owned());
            return Ok(geometry::rectangle());
        };
        return match geometry::path(d, &vb, size, &mut pcx.budget)? {
            Ok(sections) => {
                attrs.take(Ns::Svg, "d");
                Ok(sections)
            }
            Err(_) => {
                r.warn("geometry_unreadable", || "a path's data breaks the syntax; it is drawn as its frame".to_owned());
                Ok(geometry::rectangle())
            }
        };
    }
    let Some(text) = attrs.peek(Ns::Draw, "points") else {
        r.warn("geometry_unreadable", || "a polyline or polygon has no points; it is drawn as its frame".to_owned());
        return Ok(geometry::rectangle());
    };
    let max = r.limits.max_points;
    match geometry::points(text, max, &mut pcx.budget)? {
        Some(points) => {
            attrs.take(Ns::Draw, "points");
            Ok(geometry::poly(&points, &vb, kind == Kindof::Polygon))
        }
        None => {
            r.warn("geometry_unreadable", || "a polyline's or polygon's points cannot be read; it is drawn as its frame".to_owned());
            Ok(geometry::rectangle())
        }
    }
}

/// Keeps the children of `el` it did not read in `passthrough`, each counted by kind: for a shape, all but its text; for a frame, all but
/// the child it shows (a second picture or text box, or text outside a text box, is kept too).
///
/// **A frame's kept child says which side of the child it shows it stood on**: its `after` is 0 for a child before the shown one and 1 for a child after it (the one child the
/// frame shows is the one typed child it has), so that a writer that puts the frame's picture back writes the images in the order the file had them. A frame of two PNGs shows the first and
/// keeps the second, and a writer that wrote the kept one first would give the frame the other picture on its next read.
fn keep_children<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    passthrough: &mut Passthrough,
    keep: Keep<'t>,
    alt: &alt::Alt<'t>,
) -> Result<(), OdgError> {
    if matches!(keep, Keep::Members) {
        return Ok(());
    }
    let mut after = 0u32;
    for node in &el.children {
        match node {
            Node::El(child) => {
                let mark = names.enter(child);
                let skip = alt.took(child)
                    || match keep {
                        Keep::NotText => text::is_text(names, child),
                        Keep::AllBut(shown) => shown.is_some_and(|s| std::ptr::eq(s, child)),
                        Keep::Members => true,
                    };
                if !skip {
                    r.keep(kept_word(names, child, matches!(keep, Keep::AllBut(_))));
                    r.take_items(element_cost(child))?;
                    passthrough.push(after, RawNode::Element(raw_element_in(r, names, child)?));
                } else if matches!(keep, Keep::AllBut(Some(_))) {
                    after = 1;
                }
                names.leave(mark);
            }
            Node::Text(t) | Node::CData(t) if !t.bytes().all(|b| b.is_ascii_whitespace()) => {
                r.keep("shape_text_node");
                r.take_items(1)?;
                r.take_bytes(t.len())?;
                passthrough.push(after, RawNode::Text(Arc::from(t.as_str())));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Keeps the text children of `container` whole when its text is **empty** (no characters: R27, no `Text`), unless each is a `text:p` with no attribute and nothing in it:
/// a heading, a list, a paragraph with a style or an attribute, a mark (a bookmark) are what an empty text still says, and the model holds a text only when it
/// has characters. Kept in place among the shape's other markup, and counted as the text's own (`empty_text_markup`). Says whether a bare `text:p` was among them
/// (the shape's element holds it, so that a save writes the paragraph the file had and no other).
fn keep_empty_text<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    container: &'t El,
    empty: bool,
    passthrough: &mut Passthrough,
) -> Result<bool, OdgError> {
    if !empty {
        return Ok(false);
    }
    let mut had_bare = false;
    for child in container.elements() {
        let mark = names.enter(child);
        let bare = names.is(child, Ns::Text, "p") && child.attrs.is_empty() && child.elements().next().is_none();
        had_bare |= bare;
        if text::is_text(names, child) && !bare {
            r.keep("empty_text_markup");
            r.take_items(element_cost(child))?;
            passthrough.push(0, RawNode::Element(raw_element_in(r, names, child)?));
        }
        names.leave(mark);
    }
    Ok(had_bare)
}

/// **The paragraphs of a picture frame's `draw:image`**: the words LibreOffice draws on a picture, which it keeps there, and which no field of the
/// model reads (a picture's text is not the shape's). They are kept whole on the picture's foreign data, in order, for a model writer to write back inside the `draw:image`
/// they were in, **when one of them holds anything**: LibreOffice writes an empty `text:p` in every image, and an image of empty paragraphs keeps nothing. Each is charged by its
/// nodes before it is kept.
fn keep_image_text<'t>(r: &mut Reader, names: &mut Names<'t>, image: &'t El, foreign: &mut ForeignData) -> Result<(), OdgError> {
    let mut texts: Vec<&'t El> = Vec::new();
    for child in image.elements() {
        let mark = names.enter(child);
        if text::is_text(names, child) {
            texts.push(child);
        }
        names.leave(mark);
    }
    if texts.iter().all(|p| p.attrs.is_empty() && p.children.is_empty()) {
        return Ok(());
    }
    for child in texts {
        r.keep("picture_text");
        r.take_items(element_cost(child))?;
        let made = raw_element_in(r, names, child)?;
        foreign.ext.make_mut().odf.kept.push(0, RawNode::Element(made));
    }
    Ok(())
}

/// Keeps what a frame's text box holds besides its text.
fn keep_untaken<'t>(r: &mut Reader, names: &mut Names<'t>, text_box: &'t El, passthrough: &mut Passthrough) -> Result<(), OdgError> {
    for child in text_box.elements() {
        let mark = names.enter(child);
        if !text::is_text(names, child) {
            r.keep("text_box_child");
            r.take_items(element_cost(child))?;
            passthrough.push(0, RawNode::Element(raw_element_in(r, names, child)?));
        }
        names.leave(mark);
    }
    Ok(())
}

/// The rows the text needs: `Paragraph`, `Character` and `Field`, by `IX` from 0. A row the shape's style already holds at `IX` 0 (its
/// local text cells) is merged, the text's own cells winning.
fn rows_of_text(sheet: &mut Sheet, t: &text::TextOut) -> Result<(), OdgError> {
    let model = |e: diacraft_doc::DocError| OdgError::Model(e);
    for (section, rows) in [("Paragraph", &t.paragraphs), ("Character", &t.characters)] {
        if rows.len() > diacraft_doc::MAX_ROWS_PER_SECTION {
            return Err(OdgError::TooComplex { what: "text rows in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
        }
        for (ix, cells) in rows.iter().enumerate() {
            // A row with no cells of its own is no row: its cells resolve as if it were absent.
            if cells.is_empty() {
                continue;
            }
            let key = RowKey::Ix(u32::try_from(ix).unwrap_or(u32::MAX));
            let row = sheet.row_mut(&diacraft_doc::SectionKey::new(section, None), &key).map_err(model)?;
            for (name, cell) in cells {
                row.cells.insert(CellName::new(name), cell.clone());
            }
        }
    }
    if t.fields.len() > diacraft_doc::MAX_ROWS_PER_SECTION {
        return Err(OdgError::TooComplex { what: "fields in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
    }
    for (ix, cell) in t.fields.iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(ix).unwrap_or(u32::MAX));
        let row = sheet.row_mut(&diacraft_doc::SectionKey::new("Field", None), &key).map_err(model)?;
        row.cells.insert(CellName::new("Value"), cell.clone());
    }
    Ok(())
}

/// The keys a resolution holds whose value comes from a style that is not common: what a shape's automatic styles set.
fn automatic_keys(set: &StyleSet, resolved: &Resolved, out: &mut HashSet<(Kind, P)>) {
    for (key, found) in resolved.iter() {
        if set.get(found.style).is_some_and(|s| !s.common && !s.default) {
            out.insert(*key);
        }
    }
}

/// The view of a chain from `style` (when there is one) over the default styles.
fn view_from<'a>(r: &mut Reader, cx: &mut Cx<'a>, styles: &[Option<usize>]) -> Result<View<'a>, OdgError> {
    let mut layers = Vec::new();
    for at in styles.iter().flatten() {
        layers.push((cx.res.resolved(r, cx.set, *at)?, Serves::All));
    }
    layers.extend(cx.sheets.defaults.iter().cloned());
    Ok(View { set: cx.set, layers })
}

/// The links and local cells of a shape whose `draw:style-name` is `graphic` and `draw:text-style-name` is `paragraph`, with its DiaCraft
/// data when `tier2` (a copy has none), worked out once for each such pair.
fn shape_style(r: &mut Reader, cx: &mut Cx<'_>, graphic: Option<usize>, paragraph: Option<usize>, tier2: bool) -> Result<Rc<ShapeStyle>, OdgError> {
    if let Some(done) = cx.styles.get(&(graphic, paragraph, tier2)) {
        return Ok(Rc::clone(done));
    }
    let set = cx.set;
    let base = cx.sheets.base();
    let sheet_of = |at: Option<usize>| at.and_then(|i| set.get(i)).and_then(|s| s.sheet).unwrap_or(0);
    // The links: the first common style of the graphic chain, or the root.
    let mut style_links = style_read::common_links(r, cx, graphic, paragraph)?;
    // The three links DiaCraft wrote, when each names a common style.
    // The names were looked up once, when the style was read (`StyleSet::resolve`); none is hashed again for each pair.
    style_read::written_links(r, set, graphic, tier2, &mut style_links);
    let links = Links { line: Some(sheet_of(style_links.line)), fill: Some(sheet_of(style_links.fill)), text: Some(sheet_of(style_links.text_link)) };
    let mut local = Out::default();
    // Line and fill cells: what the automatic styles set and the links do not give.
    if let Some(g) = graphic {
        style_read::line_fill_cells(r, cx, &base, g, &style_links, &mut local)?;
    }
    // Text cells: what the text chain gives and the text link cannot reach.
    let (full_text, against, full_size, text_layers) = style_read::text_cells(r, cx, &base, graphic, paragraph, style_links.text_link)?;
    // Tab stops equal to those the text link gives are not local, as any other cell.
    style_read::tab_stops(r, full_text, &against, &mut local);
    let text_size = full_size.unwrap_or(base.size);
    let patterns = (pattern_on(cx, links, &local, "FillPattern"), pattern_on(cx, links, &local, "LinePattern"));
    let made = Rc::new(ShapeStyle { links, local, text_layers, text_size, patterns });
    r.take_items(made.local.cells())?;
    cx.styles.insert((graphic, paragraph, tier2), Rc::clone(&made));
    Ok(made)
}

/// What a frame's `draw:image` shows: the picture's bytes from the package, or inline as
/// `office:binary-data`, as the shape's foreign data, `ForeignType` `Bitmap` for PNG, JPEG, GIF and BMP and `EnhMetaFile` for EMF, by the
/// bytes' own signature. A picture that cannot be found, or past the pictures' budget, leaves the shape with none (a placeholder draws).
///
/// **Cost.** A part is measured before anything is copied, and the model shares the package's own bytes: a part named by many frames is
/// one copy and is charged to the media budget once ([`Shared`]). Inline data is measured from its characters before it is decoded, and
/// decoded once, into the bytes the model keeps.
fn picture<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, image: &'t El) -> Result<ForeignData, OdgError> {
    let mut foreign = picture_shown(r, names, cx, image)?;
    // The `draw:image` element's own attributes (its link type, its MIME type), as written and held on the picture; its `xlink:href` too when the picture is not held (a linked
    // picture's href is all there is of it), since a picture held is named by its part. Charged before they are made.
    let attrs = names.attrs(image);
    let no_picture = foreign.picture.is_none();
    let wanted = |a: &&values::names::Attr<'_>| no_picture || !(a.ns == Ns::Xlink && a.local == "href");
    if attrs.iter().any(|a| wanted(&a)) {
        r.take_items(cost::EXT_FOREIGN)?;
        let pairs: Vec<(&str, &str)> = attrs.iter().filter(wanted).map(|a| (a.name, a.value)).collect();
        // The list is shared by every picture that holds the same one (the link type and the MIME type of all of them), charged when it is first made.
        foreign.ext.make_mut().odf.raw = held::intern(r, cx.shared, &pairs)?;
    }
    Ok(foreign)
}

fn picture_shown<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, image: &'t El) -> Result<ForeignData, OdgError> {
    let attrs = names.attrs(image);
    r.saw_attrs(attrs.len());
    let mut foreign = ForeignData::default();
    let data = image.elements().find(|c| names.is(c, Ns::Office, "binary-data"));
    // In a flat drawing inline data wins over an href beside it, and a picture with only an href is linked, outside the document: it is not read.
    let href = attrs.peek(Ns::Xlink, "href").filter(|_| cx.package.is_some() || data.is_none());
    let found = match (href, cx.package) {
        (Some(href), Some(package)) => match resolve_href(package, href) {
            Some(name) => part_picture(r, cx, name)?,
            None => Picture::Missing,
        },
        (Some(_), None) => Picture::Linked,
        (None, _) => match data {
            Some(data) => inline_picture(r, data)?,
            None => Picture::Missing,
        },
    };
    let media = match found {
        Picture::Shown(media) => media,
        Picture::Linked => {
            // One warning for the document, that counts them: it is given when the read is done.
            r.report.linked_pictures = r.report.linked_pictures.saturating_add(1);
            r.keep("picture_linked");
            return Ok(foreign);
        }
        Picture::Missing => {
            r.warn("picture_missing", || "a frame's picture is not in the package; a placeholder draws".to_owned());
            r.keep("picture_missing");
            return Ok(foreign);
        }
        Picture::OverBudget => {
            r.keep("picture_over_budget");
            return Ok(foreign);
        }
    };
    match signature(&media.bytes).1 {
        Some(t) => foreign.attrs.push("ForeignType", t),
        None => r.keep("picture_format"),
    }
    foreign.picture = Some(media);
    r.take_items(2)?;
    Ok(foreign)
}

/// The content type and `ForeignType` of a picture by its bytes' signature; `None` for a format this reader does not hold.
///
/// The table is the writer's too (`crate::package::picturetype`): a picture the writer writes under a type reads back as it.
fn signature(bytes: &[u8]) -> (&'static str, Option<&'static str>) {
    match crate::package::picturetype::held_kind(bytes) {
        Some(kind) => (kind.media, Some(kind.foreign)),
        None => ("application/octet-stream", None),
    }
}

/// The picture of the part `name`: the one made for an earlier frame, or made now, measured against the media budget before anything is
/// copied and sharing the package's bytes.
fn part_picture(r: &mut Reader, cx: &mut Cx<'_>, name: String) -> Result<Picture, OdgError> {
    if let Some(made) = cx.shared.pictures.get(&name) {
        return Ok(made.clone().map_or(Picture::OverBudget, Picture::Shown));
    }
    let Some(package) = cx.package else { return Ok(Picture::Missing) };
    let Some(bytes) = package.part_shared(&name) else { return Ok(Picture::Missing) };
    let len = bytes.len() as u64;
    let made = if len > r.media_left {
        None
    } else {
        r.media_left -= len;
        r.report.work.media_bytes = r.report.work.media_bytes.saturating_add(len);
        let by_signature = signature(&bytes).0;
        let manifest = package.manifest().entry(&name).and_then(|e| e.media_type.as_deref()).filter(|t| !t.is_empty());
        let content_type = manifest.unwrap_or(by_signature);
        Some(Arc::new(Media { part: Arc::from(name.as_str()), content_type: Arc::from(content_type), bytes }))
    };
    r.take_bytes(name.len())?;
    cx.shared.pictures.insert(name, made.clone());
    Ok(made.map_or(Picture::OverBudget, Picture::Shown))
}

/// An inline picture, `office:binary-data`: refused past the media budget by its characters' count before it is decoded (four characters
/// give three bytes, padding aside), then decoded once into the bytes the model keeps.
fn inline_picture(r: &mut Reader, data: &El) -> Result<Picture, OdgError> {
    let pieces: Vec<&str> =
        data.children.iter().filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None }).collect();
    let characters: u64 = pieces.iter().map(|p| p.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=').count() as u64).sum();
    if characters.saturating_mul(3) / 4 > r.media_left {
        return Ok(Picture::OverBudget);
    }
    let Some(len) = base64_into(&pieces, None) else { return Ok(Picture::Missing) };
    let mut bytes: Arc<[u8]> = std::iter::repeat_n(0u8, len).collect();
    if let Some(out) = Arc::get_mut(&mut bytes) {
        base64_into(&pieces, Some(out));
    }
    r.media_left = r.media_left.saturating_sub(len as u64);
    r.report.work.media_bytes = r.report.work.media_bytes.saturating_add(len as u64);
    let content_type = signature(&bytes).0;
    Ok(Picture::Shown(Arc::new(Media { part: Arc::from(crate::package::picturetype::INLINE_PART), content_type: Arc::from(content_type), bytes })))
}

/// The bytes of inline picture data (`office:binary-data`) that a fill image's definition holds: refused, by the characters' count and before it is decoded, when it does
/// not fit the media budget; `None` for text that is not base64. Charged to the media budget.
pub(in crate::read) fn inline_bytes(r: &mut Reader, pieces: &[&str]) -> Option<Arc<[u8]>> {
    let characters: u64 = pieces.iter().map(|p| p.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=').count() as u64).sum();
    if characters.saturating_mul(3) / 4 > r.media_left {
        return None;
    }
    let len = base64_into(pieces, None)?;
    let mut bytes: Arc<[u8]> = std::iter::repeat_n(0u8, len).collect();
    if let Some(out) = Arc::get_mut(&mut bytes) {
        base64_into(pieces, Some(out));
    }
    r.media_left = r.media_left.saturating_sub(len as u64);
    r.report.work.media_bytes = r.report.work.media_bytes.saturating_add(len as u64);
    Some(bytes)
}

/// An `xlink:href` as an entry of the package: percent-decoded with a leading `./` stripped, matched exactly; else as
/// written. `None` when neither names an entry.
pub(in crate::read) fn resolve_href(package: &Package, href: &str) -> Option<String> {
    let decoded = percent_decode(href);
    let stripped = decoded.strip_prefix("./").unwrap_or(&decoded).to_owned();
    if package.part(&stripped).is_some() {
        return Some(stripped);
    }
    let raw = href.strip_prefix("./").unwrap_or(href);
    package.part(raw).is_some().then(|| raw.to_owned())
}

/// Base64 (RFC 4648, the standard alphabet), white space ignored, over the text `pieces` in turn: the decoded length, and the bytes written
/// into `out` when it is given (of that length). `None` for text that is not base64.
fn base64_into(pieces: &[&str], mut out: Option<&mut [u8]>) -> Option<usize> {
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut padding = false;
    let mut len = 0usize;
    for c in pieces.iter().flat_map(|p| p.bytes()) {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            padding = true;
            continue;
        }
        if padding {
            return None;
        }
        acc = (acc << 6) | u32::from(sextet(c)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if let Some(slot) = out.as_deref_mut().and_then(|o| o.get_mut(len)) {
                *slot = ((acc >> bits) & 0xFF) as u8;
            }
            len += 1;
        }
    }
    Some(len)
}

/// [`base64_into`] of one text, into a new vector.
fn base64(text: &str) -> Option<Vec<u8>> {
    let len = base64_into(&[text], None)?;
    let mut out = vec![0u8; len];
    base64_into(&[text], Some(&mut out));
    Some(out)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/shapes/frame_shows/kani_proofs.rs"]
mod kani_proofs;
