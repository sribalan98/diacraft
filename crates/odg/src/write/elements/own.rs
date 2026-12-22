//! The ownership table in code: which ODF attributes the writer writes, which cells feed each, what a change to one of those cells does, and the
//! arithmetic that turns the cells of a shape into the attributes of its element and back.
//!
//! What a save writes is a few families of attribute ([`Family`]), each fed by named cells ([`TABLE`]); everything else of the element stays as the
//! file has it. [`shape_change`] finds a change to a cell, and the editor of attributes writes only attributes of the table ([`owns`]),
//! so the table says what the writer writes. A model's lengths are inches and its angles radians, with y running up from the page's lower left; an
//! element's are in its own units, with y running down from the page's top. A shape's pose on the page ([`Pose`], [`pose_2d`]) is worked out
//! through every group around it, and the save writes what differs from the pose as read ([`Frame`]).
mod outline_write;
mod page_turn;
mod sheet_compare;
mod tier2_delta;

use diacraft_doc::{Passthrough, Shape, ShapeType, Sheet};

use crate::read::Affine;
use crate::write::{markup::lengths::same, paragraphs, splice, styling};
pub(crate) use outline_write::OutlineWrite;
pub(crate) use page_turn::{NO_TURN, PageTurn, wrap_turn};
pub(crate) use tier2_delta::Tier2Delta;

/// The sections of a shape's sheet the writer sets apart when it looks for what only the extension can carry: the outline's, the handles', the modifiers' and
/// the two the text's formatting is read from. Each is the model's name of the section (a formula spells two of them another way).
pub(crate) const SPECIAL_SECTIONS: [&str; 5] = ["Geometry", crate::sections::CONTROL, crate::sections::USER, "Character", "Paragraph"];

/// The ownership table: each row is the attributes of a family that one group of cells feeds.
pub(crate) const TABLE: &[Row] = &[
    // Cells: PinX, PinY, LocPinX, LocPinY, Width, Height, Angle, FlipX, FlipY
    Row {
        family: Family::Transform,
        attributes: &["svg:x", "svg:y", "svg:width", "svg:height", "draw:transform", "svg:cx", "svg:cy", "svg:r", "svg:rx", "svg:ry"],
        action: Action::Regenerate,
        words: "a change of a shape's place, size or turn",
    },
    // Cells: BeginX, BeginY, EndX, EndY
    Row {
        family: Family::Transform,
        attributes: &["svg:x1", "svg:y1", "svg:x2", "svg:y2", "draw:transform"],
        action: Action::Regenerate,
        words: "a change of the ends of a line",
    },
    // Cells: Geometry, Connect
    Row {
        family: Family::Route,
        attributes: &[
            "svg:d",
            "svg:viewBox",
            "draw:id",
            "draw:start-shape",
            "draw:start-glue-point",
            "draw:end-shape",
            "draw:end-glue-point",
            // Kept until DiaCraft routes the connector anew, and taken out with the route (Connectors).
            "draw:line-skew",
        ],
        action: Action::Regenerate,
        words: "a change of a connector's glue",
    },
    // Cells: LayerMember, Layer
    Row {
        family: Family::Layer,
        attributes: &["draw:layer", "draw:display", "draw:protected"],
        action: Action::Regenerate,
        words: "a change of a shape's layer or of a layer's flags",
    },
    Row { family: Family::Order, attributes: &["draw:z-index"], action: Action::Place, words: "a change of a shape's place among the others" },
    // Cells: Geometry, Rounding, FlipX, FlipY
    Row {
        family: Family::Geometry,
        attributes: &["draw:enhanced-path", "draw:points", "svg:d", "draw:corner-radius", "draw:mirror-horizontal", "draw:mirror-vertical"],
        action: Action::Refuse,
        words: "a change of a shape's geometry",
    },
    // Cells: FillPattern, FillForegnd, FillForegndTrans, LinePattern, LineWeight, LineColor, LineColorTrans, LineCap, BeginArrow,
    // BeginArrowSize, EndArrow, EndArrowSize, ShdwPattern, ShapeShdwType, ShdwForegnd, ShdwForegndTrans, ShapeShdwOffsetX,
    // ShapeShdwOffsetY, VerticalAlign, TopMargin, BottomMargin, LeftMargin, RightMargin
    Row {
        family: Family::Restyle,
        attributes: &[
            "draw:style-name",
            "draw:fill",
            "draw:fill-color",
            "draw:fill-gradient-name",
            "draw:fill-hatch-name",
            "draw:fill-hatch-solid",
            "draw:fill-image-name",
            // The rest of a fill picture's attributes: taken out with the picture when the new kind of fill no longer uses it (`draw:fill`).
            "draw:fill-image-width",
            "draw:fill-image-height",
            "draw:fill-image-ref-point",
            "draw:fill-image-ref-point-x",
            "draw:fill-image-ref-point-y",
            "style:repeat",
            "draw:opacity",
            "draw:opacity-name",
            "draw:stroke",
            "draw:stroke-dash",
            "svg:stroke-width",
            "svg:stroke-color",
            "svg:stroke-opacity",
            "svg:stroke-linecap",
            "draw:stroke-linejoin",
            "draw:marker-start",
            "draw:marker-end",
            "draw:marker-start-width",
            "draw:marker-end-width",
            "draw:marker-start-center",
            "draw:marker-end-center",
            // The shadow.
            "draw:shadow",
            "draw:shadow-color",
            "draw:shadow-opacity",
            "draw:shadow-offset-x",
            "draw:shadow-offset-y",
            "draw:textarea-vertical-align",
            "fo:padding",
            "fo:padding-top",
            "fo:padding-bottom",
            "fo:padding-left",
            "fo:padding-right",
            // Written by a retext of a custom shape whose style has none (the ownership row for it feeds from no cell).
            "draw:auto-grow-height",
            // A paragraph's or a run's style: written on a paragraph's tag and a span's, which no shape's tag is.
            "text:style-name",
            // The parent of a shape's automatic style: its three links.
            "style:parent-style-name",
        ],
        action: Action::Regenerate,
        words: "a restyle of a shape",
    },
    // Cells: PageWidth, PageHeight, PageLeftMargin, PageRightMargin, PageTopMargin, PageBottomMargin, PrintPageOrientation
    Row {
        family: Family::Page,
        attributes: &[
            "fo:page-width",
            "fo:page-height",
            "fo:margin-left",
            "fo:margin-right",
            "fo:margin-top",
            "fo:margin-bottom",
            "style:print-orientation",
            "style:name",
            "style:display-name",
            "style:page-layout-name",
            "draw:master-page-name",
            // A page's own name (`draw:name`, shape and page): written for a page renamed, and for a page that is given the name it had.
            "draw:name",
        ],
        action: Action::Regenerate,
        words: "a change of a page's size, margins or orientation",
    },
    // The attributes of the style of a paragraph and of a run: written into the style the file's paragraph or span names (where it stands, or a copy), for the
    // cells of the row that changed (`runs::owned`), the other attributes staying as the file has them.
    // Cells: Size, Style, Case, Pos, Color, Letterspace, FontScale, Font, AsianFont, ComplexScriptFont, LangID, HorzAlign, Flags, IndLeft,
    // IndRight, IndFirst, SpBefore, SpAfter, SpLine
    Row {
        family: Family::TextStyle,
        attributes: &[
            "fo:font-size",
            "fo:font-weight",
            "fo:font-style",
            "fo:font-variant",
            "style:font-weight-complex",
            "style:font-style-complex",
            "style:text-underline-style",
            "style:text-underline-type",
            "style:text-line-through-style",
            "style:text-line-through-type",
            "style:text-overline-style",
            "style:text-underline-color",
            "style:text-underline-width",
            "style:text-line-through-color",
            "style:text-line-through-width",
            "style:text-overline-color",
            "style:text-overline-width",
            "fo:text-transform",
            "style:text-position",
            "fo:color",
            "fo:letter-spacing",
            "style:text-scale",
            "style:font-name",
            "fo:font-family",
            "style:font-name-asian",
            "style:font-family-asian",
            "style:font-name-complex",
            "style:font-family-complex",
            // A run's language, into the triplet of its script type.
            "fo:language",
            "fo:script",
            "fo:country",
            "style:rfc-language-tag",
            "style:language-asian",
            "style:script-asian",
            "style:country-asian",
            "style:rfc-language-tag-asian",
            "style:language-complex",
            "style:script-complex",
            "style:country-complex",
            "style:rfc-language-tag-complex",
            "fo:text-align",
            "fo:text-align-last",
            "style:writing-mode",
            "fo:margin-left",
            "fo:margin-right",
            "fo:text-indent",
            "fo:margin-top",
            "fo:margin-bottom",
            "fo:line-height",
            "style:line-spacing",
            "style:line-height-at-least",
        ],
        action: Action::Regenerate,
        words: "a restyle of a paragraph or a run",
    },
    // **A bevel and a 3-D turn** (the extrusion row and its `draw:secondary-fill-color` row): what the effect cells make of a custom shape's
    // geometry and of its style, written again when one of them changes (`write::extrude`).
    // Cells: `crate::extrusion::CELLS`
    Row {
        family: Family::Outline,
        attributes: &[
            "draw:extrusion",
            "draw:extrusion-depth",
            "draw:extrusion-rotation-angle",
            "dr3d:projection",
            "draw:extrusion-skew",
            "draw:extrusion-viewpoint",
            "draw:extrusion-color",
            "draw:extrusion-first-light-direction",
            "draw:extrusion-first-light-level",
            "draw:extrusion-first-light-harsh",
            "draw:extrusion-second-light-direction",
            "draw:extrusion-second-light-level",
            "draw:extrusion-brightness",
            "draw:extrusion-metal",
            "draw:extrusion-diffusion",
            "draw:extrusion-specularity",
            "draw:extrusion-shininess",
            "draw:extrusion-light-face",
            "dr3d:shade-mode",
        ],
        action: Action::Regenerate,
        words: "a change of a shape's bevel or 3-D turn",
    },
    // Cells: BevelDepthColor
    Row {
        family: Family::Restyle,
        attributes: &["draw:secondary-fill-color"],
        action: Action::Regenerate,
        words: "a change of the colour of a shape's sides",
    },
    // Cells: Geometry
    Row {
        family: Family::Outline,
        // The glue points of a custom shape's geometry are written again when the model's connection points changed (`glue.rs`).
        attributes: &["draw:points", "draw:enhanced-path", "draw:modifiers", "draw:glue-points", "draw:glue-point-leaving-directions"],
        action: Action::Regenerate,
        words: "a change of a shape's outline",
    },
    // **A flip of a shape of the file** (the bullet on flips): the mirrors and the text turn of a custom shape's geometry, a picture's
    // `style:mirror`, and, of a plain element written again as a custom shape, the attributes of its kind, which are taken out.
    // Cells: FlipX, FlipY
    Row {
        family: Family::Outline,
        attributes: &[
            "draw:mirror-horizontal",
            "draw:mirror-vertical",
            "draw:text-rotate-angle",
            "style:mirror",
            "draw:points",
            "svg:viewBox",
            "svg:d",
            "draw:kind",
            "draw:start-angle",
            "draw:end-angle",
            "svg:cx",
            "svg:cy",
            "svg:r",
            "svg:rx",
            "svg:ry",
            "draw:corner-radius",
            "draw:corners",
            "draw:concave",
            "draw:sharpness",
            "draw:caption-point-x",
            "draw:caption-point-y",
            "dr3d:transform",
        ],
        action: Action::Regenerate,
        words: "a flip of a shape",
    },
    // Cells: Text
    Row { family: Family::Text, attributes: &[], action: Action::Refuse, words: "a change of a shape's text" },
    // Cells: Style
    Row { family: Family::Style, attributes: &[], action: Action::Refuse, words: "a change of a shape's style or of another cell" },
];

/// The cells that make a shape's place on the page, which the save compares by value and writes into the element: the nine of a frame and the
/// four ends of a segment. A change to one is a change of the family *Transform*, and the rest of the shape is compared without them.
pub(crate) const POSE_CELLS: [&str; 13] =
    ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// Which `Geometry` section of a connector a save reads as its route: section 0.
const ROUTE_SECTION: u32 = 0;

/// The cells of a 1-D shape's two ends: a connector's are rebuilt from its glue (a formula that names the shape it is glued to), and the route is written from
/// them.
pub(crate) const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The cells that say where the pin stands in the frame: the markup's frame says where the shape is, and the reader puts the pin at its centre (`Width*0.5`), so a place
/// that is another constant is the extension's.
const PIN_PLACES: [&str; 2] = ["LocPinX", "LocPinY"];

/// The words of the refusal of a change of a shape's style links that is not from one style sheet to another (the form of a parent).
pub(crate) const WORDS_LINKS: &str =
    "a change of a shape's style links that leaves them naming different style sheets (the file says a parent, which is one style sheet)";

/// The words of a refusal of a text set on a picture or an object frame.
pub(crate) const WORDS_FRAME_TEXT: &str = "a text on a picture or an object frame (the file's place for the text of a graphic frame is not one this save writes, and the reader reads none from it)";

/// One family of what the writer writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    /// A shape's place, size and turn.
    Transform,
    /// A connector's path and glue.
    Route,
    /// A shape's place among its sisters.
    Order,
    /// A shape's outline (`draw:enhanced-path`, `draw:points`, `svg:d` of a path), written in `write/elements/geometry.rs`.
    Geometry,
    /// A shape's text, written in `write/paragraphs/`.
    Text,
    /// A shape's styles and every other cell, written in `write/styling/`.
    Style,
    /// The attributes of a shape's automatic style that the cells of a restyle feed.
    Restyle,
    /// The attributes of a paragraph's or a run's automatic style that the cells of its row feed (R8, "Styles" and "Text"): written into the style the file's paragraph or
    /// span names, and into no shape's own style (a separate family from [`Family::Restyle`]).
    TextStyle,
    /// A page's size, margins and orientation, and the master page and layout that hold them.
    Page,
    /// The attribute that holds a shape's outline: `draw:points`, `draw:enhanced-path`, and a custom shape's `draw:modifiers`; and `svg:d` of a path.
    Outline,
    /// A shape's layer (`draw:layer`), written on a shape of the file only when the model puts it on a layer the save declares, and a layer's flags
    /// (`draw:display`, `draw:protected` of a `draw:layer` of the document's layer set).
    Layer,
}

/// What an edit of a shape's outline is: the model's sheet, which the outline is written from, whether its `Geometry` sections changed, and the
/// modifiers a handle changed (the place in `draw:modifiers` and the value).
#[derive(Clone, Debug)]
pub(crate) struct GeoEdit {
    pub sheet: std::sync::Arc<Sheet>,
    pub outline: bool,
    pub modifiers: Vec<(usize, f64)>,
}

/// What a change to the cells of a family does to its attributes (the column "On a cell edit").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Write the attribute again from the cells, in its place.
    Regenerate,
    /// Move the element, or write its `draw:z-index` where the page's shapes carry it.
    Place,
    /// A change is refused with the words given: a later task writes it.
    Refuse,
}

/// A row of the table: a family, the attributes it writes, and what an edit does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Row {
    pub family: Family,
    /// The attributes (as `prefix:local` with the prefix of ODF's own conventions) the writer writes for it.
    pub attributes: &'static [&'static str],
    pub action: Action,
    /// What a refusal says.
    pub words: &'static str,
}

/// A frame's place on the page: its centre (inches, y up), the linear part of its map (a, b, c, d), and its size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub centre: (f64, f64),
    pub lin: [f64; 4],
    pub size: (f64, f64),
}

/// What a change of a 2-D shape's pose is: the pose of the model as it is against the pose of the model as it was read. A translation moves the
/// element's translation and keeps a shear and every other term; a reshape is written whole in the canonical form of R7, dropping a shear with
/// one note.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Frame {
    /// Nothing changed.
    Same,
    /// The frame moved by this much (inches, y up) and is the same size and turn.
    Translate { dx: f64, dy: f64 },
    /// Its size or turn changed: the frame as it is now.
    Reshape(Pose),
}

/// What the cells of a shape's sheet say besides its pose and, for a connector, its route.
#[derive(Debug)]
#[expect(clippy::large_enum_variant, reason = "made for one shape at a time and given up the same turn")]
pub(crate) enum SheetChange {
    /// Nothing the save writes.
    Same,
    /// A restyle, an edit of the outline, or both, and what is carried by DiaCraft's extension (tier 2).
    Edit { style: Option<styling::stylemap::StyleEdit>, geo: Option<GeoEdit>, delta: Option<Tier2Delta> },
    /// A change the writer does not write, in words.
    Refuse(&'static str),
}

/// What a save makes of a shape's tier 2: the shape as the model has it, the `ID` it has, and what changed that only the extension can say. The shape's
/// own style may carry tier 2 already, and a pose, a text or a name that changed is written into the attributes that hold it too.
#[derive(Clone, Debug)]
pub(crate) struct Tier2Edit {
    pub id: u32,
    /// The shape was read as a copy of another (its style carries an `ID` an earlier shape carries): its style's attributes are that shape's, the copy holds
    /// none of DiaCraft's data, and an edit of it gives it a tier 2 of its own with its own `ID`.
    pub copy: bool,
    pub model: std::sync::Arc<Shape>,
    pub delta: Tier2Delta,
    /// The tier-2 items of the shape that tier 3 found stale when the file was read (their native outputs changed in another program): the reader left them out, and
    /// an edit that writes the extension again must not write them as current (`PageShapes::stale`).
    pub stale: Vec<crate::ext::fingerprint::Key>,
    /// What the save writes of the shape's outline (a path, its points or its modifiers): the native outputs the fingerprints of the outline stand for change with it.
    pub outline: OutlineWrite,
    /// The native outputs of the file's markup that the shape's tier-2 items rest on, as the file had them when it was read (`PageShapes::natives`): what a missing
    /// fingerprint is stamped from.
    pub natives: Option<crate::ext::tier3::Natives>,
    /// Which ends (the begin, the end) lost their glue in this edit: the glue a segment the file holds as a polyline carries in DiaCraft's data goes with it. A connector's
    /// glue is the element's, and an end taken out of it by the plan's own write.
    pub unglued: [bool; 2],
    /// The ends the model glued to a connector it made, which the markup cannot say: carried in this connector's data when the connector they go to is written as one (`Glue::to_sheet`). Empty for any other shape.
    pub onto: Vec<crate::ext::payload::Glue>,
    /// What the model glues the ends of a 1-D shape with data in the file to, with the places they are drawn at now: the glue the data carries is held to it. `None` for any other shape.
    pub glue_now: Option<Vec<crate::ext::payload::Glue>>,
    /// The cells of a connector's ends that the glue the save writes rebuilds when the file is read: nothing of them is carried, and what the style carried of them
    /// before is let go.
    pub rebuilt: Vec<&'static str>,
    /// Whether the save writes the shape's words. The fingerprint of the formatting that the file's markup had (`fp-format`) counts them, so it is made again for the words written.
    pub retext: bool,
    /// Whether the edit changed the shape's shadow: DiaCraft's data of the shadow's cells is then made anew against the style written (`write::styling::shadow`).
    pub shadow: bool,
    /// The save gives the shape its `ID` whether or not it carries other data: something names it, and the reader would number it by its place.
    pub stamp: bool,
    /// The fingerprints of an extrusion this save writes: each replaces, or takes out, the one of its cell. Empty when no extrusion is written.
    pub extruded: Vec<crate::extrusion::Stamped>,
    /// The record of an inherited extrusion as this save leaves it: `None` when the save writes no extrusion, so that the file's stays, `Some(None)` to take it out.
    pub record: Option<Option<String>>,
}

/// What a shape's change is, besides its pose and, for a connector, its route.
#[derive(Debug)]
#[expect(clippy::large_enum_variant, reason = "made for one shape at a time and given up the same turn")]
pub(crate) enum ShapeChange {
    Same,
    /// A restyle, a retext, or both.
    Edit {
        style: Option<styling::stylemap::StyleEdit>,
        text: Option<paragraphs::text::TextEdit>,
        geo: Option<GeoEdit>,
        delta: Option<Tier2Delta>,
        /// A change of the title or the description: the elements `svg:title` and `svg:desc` to write.
        alt: Option<splice::shapes::alt::AltEdit>,
    },
    /// A change the writer does not write, in words.
    Refuse(&'static str),
    /// A text whose paragraphs, in the lists a retext makes of them, would pass the memory a save may hold.
    Memory,
}

/// The modifiers whose value differs between two sheets: the `User` rows `ODFMod<n>` by the number their `Value` holds (a handle's drag changes
/// the cached value of a formula and not the formula, which [`cell_same`] does not see).
fn modifier_changes(old: &Sheet, new: &Sheet, steps: &mut u64) -> Vec<(usize, f64)> {
    // The `User` section of each sheet is indexed once, by the number after `ODFMod` in a row's name: one pass of its rows, each a step, and one
    // look in the index for each modifier of the new sheet (a search of the rows for each modifier, by a name made for it, was quadratic in the rows).
    let index = |sheet: &Sheet, steps: &mut u64| -> std::collections::HashMap<usize, f64> {
        let mut out = std::collections::HashMap::new();
        for user in sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
            for row in user.rows.iter() {
                *steps = steps.saturating_add(1);
                let number =
                    row.name.as_deref().and_then(|n| n.strip_prefix("ODFMod")).filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
                if let (Some(n), Some(value)) =
                    (number.and_then(|d| d.parse::<usize>().ok()), row.cells.get("Value").and_then(|c| c.value.as_ref()?.number()))
                {
                    out.entry(n).or_insert(value);
                }
            }
        }
        out
    };
    let was = index(old, steps);
    let mut changes: Vec<(usize, f64)> = Vec::new();
    for (n, b) in index(new, steps) {
        *steps = steps.saturating_add(1);
        if was.get(&n).is_some_and(|a| *a != b) {
            changes.push((n, b));
        }
    }
    changes.sort_unstable_by_key(|c| c.0);
    changes
}

/// The family an attribute the writer writes belongs to, or `None` for one the table does not own: the editor refuses to write it.
pub(crate) fn owns(attribute: &str) -> Option<Family> {
    TABLE.iter().find(|row| row.action != Action::Refuse && row.attributes.contains(&attribute)).map(|row| row.family)
}

/// The local name of an attribute the writer writes, as the table spells it (the name itself, and no copy): `None` for one it does not.
pub(crate) fn static_local(local: &str) -> Option<&'static str> {
    TABLE.iter().filter(|row| row.action != Action::Refuse).flat_map(|row| row.attributes.iter()).find_map(|a| {
        let (_, name) = a.split_once(':')?;
        (name == local).then_some(name)
    })
}

/// What a refusal of a family says.
pub(crate) fn refusal(family: Family) -> &'static str {
    TABLE.iter().find(|row| row.family == family && row.action == Action::Refuse).map_or("a change the writer does not write", |row| row.words)
}

/// The number a cell holds, or 0 when the sheet has no such cell (a frame's `Angle` and flips are only there when they are not 0); `None` for a
/// cell whose value is not a number.
pub(crate) fn cell_number(sheet: &Sheet, name: &str) -> Option<f64> {
    match sheet.cell(name) {
        None => Some(0.0),
        Some(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
    }
}

/// The map that takes a point of the shape's own frame to its parent's, inches, y up: subtract the pin's place in the frame, flip,
/// turn counterclockwise, add the pin. `None` for a cell that is not a number.
pub(crate) fn local_to_parent(sheet: &Sheet) -> Option<Affine> {
    let n = |name: &str| cell_number(sheet, name);
    let (pin_x, pin_y, loc_x, loc_y, angle) = (n("PinX")?, n("PinY")?, n("LocPinX")?, n("LocPinY")?, n("Angle")?);
    let flip = |name: &str| n(name).map(|v| if v == 1.0 { -1.0 } else { 1.0 });
    let (fx, fy) = (flip("FlipX")?, flip("FlipY")?);
    let (s, c) = angle.sin_cos();
    // x' = c fx u - s fy v, y' = s fx u + c fy v, then the pin; with the pin's place in the frame taken off first.
    let (a, b, cc, d) = (c * fx, s * fx, -s * fy, c * fy);
    Some(Affine { a, b, c: cc, d, e: pin_x - (a * loc_x + cc * loc_y), f: pin_y - (b * loc_x + d * loc_y) })
}

/// `outer` after `inner`: the map that does `inner` first and then `outer`.
pub(crate) fn compose(outer: &Affine, inner: &Affine) -> Affine {
    inner.then(outer)
}

/// The pose of the 2-D shape whose own sheet is `sheet`, in a parent whose map to the page is `parent`. `None` for a cell that is not a number.
pub(crate) fn pose_2d(sheet: &Sheet, parent: &Affine) -> Option<Pose> {
    let map = compose(parent, &local_to_parent(sheet)?);
    let (w, h) = (cell_number(sheet, "Width")?, cell_number(sheet, "Height")?);
    Some(Pose { centre: map.apply(w / 2.0, h / 2.0), lin: [map.a, map.b, map.c, map.d], size: (w, h) })
}
/// A place on the page (inches, y up) in millionths of an inch, as DiaCraft's data carries the place an end was written at; `None` for a place that is no number or is past what a length may be.
#[expect(clippy::cast_possible_truncation, reason = "a finite length below 1e9 inches times a million stays inside i64")]
pub(crate) fn place_micro((x, y): (f64, f64)) -> Option<(i64, i64)> {
    let micro = |v: f64| Some(v).filter(|v| v.is_finite() && v.abs() < 1.0e9).map(|v| (v * 1.0e6).round() as i64);
    Some((micro(x)?, micro(y)?))
}

/// The two ends of the 1-D shape whose own sheet is `sheet`, in a parent whose map to the page is `parent`: inches, y up.
pub(crate) fn ends(sheet: &Sheet, parent: &Affine) -> Option<[(f64, f64); 2]> {
    let n = |name: &str| cell_number(sheet, name);
    Some([parent.apply(n("BeginX")?, n("BeginY")?), parent.apply(n("EndX")?, n("EndY")?)])
}

fn same_point(a: (f64, f64), b: (f64, f64)) -> bool {
    same(a.0, b.0) && same(a.1, b.1)
}

/// The change from the pose a shape was read with to the pose it has: the family *Transform* of a 2-D shape.
pub(crate) fn frame(old: &Pose, new: &Pose) -> Frame {
    let same_size = same(old.size.0, new.size.0) && same(old.size.1, new.size.1);
    let same_turn = old.lin.iter().zip(&new.lin).all(|(a, b)| (a - b).abs() <= 1e-9);
    match (same_size && same_turn, same_point(old.centre, new.centre)) {
        (true, true) => Frame::Same,
        (true, false) => Frame::Translate { dx: new.centre.0 - old.centre.0, dy: new.centre.1 - old.centre.1 },
        (false, _) => Frame::Reshape(*new),
    }
}

/// The turn a pose's linear part is, counterclockwise in radians, when it is a turn and no more: not flipped, not scaled or sheared.
pub(crate) fn turn_of(pose: &Pose) -> Option<f64> {
    let [a, b, c, d] = pose.lin;
    let rotation = (a - d).abs() <= 1e-9 && (b + c).abs() <= 1e-9 && ((a * a + b * b) - 1.0).abs() <= 1e-9;
    rotation.then(|| if b == 0.0 && a > 0.0 { 0.0 } else { b.atan2(a) })
}

/// The flips a sheet holds, as the factors they put on the frame's axes: `-1` for a flipped axis (`FlipX` or `FlipY` 1), else `1`. `None` for a cell that is
/// not a number.
pub(crate) fn flips_of(sheet: &Sheet) -> Option<(f64, f64)> {
    let flip = |name: &str| cell_number(sheet, name).map(|v| if v == 1.0 { -1.0 } else { 1.0 });
    Some((flip("FlipX")?, flip("FlipY")?))
}

/// `pose` with the flips `flips` undone: the linear part of a shape is its turn after its flips (`local_to_parent`), so the first column times the flip of x
/// and the second times the flip of y leave the turn.
pub(crate) fn unflipped(pose: &Pose, flips: (f64, f64)) -> Pose {
    let [a, b, c, d] = pose.lin;
    // The factors are exactly 1 or -1 ([`flips_of`]): a flipped axis turns the column over.
    let by = |v: f64, f: f64| if f == -1.0 { -v } else { v };
    Pose { lin: [by(a, flips.0), by(b, flips.0), by(c, flips.1), by(d, flips.1)], ..*pose }
}

/// The flips of the shape whose own sheet is `sheet` as the page shows them, in a frame whose page pose is `parent`: `None` for a cell that is not a number.
pub(crate) fn page_flips(sheet: &Sheet, parent: PageTurn) -> Option<(f64, f64)> {
    let (fx, fy) = flips_of(sheet)?;
    Some((parent.flips.0 * fx, parent.flips.1 * fy))
}

/// Whether the two sets of ends are the same segment.
pub(crate) fn same_ends(old: &[(f64, f64); 2], new: &[(f64, f64); 2]) -> bool {
    same_point(old[0], new[0]) && same_point(old[1], new[1])
}

/// Whether two cells say the same thing to a save: the same formula, and where there is none the same value; what a calculation made of a
/// formula (its cached value, its error, and the unit the value shows in, which ODF has no place for) is not an edit.
fn cell_same(a: &diacraft_doc::Cell, b: &diacraft_doc::Cell) -> bool {
    use diacraft_doc::FormulaSlot;
    if a.formula != b.formula || a.raw != b.raw || a.extra != b.extra {
        return false;
    }
    match a.formula {
        FormulaSlot::Local(_) | FormulaSlot::Inherit => true,
        FormulaSlot::Absent | FormulaSlot::NoFormula => match (&a.value, &b.value) {
            (Some(x), Some(y)) => x == y || x.number().zip(y.number()).is_some_and(|(p, q)| p == q),
            (None, None) => true,
            _ => false,
        },
    }
}

/// Whether a style cell the shape holds as an inherited one (`F="Inh"`) shows another value in `b` than in `a`: the file's attribute draws that value, so the change is written.
/// A cached value of any other formula is no edit ([`cell_same`]).
fn inherited_style_moved(name: &str, a: &diacraft_doc::Cell, b: &diacraft_doc::Cell) -> bool {
    use diacraft_doc::FormulaSlot;
    if a.formula != FormulaSlot::Inherit || b.formula != FormulaSlot::Inherit || styling::stylemap::static_cell(name).is_none() {
        return false;
    }
    match (&a.value, &b.value) {
        (Some(x), Some(y)) => x != y && x.number().zip(y.number()).is_none_or(|(p, q)| p != q),
        (x, y) => x.is_some() != y.is_some(),
    }
}

/// Whether two maps of cells hold the same cells but for those named in `skip`.
fn cells_same(a: &diacraft_doc::Cells, b: &diacraft_doc::Cells, skip: &[&str], steps: &mut u64) -> bool {
    let kept = |cells: &'_ diacraft_doc::Cells| cells.iter().filter(|(name, _)| !skip.contains(&name.as_str())).count();
    if kept(a) != kept(b) {
        return false;
    }
    a.iter().filter(|(name, _)| !skip.contains(&name.as_str())).all(|(name, cell)| {
        *steps = steps.saturating_add(1);
        b.get(name).is_some_and(|other| cell_same(cell, other) && !inherited_style_moved(name.as_str(), cell, other))
    })
}

/// Whether two sections are the same to a save: their names, places, flags and rows, row by row.
fn section_same(a: &diacraft_doc::Section, b: &diacraft_doc::Section, steps: &mut u64) -> bool {
    a.name == b.name
        && a.ix == b.ix
        && a.del == b.del
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.rows.len() == b.rows.len()
        && cells_same(&a.cells, &b.cells, &[], steps)
        && a.rows.iter().zip(b.rows.iter()).all(|(x, y)| {
            *steps = steps.saturating_add(1);
            x.name == y.name
                && x.ix == y.ix
                && x.local_name == y.local_name
                && x.row_type == y.row_type
                && x.del == y.del
                && x.raw == y.raw
                && x.passthrough == y.passthrough
                && cells_same(&x.cells, &y.cells, &[], steps)
        })
}

/// Whether the formula, the error, the attributes and the content of the pose cells of two sheets are the same, for the cells `of` names: the frame writes the
/// pose cells' **values** (a move, a resize, a turn), and what the frame cannot say, a formula set on a cell whose value stays the same (`shape.pin` sets `LocPinX`
/// to a formula), is carried by DiaCraft's extension. A cell one sheet has and the other lacks is the frame's.
pub(crate) fn pose_extras_same<'a>(a: &Sheet, b: &Sheet, of: impl IntoIterator<Item = &'a &'static str>) -> bool {
    of.into_iter().all(|name| match (a.cells.get(*name), b.cells.get(*name)) {
        (Some(x), Some(y)) => x.formula.text() == y.formula.text() && x.error == y.error && x.raw == y.raw && x.extra == y.extra,
        _ => true,
    })
}

/// Whether the place of the pin in the frame was edited as a constant: a cell of [`PIN_PLACES`] that has no formula in either sheet and holds another number. The frame
/// has nothing to say of it when the shape stands where it stood (the pin compensating), and the value of a pose cell is the frame's to write: it was no edit at all.
/// A place with a formula that changes its value is a calculation the frame follows (a resize), and one whose formula changed is carried
/// by [`pose_extras_same`].
fn pin_place_edited(a: &Sheet, b: &Sheet, name: &str) -> bool {
    let number =
        |s: &Sheet| s.cells.get(name).filter(|c| matches!(c.formula, diacraft_doc::FormulaSlot::Absent)).and_then(|c| c.value.as_ref()?.number());
    matches!((number(a), number(b)), (Some(x), Some(y)) if !same(x, y))
}

/// Whether two sheets are the same to a save but for the values of the pose cells and, when `route` says so, a connector's route (`Geometry` section 0):
/// the links, the cells but [`POSE_CELLS`], the formula and the rest of each pose cell but its value (a connector's end cells are the glue's: the save knows them from
/// the connections), and every section, compared in order. `steps` counts what is compared.
pub(crate) fn sheets_same(a: &Sheet, b: &Sheet, route: bool, steps: &mut u64) -> bool {
    if *a == *b {
        return true;
    }
    let in_route = |s: &diacraft_doc::Section| route && s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION);
    let (ka, kb): (Vec<_>, Vec<_>) = (a.sections.iter().filter(|s| !in_route(s)).collect(), b.sections.iter().filter(|s| !in_route(s)).collect());
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && ka.len() == kb.len()
        && cells_same(&a.cells, &b.cells, &POSE_CELLS, steps)
        && pose_extras_same(a, b, POSE_CELLS.iter().filter(|name| !(route && END_CELLS.contains(name))))
        && !PIN_PLACES.iter().any(|name| pin_place_edited(a, b, name))
        && ka.iter().zip(&kb).all(|(x, y)| section_same(x, y, steps))
}

/// Whether two sheets are the same to a save, every cell compared as [`cell_same`] compares a shape's: the formula, and where there is none the
/// value, so that what a recalculation made of a formula (its cached value) is no edit (the page's and the document's sheets
/// were compared with a strict `==` that a recalculation alone made unequal, and every save was then refused). `steps` counts what is compared. A save of a
/// package compares what the document file carries by [`sheet_delta`](diacraft_sheetxml::sheet_delta); a flat drawing has no such file, and its save
/// compares the document's and the pages' sheets by this.
pub(crate) fn sheet_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    if *a == *b {
        return true;
    }
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.sections.len() == b.sections.len()
        && cells_same(&a.cells, &b.cells, &[], steps)
        && a.sections.iter().zip(&b.sections).all(|(x, y)| section_same(x, y, steps))
}

/// [`sheet_same`], but for the cells named in `skip`, which are compared by the caller.
pub(crate) fn sheet_same_but(a: &Sheet, b: &Sheet, skip: &[&str], steps: &mut u64) -> bool {
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.sections.len() == b.sections.len()
        && cells_same(&a.cells, &b.cells, skip, steps)
        && a.sections.iter().zip(&b.sections).all(|(x, y)| section_same(x, y, steps))
}

/// Whether one cell is the same in two sheets to a save: absent from both, or present in both and [`cell_same`].
pub(crate) fn one_cell_same(a: &Sheet, b: &Sheet, name: &str) -> bool {
    match (a.cells.get(name), b.cells.get(name)) {
        (None, None) => true,
        (Some(x), Some(y)) => cell_same(x, y),
        _ => false,
    }
}

/// Whether the route sections (`Geometry` section 0) of two sheets are the same to a save.
pub(crate) fn route_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    let find = |s: &Sheet| s.sections.iter().find(|x| x.name.as_str() == "Geometry" && x.ix == Some(ROUTE_SECTION)).cloned();
    match (find(a), find(b)) {
        (Some(x), Some(y)) => section_same(&x, &y, steps),
        (None, None) => true,
        _ => false,
    }
}

/// Whether two shapes' foreign data are the same: the same attributes and text, and the same picture **by what it is** (its bytes), not by the name of the
/// place it was read from nor by the media type it was declared under there (a package's manifest says one, a flat drawing's inline picture is told by its
/// bytes). The same picture read from a package part (`Pictures/a.png`) and from a flat drawing's `office:binary-data` is one picture:
/// a drawing saved in the other form is not changed by it.
fn foreign_same(a: Option<&diacraft_doc::ForeignData>, b: Option<&diacraft_doc::ForeignData>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.attrs == b.attrs
                && a.rel_id == b.rel_id
                && a.text == b.text
                && a.passthrough == b.passthrough
                && match (&a.picture, &b.picture) {
                    (None, None) => true,
                    (Some(x), Some(y)) => std::sync::Arc::ptr_eq(x, y) || x.bytes == y.bytes,
                    _ => false,
                }
        }
        _ => false,
    }
}

/// Whether two lists of kept children hold the same nodes in the same order, whatever the number of modelled siblings each is placed after.
///
/// A kept node is placed `after` the shapes before it in its parent, and a reorder or a delete of those shapes (the writer's own earlier save, or
/// the caller's edit) changes that number in the file the next read gives while the node stays where it is in the file. The number says where to
/// put the node back when a writer writes the typed children and the kept ones together; this writer never does, and a kept node's bytes stay in
/// the file's own place, so a different number is no change the save has to make. The nodes themselves are compared whole.
pub(crate) fn passthrough_same(a: &Passthrough, b: &Passthrough) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.node == y.node)
}

/// Whether two kept sets (`Kept`: attributes and children no field reads) are the same to a save: the attributes whole, the children by [`passthrough_same`].
fn kept_same(a: &diacraft_doc::Kept, b: &diacraft_doc::Kept) -> bool {
    a.raw == b.raw && passthrough_same(&a.kept, &b.kept)
}

/// Whether two shapes keep the same `.odg` markup: the attributes and the children no field reads, which the reader put in the `odf` slot of the shape and the writer leaves as the
/// file has them. **Only that part of the slot is compared**: the held values, the style names and the units beside it say nothing the save writes (a model writer reads them), so a
/// slot made or changed for them is no edit. A shape with no slot keeps nothing.
pub(crate) fn shape_kept_same(a: &Shape, b: &Shape) -> bool {
    match (a.ext.get(), b.ext.get()) {
        (None, None) => true,
        (Some(x), Some(y)) => kept_same(&x.odf.kept, &y.odf.kept),
        (Some(only), None) | (None, Some(only)) => only.odf.kept.raw.is_empty() && only.odf.kept.kept.is_empty(),
    }
}

/// [`shape_kept_same`] for pages.
pub(crate) fn page_kept_same(a: &diacraft_doc::Page, b: &diacraft_doc::Page) -> bool {
    match (a.ext.get(), b.ext.get()) {
        (None, None) => true,
        (Some(x), Some(y)) => kept_same(&x.odf.kept, &y.odf.kept),
        (Some(only), None) | (None, Some(only)) => only.odf.kept.raw.is_empty() && only.odf.kept.kept.is_empty(),
    }
}

/// Whether two `User` sections are the same but for the `Value` of the rows named `ODFMod<n>`, whose formula (when they have one) is the same.
fn user_same_but_values(a: &diacraft_doc::Section, b: &diacraft_doc::Section, steps: &mut u64) -> bool {
    a.name == b.name
        && a.ix == b.ix
        && a.del == b.del
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && cells_same(&a.cells, &b.cells, &[], steps)
        && a.rows.len() == b.rows.len()
        && a.rows.iter().zip(b.rows.iter()).all(|(x, y)| {
            *steps = steps.saturating_add(1);
            let modifier = x.name.as_deref().is_some_and(|n| n.starts_with("ODFMod"));
            x.name == y.name
                && x.row_type == y.row_type
                && x.del == y.del
                && if modifier {
                    cells_same(&x.cells, &y.cells, &["Value"], steps)
                        && x.cells.get("Value").map(|c| &c.formula) == y.cells.get("Value").map(|c| &c.formula)
                } else {
                    cells_same(&x.cells, &y.cells, &[], steps)
                }
        })
}

/// **The shadow of an inner shadow in an edit**: ODF has no inner shadow, so the file says hidden while the shape's shadow is inner and on, whether this
/// edit changed the pattern or only made the shadow inner, and the cell is carried. An edit that makes an inner shadow another kind writes the pattern the model has again.
fn inner_shadow_edit(old: &Sheet, new: &Sheet, edit: &mut styling::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    let Some(cell) = new.cells.get("ShdwPattern") else { return };
    let written = edit.changes.iter().position(|(c, _)| *c == "ShdwPattern");
    let value = if styling::fx::inner_shadow(new) {
        // A file that held the inner shadow already says hidden: nothing to write unless the edit writes the cell.
        if !styling::fx::shadow_on(new) || (written.is_none() && styling::fx::inner_shadow(old) && styling::fx::shadow_on(old)) {
            return;
        }
        styling::fx::hidden_shadow()
    } else if styling::fx::inner_shadow(old) && written.is_none() {
        let Some(value) = styling::stylemap::CellVal::of(cell).ok().or_else(|| styling::stylemap::CellVal::cached(cell)) else { return };
        value
    } else {
        return;
    };
    carry(delta, &diacraft_doc::CellName::new("ShdwPattern"), Some(cell));
    match written {
        Some(at) => {
            if let Some((_, said)) = edit.changes.get_mut(at) {
                *said = Some(value);
            }
        }
        None => edit.changes.push(("ShdwPattern", Some(value))),
    }
}

/// What an edit decides about the display forms before the cells are written: whether the shadow is visible in the file, and the gradient the edit makes, changes or takes off.
fn fx_before(old: &Sheet, new: &Sheet, edit: &mut styling::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    inner_shadow_edit(old, new, edit, delta);
    // The shadow is visible in the file when this edit writes the cell that says so as 1 (`stylemap`: the reader gives `ShapeShdwType` 1 only with a visible shadow).
    edit.shadow_visible = Some(edit.changes.iter().any(|(c, v)| *c == "ShdwPattern" && v.as_ref().and_then(|v| v.number) == Some(1.0)));
    // **A gradient of DiaCraft's own the edit makes or changes** is written as a display form: its attributes name a definition made from its stops and its layout, and
    // `FillGradientEnabled` is the attribute's own. The layout, the angle and the stops ride in DiaCraft's data, whole, whether or not they changed in this edit (the reader makes a stand-in
    // of the gradient, which the carried cells take the place of). A hatch of an existing shape is not written as a display form: its marks' colour is the attribute the ground
    // would take, which the file's own fingerprint of the cell would call stale. The cells are compared whatever the box ([`crate::write::styling::fx::fill_of_cells`]); a size change alone
    // renames the definition in [`box_restyle`].
    let (was, is) = (styling::fx::fill_of_cells(old), styling::fx::fill_of_cells(new));
    if matches!(is, Some(styling::fx::Fill::Gradient(_))) && was != is {
        edit.fx = styling::fx::fill_of(new);
    } else if matches!(was, Some(styling::fx::Fill::Gradient(_))) && !matches!(is, Some(styling::fx::Fill::Gradient(_))) {
        // The shape had a gradient written as a display form and has none now: the style says the plain fill the model has (a pattern of 0 is none, any other solid, which is the
        // colour of the marks for a pattern the file cannot say).
        edit.fx_off = Some(if constant_zero(new, "FillPattern") { "none" } else { "solid" });
        // The gradient switch the display form said (and the reader gave back as 1) is the model's alone now, if the model still has a gradient that the markup cannot say.
        if let Some(switch) = new.cells.get("FillGradientEnabled")
            && !constant_zero(new, "FillGradientEnabled")
        {
            carry(delta, &diacraft_doc::CellName::new("FillGradientEnabled"), Some(switch));
        }
    }
}

/// **The definition a resize alone names**: the shape has a linear gradient of DiaCraft's to say, its cells are as they were, and its new box gives another name than its old one.
/// `None` otherwise, and while the cells are still the stand-in of a gradient the file holds: that one is the file's and is kept, and LibreOffice lays it out on the new box as DiaCraft does.
fn box_restyle(old: &Shape, new: &Shape) -> Option<styling::fx::Fill> {
    let is = styling::fx::fill_of(&new.sheet).filter(styling::fx::Fill::is_gradient)?;
    let was = styling::fx::fill_of(&old.sheet)?;
    (was != is && styling::fx::fill_of_cells(&old.sheet) == styling::fx::fill_of_cells(&new.sheet)).then_some(())?;
    let held = new.ext.get().map_or(&[][..], |e| e.odf.held.as_slice());
    let stamp = diacraft_doc::fill_style_stamp(&new.sheet);
    let files_own = diacraft_doc::held_fill_attr(held, "fill-gradient-name").is_some_and(|(value, _)| value.stamp == Some(stamp))
        || diacraft_doc::held_fill_attr(held, "fill").is_some_and(|(value, kind)| kind == "gradient" && value.stamp == Some(stamp));
    (!files_own).then_some(is)
}

/// What follows from the cells the edit wrote, where the markup says another thing than the model's unchanged cell: the ground's transparency, which one attribute says
/// with the marks', and the type of a shadow, which follows its visibility.
fn fx_follow(new: &Sheet, edit: &styling::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    // **The ground's transparency follows the marks' only for a hatch** (one `draw:opacity` says the marks' share, and the reader gives the ground the same share where the fill is a hatch over
    // its ground): an edit that writes the marks' share says it for the ground of such a fill, so a ground whose share is another is carried, and one the model has
    // none of is taken out in DiaCraft's data (a file's own hatch is read so, whatever this edit knows of the fill). For any other fill the reader gives the ground nothing, so a ground the
    // model has is carried whatever its share. (The random looks of `fx_native.rs` found a ground left as the file said it.)
    if let Some((_, written)) = edit.changes.iter().find(|(c, _)| *c == "FillForegndTrans") {
        let share = |c: &diacraft_doc::Cell| c.value.as_ref().and_then(diacraft_doc::Value::number);
        let marks = written.as_ref().and_then(|v| v.number);
        let read_with_marks = matches!(edit.fx, Some(styling::fx::Fill::Hatch(..)));
        match new.cells.get("FillBkgndTrans") {
            Some(ground) if !read_with_marks || marks.is_none() || share(ground).zip(marks).is_none_or(|(g, m)| (g - m).abs() > 1e-9) => {
                carry(delta, &diacraft_doc::CellName::new("FillBkgndTrans"), Some(ground));
            }
            None if marks.is_some() => carry(delta, &diacraft_doc::CellName::new("FillBkgndTrans"), None),
            _ => {}
        }
    }
    // **The type of a shadow follows its visibility**: the reader gives `ShapeShdwType` 1 beside a visible shadow and none beside a hidden one, so an edit that changes the cell that
    // says the shadow is visible changes which of the two the markup says. Where the type is no longer what the markup gives it is carried, and where the markup now gives one the model lacks
    // the type is taken out in DiaCraft's data.
    if edit.changes.iter().any(|(c, _)| *c == "ShdwPattern") {
        let visible = edit.shadow_visible == Some(true);
        match (visible, new.cells.get("ShapeShdwType")) {
            (true, None) => carry(delta, &diacraft_doc::CellName::new("ShapeShdwType"), None),
            (false, Some(cell)) => carry(delta, &diacraft_doc::CellName::new("ShapeShdwType"), Some(cell)),
            _ => {}
        }
    }
}

/// What the stand-in the reader makes of a gradient written as a display form (`fill`) is put over, in DiaCraft's data: the cells of the layout and the angle, taken out when the model has none,
/// and the stops. (The stand-in makes the layout, and the angle of a linear gradient: those are taken out when the model has none; `RotateGradientWithShape` is carried when the
/// model has it and is no removal otherwise.)
fn fx_over_stand_in(new: &Sheet, fill: styling::fx::Fill, delta: &mut Tier2Delta) {
    let linear = matches!(fill, styling::fx::Fill::Gradient(key) if key.dir == 0);
    for name in ["FillGradientDir", "FillGradientAngle", "RotateGradientWithShape"] {
        if name == "FillGradientDir" || (name == "FillGradientAngle" && linear) || new.cells.contains_key(name) {
            carry(delta, &diacraft_doc::CellName::new(name), new.cells.get(name));
        }
    }
    if let Some(stops) = new.sections.iter().find(|s| s.name.as_str() == "FillGradient" && s.ix.is_none())
        && !delta.sections.iter().any(|s| s.name.as_str() == "FillGradient" && s.ix.is_none())
    {
        delta.sections.push(std::sync::Arc::clone(stops));
    }
}

/// What differs between two sheets of one shape, but for the pose cells and, when `route` says so, a connector's route: the style cells that
/// changed ([`crate::write::styling::stylemap`]), or why the change is not one the writer writes. Sections are compared whole, row by row, and any that
/// differs is refused here; cells directly under the sheet are told apart one by one.
pub(crate) fn sheet_change(old: &Sheet, new_sheet: &std::sync::Arc<Sheet>, route: bool, steps: &mut u64) -> SheetChange {
    use crate::write::styling::stylemap::StyleEdit;
    let new: &Sheet = new_sheet;
    let Some(modifiers) = sheet_compare::handle_drags(old, new, route, steps) else { return SheetChange::Same };
    let parent = match sheet_compare::linked_parent(old, new) {
        Ok(parent) => parent,
        Err(words) => return SheetChange::Refuse(words),
    };
    if old.raw != new.raw || old.passthrough != new.passthrough {
        return SheetChange::Refuse("a change of an attribute or an element the model keeps without a cell");
    }
    let (ka, kb) = (sheet_compare::kept_sections(old, route), sheet_compare::kept_sections(new, route));
    let mut delta = Tier2Delta::default();
    sheet_compare::carried_sections(&ka, &kb, &mut delta, steps);
    sheet_compare::title_and_description(&ka, &kb, &mut delta, steps);
    sheet_compare::text_rows(&ka, &kb, new, &mut delta, steps);
    sheet_compare::control_sections(&ka, &kb, &modifiers, &mut delta, steps);
    let outline = sheet_compare::outline_changed(&ka, &kb, steps);
    let mut edit = StyleEdit::default();
    sheet_compare::cell_changes(old, new, &mut edit, &mut delta, steps);
    sheet_compare::margins(new, &mut edit, &mut delta);
    fx_before(old, new, &mut edit, &mut delta);
    sheet_compare::carry_unwritten(new, &mut edit, &mut delta);
    fx_follow(new, &edit, &mut delta);
    if let Some(fill) = edit.fx {
        fx_over_stand_in(new, fill, &mut delta);
    }
    delta.inherited_written = sheet_compare::inherited_written(new, &edit);
    let geo = (outline || !modifiers.is_empty()).then(|| GeoEdit { sheet: std::sync::Arc::clone(new_sheet), outline, modifiers });
    if !delta.sections.is_empty() && !sheet_compare::sections_distinct(new) {
        return SheetChange::Refuse("a sheet that holds two sections of one name (the file carries a section by its name)");
    }
    edit.parent = parent;
    if edit.is_empty() && geo.is_none() && delta.is_empty() {
        SheetChange::Same
    } else {
        SheetChange::Edit { style: (!edit.is_empty()).then_some(edit), geo, delta: (!delta.is_empty()).then_some(delta) }
    }
}

/// Whether the cell `name` of the sheet holds the constant 0.
fn constant_zero(sheet: &Sheet, name: &str) -> bool {
    sheet.cell(name).is_some_and(|c| {
        matches!(c.formula, diacraft_doc::FormulaSlot::Absent) && c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)
    })
}

/// A cell that only the extension carries: its value in the model, or its name as gone.
pub(crate) fn carry(delta: &mut Tier2Delta, name: &diacraft_doc::CellName, now: Option<&diacraft_doc::Cell>) {
    match now {
        Some(cell) => {
            delta.cells.insert(name.clone(), cell.clone());
        }
        None => delta.removed_cells.push(name.as_str().to_owned()),
    }
}

/// The sections of `a` (the baseline's) and `b` (the model's) that differ, by their keys: those of `b` that are new or differ are carried, those of `a` that `b`
/// lacks are gone.
///
/// The work is linear in the sections of the two: those of `a` are indexed by their keys once, those of `b` are looked up in the
/// index, and the keys of `b` are kept in a set that the removals are looked up in, so that no section is searched for among the others; and every turn of
/// every loop is charged to `steps`, the save's own count.
/// **Whether the text's rows of `sheet` ride whole in DiaCraft's data**: one of its `Character` or `Paragraph` sections holds a formula, which no run's or paragraph's style can
/// say. The retext then writes the values ([`crate::write::paragraphs::runs::Rows::of_values`]), and a row that no character uses is no loss.
pub(crate) fn text_rows_ride(sheet: &Sheet, steps: &mut u64) -> bool {
    sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Character" | "Paragraph")).any(|s| holds_a_formula(s, steps))
}

/// Whether a cell of `section`, its own or a row's, holds a formula of its own or one it inherits. A step for each row.
fn holds_a_formula(section: &diacraft_doc::Section, steps: &mut u64) -> bool {
    let formula = |c: &diacraft_doc::Cell| matches!(c.formula, diacraft_doc::FormulaSlot::Local(_) | diacraft_doc::FormulaSlot::Inherit);
    *steps = steps.saturating_add(section.rows.len() as u64);
    section.cells.values().any(formula) || section.rows.iter().any(|r| r.cells.values().any(formula))
}

/// **The `Geometry` sections of a shape of the file whose outline the file's path does not give back** (`geometry::file_outline`): carried by DiaCraft's data on the shape's style, as
/// a section of another name is ([`section_delta_into`]), so that a flag or a coordinate a formula gives comes back with its formula.
pub(crate) fn geometry_into_delta(old: &Sheet, new: &Sheet, delta: &mut Tier2Delta, steps: &mut u64) {
    let of =
        |s: &Sheet| -> Vec<std::sync::Arc<diacraft_doc::Section>> { s.sections.iter().filter(|x| x.name.as_str() == "Geometry").cloned().collect() };
    section_delta_into(&of(old), &of(new), delta, steps);
}

fn section_delta_into(
    a: &[std::sync::Arc<diacraft_doc::Section>],
    b: &[std::sync::Arc<diacraft_doc::Section>],
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    use std::collections::{BTreeMap, BTreeSet};
    type Key<'a> = (&'a str, Option<u32>);
    // The first of a key is the one a search for the key finds.
    let mut held: BTreeMap<Key<'_>, &std::sync::Arc<diacraft_doc::Section>> = BTreeMap::new();
    for s in a {
        *steps = steps.saturating_add(1);
        held.entry((s.name.as_str(), s.ix)).or_insert(s);
    }
    let mut kept: BTreeSet<Key<'_>> = BTreeSet::new();
    for s in b {
        *steps = steps.saturating_add(1);
        kept.insert((s.name.as_str(), s.ix));
        match held.get(&(s.name.as_str(), s.ix)) {
            Some(o) if std::sync::Arc::ptr_eq(o, s) || section_same(o, s, steps) => {}
            _ => delta.sections.push(std::sync::Arc::clone(s)),
        }
    }
    for s in a {
        *steps = steps.saturating_add(1);
        if !kept.contains(&(s.name.as_str(), s.ix)) {
            delta.removed_sections.push(diacraft_doc::SectionKey { name: s.name.clone(), ix: s.ix });
        }
    }
}

/// Sets `StyleEdit::fill_kind` for an edit that sets a fill colour or turns a gradient off and says nothing of `FillPattern`: `solid` when the model's fill
/// pattern is 1, so that a style that states no fill mode, or a gradient, a hatch or a bitmap, is drawn with the colour set. `new` is the shape's sheet and
/// `resolved` is asked for the value of a fill cell (`FillPattern`, `FillGradientEnabled`) that the sheet holds none of, and gives what the shape's styles give
/// it, so a pattern and a gradient the shape inherits are found as its own are. Nothing is stated when the model still holds a gradient (the colour is then not
/// the fill), and for any other pattern: 0 is a fill the file already states (`none`, and a bitmap or a hatch that is not solid, which the reader reads as 0), and
/// it is the file's to keep as it is, since the edit does not change the pattern.
pub(crate) fn decide_fill(edit: &mut styling::stylemap::StyleEdit, new: &Sheet, mut resolved: impl FnMut(&str) -> Option<f64>) {
    let set = |name: &str| edit.changes.iter().any(|(c, v)| *c == name && v.is_some());
    let gradient_off = edit.changes.iter().any(|(c, v)| *c == "FillGradientEnabled" && v.as_ref().is_some_and(|v| v.number == Some(0.0)));
    if edit.changes.iter().any(|(c, _)| *c == "FillPattern") || !(set("FillForegnd") || gradient_off) {
        return;
    }
    let mut held = |name: &str| new.cell(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).or_else(|| resolved(name));
    if held("FillGradientEnabled").is_some_and(|n| n != 0.0) {
        return;
    }
    edit.fill_kind = (held("FillPattern") == Some(1.0)).then_some("solid");
}

/// Sets `StyleEdit::line` for an edit that changes a line-end cell, the line's weight, its pattern or its cap: the numbers of the six cells a line end's attributes and a dash's form are
/// worked out from, each the new sheet's own or, where it holds none, what `resolved` says its line style gives it (`None`: nothing does, and the number is left out).
pub(crate) fn decide_line_end(edit: &mut styling::stylemap::StyleEdit, new: &Sheet, mut resolved: impl FnMut(&str) -> Option<f64>) {
    use crate::write::styling::stylemap::{ARROW_CELLS, LINE_END_CELLS};
    // A line end's cells, or the line's weight, which the width of a marker of DiaCraft's own is worked out from (the row); the line's pattern or its cap, which the form of its dash follows
    // (a flat cap draws the form).
    if !edit.changes.iter().any(|(c, _)| ARROW_CELLS.contains(c) || matches!(*c, "LineWeight" | "LinePattern" | "LineCap")) {
        return;
    }
    edit.line.clear();
    edit.diamonds.clear();
    for name in LINE_END_CELLS {
        let own = new.cell(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        if let Some(n) = own.or_else(|| resolved(name)) {
            edit.line.push((name, n));
        }
        // DiaCraft's filled diamond is a custom end (254) that names the master of that name: it has a marker of its own.
        if new.cell(name).is_some_and(|c| crate::ext::fingerprint::is_filled_diamond(name, c)) {
            edit.diamonds.push(name);
        }
    }
}

/// Whether the `Character` and `Paragraph` sections of two sheets are the same to a save: the same sections, row by row (the retext compares them by what the
/// text uses of them).
fn text_rows_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    let pick = |s: &Sheet| -> Vec<std::sync::Arc<diacraft_doc::Section>> {
        s.sections.iter().filter(|x| matches!(x.name.as_str(), "Character" | "Paragraph")).cloned().collect()
    };
    let (x, y) = (pick(a), pick(b));
    x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| std::sync::Arc::ptr_eq(p, q) || section_same(p, q, steps))
}

/// What differs between two shapes besides their pose and route (see [`sheet_change`]): a restyle, a retext, nothing, or a refusal in words.
pub(crate) fn shape_change(
    old: &Shape,
    new: &Shape,
    route: bool,
    palette: &dyn Fn(i64) -> Option<String>,
    steps: &mut u64,
    room: &mut u64,
) -> ShapeChange {
    *steps = steps.saturating_add(1);
    // A text is compared when its characters or markers differ, or a row of the runs or paragraphs does (the rows are compared by their cells there).
    let rows_differ = !text_rows_same(&old.sheet, &new.sheet, steps);
    let text = if crate::ext::text_same(old.text.as_ref(), new.text.as_ref()) && !rows_differ {
        None
    } else if !old.children.is_empty() || !new.children.is_empty() {
        // **A group's own text is its face's**: a `draw:g` holds no paragraph, and the save writes the face again with the words
        // (`compare::face_edit`), so no element of the group is retexted. Its rows are the group's (its entry carries them, the face writes what they say).
        None
    } else if old.kind == ShapeType::Foreign || new.kind == ShapeType::Foreign {
        // A picture or an object frame: the reader reads no text from it (its picture is the frame's), and no spec says where in the file the text of a
        // graphic frame goes, so a text set on one is refused, in words, and not written where it would read back as none (class F3).
        return ShapeChange::Refuse(WORDS_FRAME_TEXT);
    } else {
        match paragraphs::text::text_edit(old, new, palette, steps, room) {
            Ok(edit) => edit,
            Err(words) if words == paragraphs::text::MEMORY_WORDS => return ShapeChange::Memory,
            Err(words) => return ShapeChange::Refuse(words),
        }
    };
    // The names and the links to a master are carried by the extension; everything else the shape holds is the writer's to write or to refuse.
    let fields = old.name != new.name || old.name_u != new.name_u || old.master != new.master || old.master_shape != new.master_shape;
    let plain = old.kind == new.kind
        && old.del == new.del
        && old.data1 == new.data1
        && old.data2 == new.data2
        && old.data3 == new.data3
        && foreign_same(old.foreign.as_deref(), new.foreign.as_deref())
        && old.raw == new.raw
        && passthrough_same(&old.passthrough, &new.passthrough)
        && shape_kept_same(old, new);
    if !plain {
        return ShapeChange::Refuse(refusal(Family::Style));
    }
    let (mut style, geo, mut delta) = match sheet_change(&old.sheet, &new.sheet, route, steps) {
        SheetChange::Same => (None, None, None),
        SheetChange::Edit { style, geo, delta } => (style, geo, delta),
        SheetChange::Refuse(words) => return ShapeChange::Refuse(words),
    };
    // A resize is a change of the pose, which `sheet_change` leaves to the frame; the gradient's definition follows the box.
    if new.children.is_empty()
        && style.as_ref().is_none_or(|edit| edit.fx.is_none() && edit.fx_off.is_none())
        && let Some(fill) = box_restyle(old, new)
    {
        style.get_or_insert_with(Default::default).fx = Some(fill);
        fx_over_stand_in(&new.sheet, fill, delta.get_or_insert_with(Tier2Delta::default));
    }
    if fields {
        delta.get_or_insert_with(Tier2Delta::default).fields = true;
    }
    // A group's own rows are DiaCraft's document file's, and the elements of its members are theirs: no element of a group is written from its rows.
    let alt = if new.children.is_empty() { splice::shapes::alt::edit_of(&old.sheet, &new.sheet) } else { None };
    if style.is_none() && text.is_none() && geo.is_none() && delta.is_none() && alt.is_none() {
        ShapeChange::Same
    } else {
        ShapeChange::Edit { style, text, geo, delta, alt }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/own/section_agrees.rs"]
mod section_agrees;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/own/stamp_agrees.rs"]
mod stamp_agrees;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/own/tests.rs"]
mod tests;
