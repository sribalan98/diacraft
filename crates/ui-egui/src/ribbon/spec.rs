//! What the ribbon holds: tabs, their groups in order, and each group's controls, as tables.
//!
//! A control's `id` is the name the map gives it.
//! Its caption is a label the map confirms ([`Ctl::l`]) or, where the map has none, a caption of DiaCraft's own written out by hand until a
//! source confirms one ([`Ctl::g`], listed by `unconfirmed_captions`): the map says not to derive a label from an id. A control works only
//! when it names a [`Ctl::command`] that exists; every other control is drawn disabled. Sizes are the layout's own choice, since the map gives
//! order and names and not sizes: a [`Slot::Big`] is a large button, a [`Slot::Stack`] a column of up to three small
//! ones with their labels, a [`Slot::Rows`] rows of small icon buttons (Font, Paragraph), and a [`Slot::Gallery`] a wide strip of tiles.

mod ctl;
mod group;

pub use ctl::Ctl;
pub use group::Group;

use ctl::REROUTE_ITEMS;
pub(crate) use ctl::{MINI_BRING_TO_FRONT, MINI_SEND_TO_BACK, MINI_STYLES};

use diacraft_i18n::{n_, nc_};

use super::arrow_pairs::{ITEMS as ARROW_PAIRS, ROWS as ARROW_PAIR_ROWS};
use super::line_ends::NAMES;
use super::line_styles::{BEGIN_MARKER_ITEMS, DASH_STYLE_ITEMS, END_MARKER_ITEMS};
use crate::window::i18n::{RIBBON, RIBBON_TAB, ribbon_label_in};
use crate::window::icons::{Badge, Base, Icon};

/// A transparency item of the Fill or the Line menu: `format.shape` with the key and the percent. **Ids of items under a map id are ours**, as are their captions (the map lists the
/// galleries and not what is in them).
macro_rules! transparency {
    ($id:literal, $label:expr, $key:literal, $percent:literal) => {
        c($id, i(Base::Bucket)).g($label).cmd_with("format.shape", concat!("{\"", $key, "\":", $percent, "}"))
    };
}
/// A pattern item of the Fill menu: `format.shape` with the `FillPattern` number. The ground is what the shape has.
macro_rules! pattern {
    ($id:literal, $label:expr, $n:literal) => {
        c($id, i(Base::Bucket)).g($label).cmd_with("format.shape", concat!("{\"fill_pattern\":", $n, "}"))
    };
}
/// A "No ..." item of an Effects sub-menu: its command with `none`.
macro_rules! effect_none {
    ($id:literal, $label:expr, $command:literal, $args:literal) => {
        c($id, i(Base::Shadow)).l($label).cmd_with($command, $args)
    };
}
/// An Effects shadow preset: `format.shadow` with its word (`shape.shadow`). The gallery is `named` only; words ours.
macro_rules! shadow {
    ($id:literal, $label:expr, $word:literal) => {
        c($id, i(Base::Shadow)).g($label).cmd_with("format.shadow", concat!("{\"preset\":\"", $word, "\"}"))
    };
}
/// A weight item: `format.shape` with the weight in points. **Ids of items under a map id are ours**, as are their captions (the map lists the
/// galleries and not what is in them).
macro_rules! weight {
    ($id:literal, $label:expr, $points:literal) => {
        c($id, i(Base::PenLine)).g($label).cmd_with("format.shape", concat!("{\"weight\":", $points, "}")).sample(Sample::Weight($points))
    };
}

/// A dash item: `format.shape` with the line pattern number (lists the 22 patterns after the solid line).
macro_rules! dash {
    ($id:literal, $label:expr, $n:literal) => {
        c($id, i(Base::PenLine)).g($label).cmd_with("format.shape", concat!("{\"pattern\":", $n, "}")).sample(Sample::Dash($n))
    };
}

/// A line end item, for the begin or the end of a line: the number, with the caption and the picture `line_ends.rs` holds.
macro_rules! line_end {
    ($n:literal, begin) => {
        c(concat!("BeginArrow", $n), i(Base::PenLine))
            .g(NAMES[$n])
            .cmd_with("format.shape", concat!("{\"begin_arrow\":", $n, "}"))
            .sample(Sample::Arrow { number: $n, begin: true })
    };
    ($n:literal, end) => {
        c(concat!("EndArrow", $n), i(Base::PenLine))
            .g(NAMES[$n])
            .cmd_with("format.shape", concat!("{\"end_arrow\":", $n, "}"))
            .sample(Sample::Arrow { number: $n, begin: false })
    };
}
/// The rows of the menu of a part of a cross-functional flowchart that has one of its own, a lane or a phase: the rows of [`CANVAS_MENU`] (but Connection Points) and the Swimlane submenu
/// with `$insert` and its dividers after the clipboard rows.
macro_rules! swimlane_part_menu {
    ($($insert:expr),*) => {
        &[
            CANVAS_CUT,
            CANVAS_COPY,
            c("CanvasCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
            c("CanvasCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
            CANVAS_PASTE,
            c("CanvasDuplicate", i(Base::Pages)).g(n_!("Duplicate")).cmd("clipboard.duplicate"),
            $($insert,)*
            c("CanvasGroupMenu", i(Base::Group)).l(n_!("Group")).menu(GROUP_ITEMS),
            c("CanvasSwimlane", i(Base::Table)).g(n_!("Swimlane")).cmd("window.swimlaneDo").menu(SWIMLANE_MENU_ITEMS),
            c("CanvasContainer", i(Base::Container)).l(n_!("Container")).cmd("window.containerDo").menu(CONTAINER_MENU_ITEMS),
            c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
            c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
            c("CanvasEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
            c("CanvasData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS),
            c("CanvasFormatShape", i(Base::Swatches)).g(n_!("Format Shape")).cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
            c("CanvasAltText", i(Base::Eye)).g(n_!("Edit Alt Text...")).cmd("window.altText"),
        ]
    };
}
const PLUS: Badge = Badge::Plus;
const NONE: &[Ctl] = &[];

/// The captions of the three copies for other programs: the labels of the engine's commands (`diacraft_engine::cmd::COPY_DRAWIO_LABEL` and the two beside it, which a test
/// holds equal to these), written here so that the list of translated words has them.
// i18n: draw.io is the name of another program and stays as it is.
const COPY_DRAWIO: &str = n_!("Copy as draw.io Diagram");

// i18n: Excalidraw is the name of another program and stays as it is.
const COPY_EXCALIDRAW: &str = n_!("Copy as Excalidraw");

// i18n: Excalidraw is the name of another program and stays as it is.
const COPY_PAGE_EXCALIDRAW: &str = n_!("Copy Page as Excalidraw");

// ---------------------------------------------------------------------------------------------------- Home

const PASTE_ITEMS: &[Ctl] = &[
    c("Paste", i(Base::Clipboard)).k("P").g(n_!("Paste")).cmd("clipboard.paste"),
    // Paste Special... with the ellipsis the spec gives: the dialog of `paste_special.rs`.
    c("PasteSpecialDialog", i(Base::Clipboard)).k("S").l(n_!("Paste Special...")).cmd("window.pasteSpecial"),
    // Paste as Hyperlink, the label the spec gives: a link to the address the clipboard's text is, or to the drawing copied shapes came from.
    c("PasteAsHyperlink", i(Base::Link)).k("H").l(n_!("Paste as Hyperlink")).cmd("window.pasteAsHyperlink"),
    // The row reads Duplicate, as the spec has it; the id and the KeyTip are the control list's.
    c("PasteDuplicate", i(Base::Pages)).k("L").l(n_!("Duplicate")).cmd("clipboard.duplicate"),
];
/// The items of Change Case: the dialog's Case box, one at a time. **Their parameters are `text.format`'s.** The
/// captions are the four the spec gives; the Text dialog's Case box keeps its own words.
const CASE_ITEMS: &[Ctl] = &[
    // i18n: Change Case: the letters as they were typed.
    c("TextNormalCase", i(Base::CaseAa)).k("N").l(n_!("Normal")).cmd_with("format.text", r#"{"case":"normal"}"#).mark(Mark::Case("normal")),
    c("TextAllCaps", i(Base::CaseAa)).k("A").l(n_!("All Caps")).cmd_with("format.text", r#"{"case":"all_caps"}"#).mark(Mark::Case("all_caps")),
    c("TextInitialCaps", i(Base::CaseAa))
        .k("E")
        .l(n_!("Capitalize Each Word"))
        .cmd_with("format.text", r#"{"case":"initial_caps","label":"Capitalize Each Word"}"#)
        .mark(Mark::Case("initial_caps")),
    c("TextSmallCaps", i(Base::CaseAa))
        .k("S")
        .l(n_!("Small Caps"))
        .cmd_with("format.text", r#"{"case":"small_caps"}"#)
        .mark(Mark::Case("small_caps")),
];
/// The items of the Bullets menu: None and the seven marks of `Bullet`'s table. **The ids and the captions are ours**: the map names the button
/// and no style (the glyphs of the styles are not described).
const BULLET_ITEMS: &[Ctl] = &[
    c("BulletNone", i(Base::Bullets))
        // i18n: The first row of the Bullets menu: the paragraphs have no bullet.
        .g(nc_!("ribbon.bullet", "None"))
        .of("ribbon.bullet")
        .cmd_with("format.text", r#"{"bullet":0}"#)
        .mark(Mark::Bullet(0)),
    c("BulletRound", i(Base::Bullets)).g(n_!("Round Bullet")).cmd_with("format.text", r#"{"bullet":1}"#).mark(Mark::Bullet(1)),
    c("BulletCircle", i(Base::Bullets)).g(n_!("Circle")).cmd_with("format.text", r#"{"bullet":2}"#).mark(Mark::Bullet(2)),
    c("BulletSquare", i(Base::Bullets)).g(n_!("Square")).cmd_with("format.text", r#"{"bullet":3}"#).mark(Mark::Bullet(3)),
    c("BulletHollowSquare", i(Base::Bullets)).g(n_!("Hollow Square")).cmd_with("format.text", r#"{"bullet":4}"#).mark(Mark::Bullet(4)),
    c("BulletDiamond", i(Base::Bullets)).g(n_!("Diamond")).cmd_with("format.text", r#"{"bullet":5}"#).mark(Mark::Bullet(5)),
    // i18n: A bullet in the shape of an arrowhead.
    c("BulletArrow", i(Base::Bullets)).g(n_!("Arrow")).cmd_with("format.text", r#"{"bullet":6}"#).mark(Mark::Bullet(6)),
    c("BulletCheck", i(Base::Bullets)).g(n_!("Check Mark")).cmd_with("format.text", r#"{"bullet":7}"#).mark(Mark::Bullet(7)),
];
const DRAWING_TOOLS: &[Ctl] = &[
    c("RectangleTool", i(Base::Rect)).k("R").l(n_!("Rectangle")).cmd("tool.rectangle"),
    c("EllipseTool", i(Base::Ellipse)).k("E").l(n_!("Ellipse")).cmd("tool.ellipse"),
    // i18n: The drawing tool that draws a straight line.
    c("LineTool", i(Base::Line)).k("L").l(nc_!("ribbon.tool", "Line")).of("ribbon.tool").cmd("tool.line"),
    c("FreeformTool", i(Base::Freeform)).k("F").l(n_!("Freeform")).cmd("tool.freeform"),
    c("ArcTool", i(Base::Arc)).k("A").l(n_!("Arc")).cmd("tool.arc"),
    c("PencilTool", i(Base::Pencil)).k("P").l(n_!("Pencil")).cmd("tool.pencil"),
];
/// Allow Themes is a check item (`format.allowThemes`: ticked while no shape selected holds a theme lock, a press sends the other state). Remove Theme (`format.removeTheme`) takes the theme
/// off the shapes selected, and is greyed where none of them has one it can lose.
const STYLES_ITEMS: &[Ctl] = &[
    c("AllowThemes", i(Base::Palette)).k("A").l(n_!("Allow Themes")).check().cmd("format.allowThemes"),
    c("RemoveTheme", i(Base::Palette).with(Badge::Cross)).k("M").l(n_!("Remove Theme")).cmd("format.removeTheme"),
];
const FILL_TRANSPARENCY_ITEMS: &[Ctl] = &[
    transparency!("FillTransparency0", n_!("0% (opaque)"), "fill_transparency", 0),
    transparency!("FillTransparency25", n_!("25%"), "fill_transparency", 25),
    transparency!("FillTransparency50", n_!("50%"), "fill_transparency", 50),
    transparency!("FillTransparency75", n_!("75%"), "fill_transparency", 75),
    transparency!("FillTransparency100", n_!("100% (clear)"), "fill_transparency", 100),
    c("FillTransparencyMore", i(Base::Bucket)).k("M").g(n_!("More Transparency Options...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
const LINE_TRANSPARENCY_ITEMS: &[Ctl] = &[
    transparency!("LineTransparency0", n_!("0% (opaque)"), "line_transparency", 0),
    transparency!("LineTransparency25", n_!("25%"), "line_transparency", 25),
    transparency!("LineTransparency50", n_!("50%"), "line_transparency", 50),
    transparency!("LineTransparency75", n_!("75%"), "line_transparency", 75),
    transparency!("LineTransparency100", n_!("100% (clear)"), "line_transparency", 100),
    c("LineTransparencyMore", i(Base::PenLine)).k("M").g(n_!("More Transparency Options...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
/// A gradient preset of the Fill menu: `format.gradient` for the shapes selected, with the colour they have and a lighter one (the engine's start). The pane's Gradient fill holds the stops.
const GRADIENT_ITEMS: &[Ctl] = &[
    c("FillGradientDown", i(Base::Bucket)).g(n_!("Linear, Top to Bottom")).cmd_with("format.gradient", r#"{"kind":"linear","angle":90}"#),
    c("FillGradientUp", i(Base::Bucket)).g(n_!("Linear, Bottom to Top")).cmd_with("format.gradient", r#"{"kind":"linear","angle":270}"#),
    c("FillGradientRight", i(Base::Bucket)).g(n_!("Linear, Left to Right")).cmd_with("format.gradient", r#"{"kind":"linear","angle":0}"#),
    c("FillGradientLeft", i(Base::Bucket)).g(n_!("Linear, Right to Left")).cmd_with("format.gradient", r#"{"kind":"linear","angle":180}"#),
    c("FillGradientRadial", i(Base::Bucket)).g(n_!("Radial, from the Center")).cmd_with("format.gradient", r#"{"kind":"radial","origin":"center"}"#),
    c("FillGradientRectangular", i(Base::Bucket))
        .g(n_!("Rectangular, from the Center"))
        .cmd_with("format.gradient", r#"{"kind":"rectangular","origin":"center"}"#),
    c("FillGradientMore", i(Base::Bucket)).k("M").g(n_!("More Gradients...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
const PATTERN_ITEMS: &[Ctl] = &[
    // i18n: A fill of one colour, with no pattern.
    pattern!("FillPatternSolid", nc_!("ribbon.fill", "Solid"), 1).of("ribbon.fill"),
    pattern!("FillPattern2", n_!("Diagonal lines, rising"), 2),
    // i18n: A fill pattern of lines that cross, upright and level.
    pattern!("FillPattern3", nc_!("ribbon.fill", "Grid"), 3).of("ribbon.fill"),
    pattern!("FillPattern4", n_!("Diagonal lattice"), 4),
    pattern!("FillPattern5", n_!("Diagonal lines, falling"), 5),
    pattern!("FillPattern6", n_!("Horizontal lines"), 6),
    pattern!("FillPattern7", n_!("Vertical lines"), 7),
    pattern!("FillPattern8", n_!("Dense speckle"), 8),
    pattern!("FillPattern9", n_!("Speckle"), 9),
    pattern!("FillPattern10", n_!("Medium speckle"), 10),
    pattern!("FillPattern11", n_!("Light speckle"), 11),
    pattern!("FillPattern12", n_!("Sparse dots"), 12),
    pattern!("FillPattern13", n_!("Heavy horizontal bars"), 13),
    pattern!("FillPattern14", n_!("Heavy vertical bars"), 14),
    pattern!("FillPattern15", n_!("Heavy diagonals, falling"), 15),
    pattern!("FillPattern16", n_!("Heavy diagonals, rising"), 16),
    pattern!("FillPattern17", n_!("Small checks"), 17),
    pattern!("FillPattern18", n_!("Dense lattice"), 18),
    pattern!("FillPattern19", n_!("Thin horizontal lines"), 19),
    pattern!("FillPattern20", n_!("Thin vertical lines"), 20),
    pattern!("FillPattern21", n_!("Thin diagonals, falling"), 21),
    pattern!("FillPattern22", n_!("Thin diagonals, rising"), 22),
    pattern!("FillPattern23", n_!("Fine grid"), 23),
    pattern!("FillPattern24", n_!("Fine lattice"), 24),
];
const FILL_ITEMS: &[Ctl] = &[
    c("FillGradientMenu", i(Base::Bucket)).k("G").g(n_!("Gradient")).menu(GRADIENT_ITEMS),
    c("FillPatternMenu", i(Base::Bucket)).k("P").g(n_!("Pattern")).menu(PATTERN_ITEMS),
    c("FillTransparencyMenu", i(Base::Bucket)).k("T").g(n_!("Transparency")).menu(FILL_TRANSPARENCY_ITEMS),
    c("FillDialog", i(Base::Bucket)).k("F").l(n_!("Fill Options...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
/// Shadow keeps DiaCraft's own presets until the reference's 24 tiles are measured; the nine offset ones stand under Outer, and Inner and Perspective are empty.
const SHADOW_ITEMS: &[Ctl] = &[
    shadow!("ShadowNone", n_!("No Shadow"), "none"),
    heading("ShadowOuterGroup", n_!("Outer")),
    shadow!("ShadowBottomRight", n_!("Offset Bottom Right"), "bottom_right"),
    shadow!("ShadowBottom", n_!("Offset Bottom"), "bottom"),
    shadow!("ShadowBottomLeft", n_!("Offset Bottom Left"), "bottom_left"),
    shadow!("ShadowRight", n_!("Offset Right"), "right"),
    shadow!("ShadowCenter", n_!("Centered"), "center"),
    shadow!("ShadowLeft", n_!("Offset Left"), "left"),
    shadow!("ShadowTopRight", n_!("Offset Top Right"), "top_right"),
    shadow!("ShadowTop", n_!("Offset Top"), "top"),
    shadow!("ShadowTopLeft", n_!("Offset Top Left"), "top_left"),
    heading("ShadowInnerGroup", n_!("Inner")),
    heading("ShadowPerspectiveGroup", n_!("Perspective")),
    c("ShadowOptionsDialog", i(Base::Shadow))
        .k("S")
        .l(n_!("Shadow Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Shadow"}"#),
];

// The other five galleries show their "No ..." item, their group names with nothing under them until the reference's tiles are measured, and an options item that opens
// the gallery's section of the Format Shape pane.
const REFLECTION_ITEMS: &[Ctl] = &[
    effect_none!("ReflectionNone", n_!("No Reflection"), "format.reflection", r#"{"preset":"none"}"#),
    heading("ReflectionVariationsGroup", n_!("Reflection Variations")),
    c("ReflectionsMoreOptions", i(Base::Shadow))
        .k("R")
        .l(n_!("Reflection Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Reflection"}"#),
];
const GLOW_ITEMS: &[Ctl] = &[
    effect_none!("GlowNone", n_!("No Glow"), "format.glow", r#"{"preset":"none"}"#),
    heading("GlowVariationsGroup", n_!("Glow Variations")),
    c("GlowsMoreOptions", i(Base::Shadow)).k("G").l(n_!("Glow Options...")).cmd_with("format.options", r#"{"tab":"Effects","section":"Glow"}"#),
];
const SOFT_EDGE_ITEMS: &[Ctl] = &[
    effect_none!("SoftEdgesNone", n_!("No Soft Edges"), "format.softEdges", r#"{"preset":"none"}"#),
    heading("SoftEdgeVariationsGroup", n_!("Soft Edge Variations")),
    c("SoftEdgesMoreOptions", i(Base::Shadow))
        .k("S")
        .l(n_!("Soft Edges Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Soft Edges"}"#),
];
/// A bevel has no preset word: No Bevel is no top and no bottom bevel.
const BEVEL_ITEMS: &[Ctl] = &[
    effect_none!("BevelNone", n_!("No Bevel"), "format.bevel", r#"{"top":"none","bottom":"none"}"#),
    c("_3DBevelOptionsDialog", i(Base::Shadow))
        .k("O")
        .l(n_!("3-D Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"3-D Format"}"#),
];
const ROTATION_3D_ITEMS: &[Ctl] = &[
    effect_none!("RotationNone", n_!("No Rotation"), "format.rotation3d", r#"{"preset":"none"}"#),
    heading("RotationParallelGroup", n_!("Parallel")),
    heading("RotationPerspectiveGroup", n_!("Perspective")),
    heading("RotationObliqueGroup", n_!("Oblique")),
    c("_3DRotationOptionsDialog", i(Base::Shadow))
        .k("R")
        .l(n_!("3-D Rotation Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"3-D Rotation"}"#),
];
const WEIGHT_ITEMS: &[Ctl] = &[
    weight!("LineWeight025", n_!("1/4 pt"), 0.25),
    weight!("LineWeight050", n_!("1/2 pt"), 0.5),
    weight!("LineWeight075", n_!("3/4 pt"), 0.75),
    weight!("LineWeight100", n_!("1 pt"), 1.0),
    weight!("LineWeight150", n_!("1 1/2 pt"), 1.5),
    weight!("LineWeight225", n_!("2 1/4 pt"), 2.25),
    weight!("LineWeight300", n_!("3 pt"), 3.0),
    weight!("LineWeight450", n_!("4 1/2 pt"), 4.5),
    weight!("LineWeight600", n_!("6 pt"), 6.0),
    // The last row of the Weight and Dashes lists, **More Lines...**: it opens the Format Shape pane on its Line section and writes nothing. The ids are ours.
    c("LineWeightMore", i(Base::PenLine)).k("L").g(n_!("More Lines...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
pub(crate) const DASH_ITEMS: &[Ctl] = &[
    // i18n: A line with no dashes.
    dash!("LinePattern1", n_!("Solid"), 1),
    dash!("LinePattern2", n_!("Dash"), 2),
    dash!("LinePattern3", n_!("Dot"), 3),
    dash!("LinePattern4", n_!("Dash, dot"), 4),
    dash!("LinePattern5", n_!("Dash, dot, dot"), 5),
    dash!("LinePattern6", n_!("Dash, dash, dot"), 6),
    dash!("LinePattern7", n_!("Long dash, dash"), 7),
    dash!("LinePattern8", n_!("Long dash, dash, dash"), 8),
    dash!("LinePattern9", n_!("Close dash"), 9),
    dash!("LinePattern10", n_!("Close dot"), 10),
    dash!("LinePattern11", n_!("Close dash, dot"), 11),
    dash!("LinePattern12", n_!("Close dash, dot, dot"), 12),
    dash!("LinePattern13", n_!("Close dash, dash, dot"), 13),
    dash!("LinePattern14", n_!("Close long dash, dash"), 14),
    dash!("LinePattern15", n_!("Close long dash, dash, dash"), 15),
    dash!("LinePattern16", n_!("Wide dash"), 16),
    dash!("LinePattern17", n_!("Wide dot"), 17),
    dash!("LinePattern18", n_!("Wide dash, dot"), 18),
    dash!("LinePattern19", n_!("Wide dash, dot, dot"), 19),
    dash!("LinePattern20", n_!("Wide dash, dash, dot"), 20),
    dash!("LinePattern21", n_!("Wide long dash, dash"), 21),
    dash!("LinePattern22", n_!("Wide long dash, dash, dash"), 22),
    dash!("LinePattern23", n_!("Very close dash"), 23),
];
/// All 46 line ends `format.shape` takes (0 to 45).
pub(crate) const BEGIN_ARROW_ITEMS: &[Ctl] = &[
    line_end!(0, begin),
    line_end!(1, begin),
    line_end!(2, begin),
    line_end!(3, begin),
    line_end!(4, begin),
    line_end!(5, begin),
    line_end!(6, begin),
    line_end!(7, begin),
    line_end!(8, begin),
    line_end!(9, begin),
    line_end!(10, begin),
    line_end!(11, begin),
    line_end!(12, begin),
    line_end!(13, begin),
    line_end!(14, begin),
    line_end!(15, begin),
    line_end!(16, begin),
    line_end!(17, begin),
    line_end!(18, begin),
    line_end!(19, begin),
    line_end!(20, begin),
    line_end!(21, begin),
    line_end!(22, begin),
    line_end!(23, begin),
    line_end!(24, begin),
    line_end!(25, begin),
    line_end!(26, begin),
    line_end!(27, begin),
    line_end!(28, begin),
    line_end!(29, begin),
    line_end!(30, begin),
    line_end!(31, begin),
    line_end!(32, begin),
    line_end!(33, begin),
    line_end!(34, begin),
    line_end!(35, begin),
    line_end!(36, begin),
    line_end!(37, begin),
    line_end!(38, begin),
    line_end!(39, begin),
    line_end!(40, begin),
    line_end!(41, begin),
    line_end!(42, begin),
    line_end!(43, begin),
    line_end!(44, begin),
    line_end!(45, begin),
];
/// All 46 line ends `format.shape` takes (0 to 45).
pub(crate) const END_ARROW_ITEMS: &[Ctl] = &[
    line_end!(0, end),
    line_end!(1, end),
    line_end!(2, end),
    line_end!(3, end),
    line_end!(4, end),
    line_end!(5, end),
    line_end!(6, end),
    line_end!(7, end),
    line_end!(8, end),
    line_end!(9, end),
    line_end!(10, end),
    line_end!(11, end),
    line_end!(12, end),
    line_end!(13, end),
    line_end!(14, end),
    line_end!(15, end),
    line_end!(16, end),
    line_end!(17, end),
    line_end!(18, end),
    line_end!(19, end),
    line_end!(20, end),
    line_end!(21, end),
    line_end!(22, end),
    line_end!(23, end),
    line_end!(24, end),
    line_end!(25, end),
    line_end!(26, end),
    line_end!(27, end),
    line_end!(28, end),
    line_end!(29, end),
    line_end!(30, end),
    line_end!(31, end),
    line_end!(32, end),
    line_end!(33, end),
    line_end!(34, end),
    line_end!(35, end),
    line_end!(36, end),
    line_end!(37, end),
    line_end!(38, end),
    line_end!(39, end),
    line_end!(40, end),
    line_end!(41, end),
    line_end!(42, end),
    line_end!(43, end),
    line_end!(44, end),
    line_end!(45, end),
];
/// What follows the thirteen choices of the Arrows menu: a divider, DiaCraft's own lists of single ends, and More Arrows....
const ARROW_TAIL: &[Ctl] = &[
    c("ArrowsDivider", i(Base::PenLine)).separator(),
    c("BeginArrowMenu", i(Base::PenLine).with(Badge::Arrow)).k("B").g(n_!("Begin Arrow")).menu(BEGIN_ARROW_ITEMS),
    c("EndArrowMenu", i(Base::PenLine).with(Badge::Arrow)).k("E").g(n_!("End Arrow")).menu(END_ARROW_ITEMS),
    // DiaCraft's own ends (`line_styles.rs`), after the numbered ones; their ids and captions are ours.
    c("DecorativeBeginMenu", i(Base::PenLine).with(Badge::Arrow)).k("DB").g(n_!("Decorative Begin")).menu(BEGIN_MARKER_ITEMS),
    c("DecorativeEndMenu", i(Base::PenLine).with(Badge::Arrow)).k("DE").g(n_!("Decorative End")).menu(END_MARKER_ITEMS),
    // The Arrows gallery ends in "more arrows" (`ArrowsMore`): the Format Shape pane's Line section holds every end, with their sizes' neighbours.
    c("ArrowsMore", i(Base::PenLine).with(Badge::Arrow)).k("M").g(n_!("More Arrows...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
/// The Arrows menu: thirteen choices that each set both ends, then [`ARROW_TAIL`].
const ARROW_ITEMS: &[Ctl] = &joined::<{ ARROW_PAIR_ROWS + 6 }>(ARROW_PAIRS, ARROW_TAIL);
/// The Dashes menu: the 23 patterns, then More Lines.... The Format Shape pane's Dash type list is [`DASH_ITEMS`] alone.
const DASH_MENU_ITEMS: &[Ctl] = &joined::<24>(
    DASH_ITEMS,
    &[c("LineDashesMore", i(Base::PenLine)).k("L").g(n_!("More Lines...")).cmd_with("format.options", r#"{"section":"Line"}"#)],
);
const LINE_ITEMS: &[Ctl] = &[
    // i18n: How thick a line is.
    c("LineWeightGallery", i(Base::PenLine)).k("W").l(n_!("Weight")).menu(WEIGHT_ITEMS),
    c("LineTransparencyMenu", i(Base::PenLine)).k("T").g(n_!("Transparency")).menu(LINE_TRANSPARENCY_ITEMS),
    c("LinePatternGallery", i(Base::PenLine)).k("D").l(n_!("Dashes")).menu(DASH_MENU_ITEMS),
    // DiaCraft's own dash styles (`line_styles.rs`): their ids and captions are ours.
    c("DecorativeDashMenu", i(Base::PenLine)).k("E").g(n_!("Decorative Dashes")).menu(DASH_STYLE_ITEMS),
    c("LineArrowsGallery", i(Base::PenLine).with(Badge::Arrow)).k("A").l(n_!("Arrows")).menu(ARROW_ITEMS),
    c("LineDialog", i(Base::PenLine)).k("L").l(n_!("Line Options...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
const EFFECT_ITEMS: &[Ctl] = &[
    c("ObjectEffectShadowGallery", i(Base::Shadow)).k("S").g(n_!("Shadow")).menu(SHADOW_ITEMS),
    c("ReflectionGallery", i(Base::Shadow)).k("R").l(n_!("Reflection")).menu(REFLECTION_ITEMS),
    c("ObjectEffectGlowGallery", i(Base::Shadow)).k("G").l(n_!("Glow")).menu(GLOW_ITEMS),
    c("ObjectEffectSoftEdgesGallery", i(Base::Shadow)).k("E").l(n_!("Soft Edges")).menu(SOFT_EDGE_ITEMS),
    c("BevelShapeGallery", i(Base::Shadow)).k("B").g(n_!("Bevel")).menu(BEVEL_ITEMS),
    c("_3DRotationGallery", i(Base::Shadow)).k("D").l(n_!("3-D Rotation")).menu(ROTATION_3D_ITEMS),
];
/// The items of Rotate Shapes. **Their ids and captions are ours**: the map names the gallery and says nothing of what is in it. **Reverse Ends** is the last: the
/// reference application keeps the command off its ribbon, and older versions of it kept it in this menu, which the project follows (
/// "Reverse Ends"). It acts on the connectors and lines selected and is greyed for any other shape.
const ROTATE_ITEMS: &[Ctl] = &[
    c("ShapesRotateRight", i(Base::TurnRight)).k("R").g(n_!("Rotate Right 90\u{b0}")).cmd_with("arrange.rotate", r#"{"by":-90}"#),
    c("ShapesRotateLeft", i(Base::TurnLeft)).k("L").g(n_!("Rotate Left 90\u{b0}")).cmd_with("arrange.rotate", r#"{"by":90}"#),
    c("ShapesFlipVertical", i(Base::FlipV)).k("V").g(n_!("Flip Vertical")).cmd_with("arrange.flip", r#"{"axis":"vertical"}"#),
    c("ShapesFlipHorizontal", i(Base::FlipH)).k("H").g(n_!("Flip Horizontal")).cmd_with("arrange.flip", r#"{"axis":"horizontal"}"#),
    c("ShapesReverseEnds", i(Base::Swap)).k("E").g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
];
/// The items of Rotate Diagram, which turn the places of the shapes that connectors join and leave each shape as it stands. The four captions are
/// the reference application's, in its order; the ids are ours.
const ROTATE_DIAGRAM_ITEMS: &[Ctl] = &[
    c("DiagramRotateRight", i(Base::TurnRight)).k("R").g(n_!("Rotate Right")).cmd_with("arrange.rotate_diagram", r#"{"how":"rotate_right"}"#),
    c("DiagramRotateLeft", i(Base::TurnLeft)).k("L").g(n_!("Rotate Left")).cmd_with("arrange.rotate_diagram", r#"{"how":"rotate_left"}"#),
    c("DiagramFlipVertical", i(Base::FlipV)).k("V").g(n_!("Flip Vertical")).cmd_with("arrange.rotate_diagram", r#"{"how":"flip_vertical"}"#),
    c("DiagramFlipHorizontal", i(Base::FlipH)).k("H").g(n_!("Flip Horizontal")).cmd_with("arrange.rotate_diagram", r#"{"how":"flip_horizontal"}"#),
];
/// The two commands that the add-ons of the reference application hold, **one table of entries for both places**: the end of Position and
/// View, Macros, Add-Ons, Extras. The captions, ids and KeyTips are ours.
const ARRAY_SHAPES_ITEM: Ctl = c("ArrayShapes", i(Base::Align)).k("R").g(n_!("Array Shapes...")).cmd("arrange.array_shapes");
const MOVE_SHAPES_ITEM: Ctl = c("MoveShapes", i(Base::Move)).k("S").g(n_!("Move Shapes...")).cmd("arrange.move_shapes");
const EXTRAS_ITEMS: &[Ctl] = &[ARRAY_SHAPES_ITEM, MOVE_SHAPES_ITEM];
/// The items of Add-Ons: macros and add-ons are not run here, so the menu holds only Extras. **`V` is the reference's key of its own extras submenu** (View, Add-Ons).
const ADD_ONS_ITEMS: &[Ctl] = &[c("AddOnsExtras", i(Base::Gear)).k("V").g(n_!("Extras")).menu(EXTRAS_ITEMS)];
/// The items of Position: the space commands first, as the menu's pages list them, then the page breaks, then the rotations. The ids and captions of
/// Auto Space, Spacing Options and the two of the page breaks are ours, as the map lists none for them, and it gives Auto Align & Space an id and no caption.
const POSITION_ITEMS: &[Ctl] = &[
    c("AutoSpace", i(Base::Align)).g(n_!("Auto Space")).cmd("window.autoSpace"),
    c("AutoAlignAndSpace", i(Base::Align)).g(n_!("Auto Align & Space")).cmd("window.autoAlignAndSpace"),
    c("SpacingOptionsDialog", i(Base::Gear)).k("O").g(n_!("Spacing Options...")).cmd("window.spacingOptions"),
    // The ids of the first two are the reference's, though their ways are equal gaps across and down; the dialog's id is ours.
    c("DistributeCenter", i(Base::Align)).k("H").g(n_!("Distribute Horizontally")).cmd_with("arrange.distribute", r#"{"how":"space_across"}"#),
    c("DistributeMiddle", i(Base::Align)).k("V").g(n_!("Distribute Vertically")).cmd_with("arrange.distribute", r#"{"how":"space_down"}"#),
    c("DistributeShapesDialog", i(Base::Gear)).k("M").g(n_!("More Distribute Options...")).cmd("window.distributeShapes"),
    c("ShapesMoveOffPageBreaks", i(Base::Page)).k("P").g(n_!("Move off Page Breaks")).cmd("arrange.moveOffPageBreaks"),
    c("AvoidPageBreaks", i(Base::Page)).k("A").g(n_!("Avoid Page Breaks")).check().cmd("arrange.avoidPageBreaks"),
    c("ShapesRotateGallery", i(Base::Resize)).k("T").l(n_!("Rotate Shapes")).menu(ROTATE_ITEMS),
    c("RotateDiagram", i(Base::Resize)).k("D").l(n_!("Rotate Diagram")).menu(ROTATE_DIAGRAM_ITEMS),
    c("PositionExtrasLine", i(Base::Line)).separator(),
    ARRAY_SHAPES_ITEM,
    MOVE_SHAPES_ITEM,
];
/// The items of Align: six moves to the shape selected first, and Auto Align, which lines joined shapes up along their connectors and works with
/// nothing selected too, so the menu opens in any drawing that has a shape. Ids and captions ours.
const ALIGN_ITEMS: &[Ctl] = &[
    c("AlignShapesLeft", i(Base::Align)).k("L").g(n_!("Align Left")).cmd_with("arrange.align", r#"{"how":"left"}"#),
    c("AlignShapesCenter", i(Base::AlignCenter)).k("C").g(n_!("Align Center")).cmd_with("arrange.align", r#"{"how":"center"}"#),
    c("AlignShapesRight", i(Base::AlignRight)).k("R").g(n_!("Align Right")).cmd_with("arrange.align", r#"{"how":"right"}"#),
    c("AlignShapesTop", i(Base::AlignTop)).k("T").g(n_!("Align Top")).cmd_with("arrange.align", r#"{"how":"top"}"#),
    c("AlignShapesMiddle", i(Base::AlignMiddle)).k("M").g(n_!("Align Middle")).cmd_with("arrange.align", r#"{"how":"middle"}"#),
    c("AlignShapesBottom", i(Base::AlignBottom)).k("B").g(n_!("Align Bottom")).cmd_with("arrange.align", r#"{"how":"bottom"}"#),
    c("AutoAlign", i(Base::Align)).k("A").g(n_!("Auto Align")).cmd("window.autoAlign"),
];
const FRONT_ITEMS: &[Ctl] = &[
    c("ObjectBringToFront", i(Base::Front)).l(n_!("Bring to Front")).cmd_with("arrange.order", r#"{"to":"front"}"#),
    c("ObjectBringForward", i(Base::Front)).g(n_!("Bring Forward")).cmd_with("arrange.order", r#"{"to":"forward"}"#),
];
const BACK_ITEMS: &[Ctl] = &[
    c("ObjectSendToBack", i(Base::Back)).l(n_!("Send to Back")).cmd_with("arrange.order", r#"{"to":"back"}"#),
    c("ObjectSendBackward", i(Base::Back)).g(n_!("Send Backward")).cmd_with("arrange.order", r#"{"to":"backward"}"#),
];
const GROUP_ITEMS: &[Ctl] = &[
    c("ObjectsGroup", i(Base::Group)).k("G").l(n_!("Group")).cmd("arrange.group"),
    c("ObjectsUngroup", i(Base::Group).with(Badge::Cross)).k("U").l(n_!("Ungroup")).cmd("arrange.ungroup"),
    c("ObjectsAddToGroup", i(Base::Group).with(PLUS)).k("A").l(n_!("Add to Group")).cmd("arrange.add_to_group"),
    c("ObjectsRemoveFromGroup", i(Base::Group).with(Badge::Minus)).k("R").l(n_!("Remove from Group")).cmd("arrange.remove_from_group"),
    c("ObjectsConvertToGroup", i(Base::Group)).k("C").l(n_!("Convert to Group")).cmd("arrange.convert_to_group"),
];
const FIND_ITEMS: &[Ctl] = &[
    c("FindDialog", i(Base::Magnifier)).k("F").l(n_!("Find...")).cmd_with("window.find", r#"{"mode":"find"}"#),
    c("ReplaceDialog", i(Base::Magnifier)).k("R").l(n_!("Replace...")).cmd_with("window.find", r#"{"mode":"replace"}"#),
];
const LAYER_ITEMS: &[Ctl] = &[
    c("LayerDialog", i(Base::Layers)).k("A").l(n_!("Assign to Layer")).cmd("window.assignLayer"),
    c("LayerPropertiesDialog", i(Base::Layers)).k("L").l(n_!("Layer Properties")).cmd("window.layerProperties"),
];
const SELECT_ITEMS: &[Ctl] = &[
    c("SelectAll", i(Base::Select)).k("A").l(n_!("Select All")).cmd("edit.selectAll"),
    c("SelectByTypeDialog", i(Base::Select)).k("T").l(n_!("Select by Type")).cmd("window.selectByType"),
    c("AreaSelect", i(Base::Select)).k("S").l(n_!("Area Select")).cmd("tool.area_select"),
    c("LassoSelect", i(Base::Select)).k("L").l(n_!("Lasso Select")).cmd("tool.lasso_select"),
];

/// The rows of the Container submenu of the right-click menu: Add to Underlying Container is the one the specifications name.
const CONTAINER_MENU_ITEMS: &[Ctl] = &[c("ContainerAddToUnderlying", i(Base::Container).with(PLUS))
    .l(n_!("Add to Underlying Container"))
    .cmd_with("window.containerDo", r#"{"op":"add_member"}"#)];

/// The rows of the Swimlane button's menu on the Cross-Functional Flowchart tab (Insert a swimlane: "a new lane can be added before or after an existing one").
/// **Their ids are ours.**
const SWIMLANE_INSERT_ITEMS: &[Ctl] = &[
    c("SwimlaneInsertBefore", i(Base::Table).with(PLUS))
        .g(n_!("Insert Swimlane Before"))
        .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"before"}"#),
    c("SwimlaneInsertAfter", i(Base::Table).with(PLUS))
        .g(n_!("Insert Swimlane After"))
        .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"after"}"#),
];

/// The two rows of its own that a lane's menu holds, **Insert 'Swimlane' Before** and **Insert 'Swimlane' After**, in a group of their own between the dividers
/// [`CANVAS_SWIMLANE_DIVIDE_BEFORE`] and [`CANVAS_SWIMLANE_DIVIDE_AFTER`]. **Their ids are ours.**
const CANVAS_SWIMLANE_DIVIDE_BEFORE: Ctl = c("CanvasSwimlaneDivideBefore", i(Base::Line)).separator();
const CANVAS_SWIMLANE_BEFORE: Ctl = c("CanvasSwimlaneBefore", i(Base::Table).with(PLUS))
    .g(n_!("Insert 'Swimlane' Before"))
    .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"before"}"#);
const CANVAS_SWIMLANE_AFTER: Ctl = c("CanvasSwimlaneAfter", i(Base::Table).with(PLUS))
    .g(n_!("Insert 'Swimlane' After"))
    .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"after"}"#);
const CANVAS_SWIMLANE_DIVIDE_AFTER: Ctl = c("CanvasSwimlaneDivideAfter", i(Base::Line)).separator();

/// The Swimlane rows of a lane or phase menu: **DiaCraft's own deliberate addition**, which the reference's lane and phase menus lack. **Ids ours.**
const SWIMLANE_MENU_ITEMS: &[Ctl] = &[
    c("CanvasSwimlaneSeparator", i(Base::Line).with(PLUS)).g(n_!("Insert Separator")).cmd_with("window.swimlaneDo", r#"{"op":"separator"}"#),
    c("CanvasSwimlaneRotate", i(Base::TextTurn)).l(n_!("Rotate Lane Label")).cmd_with("window.swimlaneDo", r#"{"op":"rotate_label"}"#),
];

/// The rows of the Orientation menu of the Cross-Functional Flowchart tab: the lanes lie one under the next, or side by side. The captions are ours (the map names the tab's Insert and Design groups
/// and not what the page of the tab does for the orientation).
const SWIMLANE_ORIENTATION_ITEMS: &[Ctl] = &[
    c("SwimlaneHorizontal", i(Base::Swap))
        .l(n_!("Horizontal"))
        .cmd_with("window.swimlaneDo", r#"{"op":"orientation","value":"horizontal"}"#)
        .mark(Mark::SwimlaneOrientation("horizontal")),
    c("SwimlaneVertical", i(Base::Swap))
        .l(n_!("Vertical"))
        .cmd_with("window.swimlaneDo", r#"{"op":"orientation","value":"vertical"}"#)
        .mark(Mark::SwimlaneOrientation("vertical")),
];

/// The rows of the Direction menu of the Cross-Functional Flowchart tab (a menu of two fixed choices, the structure's marked).
/// **The captions are the spec's, and the ids ours.**
const SWIMLANE_DIRECTION_ITEMS: &[Ctl] = &[
    c("SwimlaneLeftToRight", i(Base::ArrowRight))
        .l(n_!("Left to Right"))
        .cmd_with("window.swimlaneDo", r#"{"op":"direction","value":"left_to_right"}"#)
        .mark(Mark::SwimlaneDirection("left_to_right")),
    c("SwimlaneRightToLeft", i(Base::ArrowLeft))
        .l(n_!("Right to Left"))
        .cmd_with("window.swimlaneDo", r#"{"op":"direction","value":"right_to_left"}"#)
        .mark(Mark::SwimlaneDirection("right_to_left")),
];

/// The rows of the menu of Home, Tools, Connection Point. **Their ids are ours**, and so are the words: a DiaCraft extra beyond the reference app. They act
/// on every edge of the shapes selected, and are greyed when that would change nothing (`edit/connectors/conn_edges.rs`). The control has no command of its own, since the Connection Point tool is not built;
/// when it is, the control becomes a split button, the tool on its face and these rows on its arrow.
const CONNECTION_POINT_ITEMS: &[Ctl] = &[
    c("ConnectionPointsDouble", i(Base::Dot).with(PLUS))
        .g(n_!("Double Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"double","target":"all"}"#),
    c("ConnectionPointsHalve", i(Base::Dot).with(Badge::Minus))
        .g(n_!("Halve Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"halve","target":"all"}"#),
];

/// The rows of the Connection Points submenu of the shape's right-click menu. **Their ids and words are ours.** They act on
/// the edge at the click that opened the menu, and on every edge of the shapes selected when the click is on none, and are greyed when that would change nothing.
const CANVAS_CONNECTION_POINT_ITEMS: &[Ctl] = &[
    c("CanvasConnectionPointsDouble", i(Base::Dot).with(PLUS))
        .g(n_!("Double Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"double","target":"menu"}"#),
    c("CanvasConnectionPointsHalve", i(Base::Dot).with(Badge::Minus))
        .g(n_!("Halve Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"halve","target":"menu"}"#),
];

/// Cut, Copy and Paste of the drawing's menus: the clipboard rows each menu of the drawing starts with, an open text's too (`TEXT_MENU`).
const CANVAS_CUT: Ctl = c("CanvasCut", i(Base::Scissors)).l(n_!("Cut")).cmd("clipboard.cut");
const CANVAS_COPY: Ctl = c("CanvasCopy", i(Base::Pages)).l(n_!("Copy")).cmd("clipboard.copy");
const CANVAS_PASTE: Ctl = c("CanvasPaste", i(Base::Clipboard)).l(n_!("Paste")).cmd("clipboard.paste");

/// The menu of an open text, which a right click on it or Shift+F10 in it opens: the clipboard rows, the Text dialog's Font and Paragraph pages, Bullets and the
/// Field dialog, and the two rows DiaCraft has no command for, greyed. Cut, Copy and Paste act on the words of the box (`edit/typing/text_menu.rs`). **The ids of the new rows are ours**; the words are the
/// spec's.
pub(crate) const TEXT_MENU: &[Ctl] = &[
    CANVAS_CUT,
    CANVAS_COPY,
    CANVAS_PASTE,
    c("TextFont", i(Base::TextA)).l(n_!("Font...")).cmd_with("window.textDialog", r#"{"tab":"Font"}"#),
    c("TextParagraph", i(Base::TextLeft)).l(n_!("Paragraph...")).cmd_with("window.textDialog", r#"{"tab":"Paragraph"}"#),
    c("TextBullets", i(Base::Bullets)).l(n_!("Bullets")).cmd_with("format.toggle", r#"{"what":"bullets"}"#).press(Press::Bullets),
    c("TextInsertField", i(Base::Mark)).l(n_!("Insert Field...")).cmd("window.field"),
    c("TextRuler", i(Base::Ruler)).l(n_!("Text Ruler")),
    // i18n: A command of an input method for East Asian text: turn the selected text back into what was typed, to choose other characters.
    c("TextReconvert", i(Base::Swap)).l(n_!("Reconvert")),
];

/// The rows of the menu a right click on the drawing area opens. **Their ids are ours**; the words are the map's (and its note that
/// "Cut" and "Copy" are the words of a right-click menu), except Duplicate, which is ours, **Connection Points**, after Container and before Format Shape, **Data**, before Format Shape as the spec has it, and **Edit Alt Text...**, whose place after Format Shape is ours too: the shape's
/// menu of has no such row, and the specification's route to the section is Format Shape, then the Alt Text section. **Group** is one submenu of the Home tab's five rows, in place of the separate Group and Ungroup rows, and
/// **Hyperlink...** and **Add Comment**, after Container, are the spec's rows, running the window commands DiaCraft has for them, and so is
/// **Edit Text** after them, which opens the text of the shape right-clicked as F2 and a double click do (`window.editText`).
pub const CANVAS_MENU: &[Ctl] = &[
    CANVAS_CUT,
    CANVAS_COPY,
    c("CanvasCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
    c("CanvasCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
    CANVAS_PASTE,
    c("CanvasDuplicate", i(Base::Pages)).g(n_!("Duplicate")).cmd("clipboard.duplicate"),
    c("CanvasGroupMenu", i(Base::Group)).l(n_!("Group")).menu(GROUP_ITEMS),
    c("CanvasContainer", i(Base::Container)).l(n_!("Container")).cmd("window.containerDo").menu(CONTAINER_MENU_ITEMS),
    c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
    c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
    c("CanvasEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
    c("CanvasConnectionPoints", i(Base::Dot)).g(n_!("Connection Points")).menu(CANVAS_CONNECTION_POINT_ITEMS),
    c("CanvasData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS),
    c("CanvasFormatShape", i(Base::Swatches)).g(n_!("Format Shape")).cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
    c("CanvasAltText", i(Base::Eye)).g(n_!("Edit Alt Text...")).cmd("window.altText"),
];

/// The **Paste Special...** row of a right-click menu: on an empty part of the page ([`EMPTY_CANVAS_MENU`]) and on a picture, after Paste, where
/// `controls.rs` puts it, as the spec gives them; a plain shape's menu has none.
pub(crate) const CANVAS_PASTE_SPECIAL: Ctl = c("CanvasPasteSpecial", i(Base::Clipboard)).l(n_!("Paste Special...")).cmd("window.pasteSpecial");

/// **Hyperlink...** in the menu of a shape with links: **Edit Hyperlinks...**, after the links listed by name (`link_rows.rs`; item 6).
pub(crate) const CANVAS_EDIT_HYPERLINKS: Ctl = c("CanvasHyperlink", i(Base::Link)).l(n_!("Edit Hyperlinks...")).cmd("window.hyperlinks");

/// Shortcuts to the existing drawing grid controls, without opening the View tab: Show Grid and Snap to Grid, which are the View tab's boxes, and
/// Grid Settings..., which opens the Ruler & Grid dialog on the page on view. **Their ids and words are ours**, as the submenu's are.
const CANVAS_GRID_ITEMS: &[Ctl] = &[
    c("CanvasShowGrid", i(Base::Grid)).g(n_!("Show Grid")).check().cmd("view.grid"),
    c("CanvasSnapToGrid", i(Base::Magnet)).g(n_!("Snap to Grid")).check().cmd_with("snap.set", r#"{"grid":true}"#),
    c("CanvasGridSettings", i(Base::Ruler)).g(n_!("Grid Settings...")).cmd("window.rulerGrid"),
];

/// The short menu a right click on no shape opens: Cut, Copy, Copy Page as Excalidraw, Paste, Paste Special...,
/// Hyperlink... and Add Comment, and nothing of a shape. **Paste Special...** opens the Paste Special dialog.
/// **Grid, the first row, is DiaCraft's own addition**: the reference has no Grid entry on this menu, and the submenu stays as a
/// deliberate difference from the reference menu.
pub const EMPTY_CANVAS_MENU: &[Ctl] = &[
    c("CanvasGridMenu", i(Base::Grid)).g(n_!("Grid")).menu(CANVAS_GRID_ITEMS),
    CANVAS_CUT,
    CANVAS_COPY,
    c("CanvasCopyPageExcalidraw", i(Base::Pages)).g(COPY_PAGE_EXCALIDRAW).cmd("clipboard.copyPageExcalidraw"),
    CANVAS_PASTE,
    CANVAS_PASTE_SPECIAL,
    c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
    c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
];

/// The menu a right click on the ribbon's tab row or body opens: **Add to Quick Access Toolbar**,
/// **Customize the Ribbon...**, **Collapse the Ribbon** and **Hide Quick Access Toolbar**, in the order the spec gives. **Their ids are ours.** The two
/// rows that need a Quick Access Toolbar that can change have no command yet, so they are drawn greyed; the other two run the window commands
/// DiaCraft has for them.
pub(crate) const RIBBON_MENU: &[Ctl] = &[
    c("RibbonAddToQuickAccess", i(Base::Star)).g(n_!("Add to Quick Access Toolbar")),
    c("RibbonCustomize", i(Base::Gear)).g(n_!("Customize the Ribbon...")).cmd_with("window.options", r#"{"tab":"Customize Ribbon"}"#),
    c("RibbonCollapse", i(Base::Collapse)).g(n_!("Collapse the Ribbon")).cmd_with("window.ribbon", r#"{"collapsed":true}"#),
    c("RibbonHideQuickAccess", i(Base::Eye)).g(n_!("Hide Quick Access Toolbar")),
];
/// The menu a right click on a lane opens: the rows of a phase's menu, with Insert 'Swimlane' Before and Insert 'Swimlane' After after the clipboard rows, in a group of their own
/// between two dividers.
pub const LANE_MENU: &[Ctl] =
    swimlane_part_menu!(CANVAS_SWIMLANE_DIVIDE_BEFORE, CANVAS_SWIMLANE_BEFORE, CANVAS_SWIMLANE_AFTER, CANVAS_SWIMLANE_DIVIDE_AFTER);

/// The menu a right click on a phase opens: the shape's rows and DiaCraft's own Swimlane submenu, with no Insert row.
pub const PHASE_MENU: &[Ctl] = swimlane_part_menu!();

/// The rows of the Data submenu of a shape's right-click menu (row 9: Shape Data... opens the Shape Data pane, Define Shape Data... the dialog, and Edit Data Graphic... the
/// dialog of the data graphic the shape has), Show Linked Row, which goes to the shape's row in the External Data window (greyed for a shape linked to none, and a list of the data sets for one linked to rows of several), and Unlink from
/// Row, which takes the shapes' links to rows away (`link-data.md`; greyed while no shape selected has one). The places of these two under the other two are ours. **Their
/// ids are ours.**
const CANVAS_DATA_ITEMS: &[Ctl] = &[
    c("CanvasShapeData", i(Base::Window)).g(n_!("Shape Data...")).cmd_with("window.pane", r#"{"pane":"shape_data","shown":true}"#),
    c("CanvasDefineShapeData", i(Base::Table)).g(n_!("Define Shape Data...")).cmd("window.defineShapeData"),
    c("CanvasEditDataGraphic", i(Base::Chart)).g(n_!("Edit Data Graphic...")).cmd("window.editDataGraphic"),
    c("CanvasShowLinkedRow", i(Base::Link)).g(n_!("Show Linked Row")).cmd("window.showLinkedRow"),
    c("CanvasUnlinkRow", i(Base::Link).with(Badge::Cross)).g(n_!("Unlink from Row")).cmd("window.unlinkFromRow"),
];

/// The rows of the menu a right click on a connector opens (Cut, Copy, Paste, Delete, **Edit Text**, Bring to Front and Send to Back are the rows the one-dimensional
/// shape's menu pictures, in its order; Edit Text opens the text of the connector right-clicked as F2 and a double click do, `window.editText`), and the rows of a connector's own: **Right-Angle Connector**, **Straight Connector** and
/// **Curved Connector** (each sends `connector.style` with the connectors selected, which routes them again; their place above Reset Connector and their words are ours,
/// the design call), **Reset Connector**, which "is on a connector's right-click menu", and the Reroute choices, which the
/// specifications give no menu of their own; they are put here, where Reset Connector is. **Their ids are ours.**
pub const CONNECTOR_MENU: &[Ctl] = &[
    c("ConnectorCut", i(Base::Scissors)).l(n_!("Cut")).cmd("clipboard.cut"),
    c("ConnectorCopy", i(Base::Pages)).l(n_!("Copy")).cmd("clipboard.copy"),
    c("ConnectorCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
    c("ConnectorCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
    c("ConnectorPaste", i(Base::Clipboard)).l(n_!("Paste")).cmd("clipboard.paste"),
    c("ConnectorDelete", i(Base::Page).with(Badge::Cross)).l(n_!("Delete")).cmd("shape.delete"),
    c("ConnectorEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
    c("ConnectorBringToFront", i(Base::Front)).l(n_!("Bring to Front")).menu(FRONT_ITEMS),
    c("ConnectorSendToBack", i(Base::Back)).l(n_!("Send to Back")).menu(BACK_ITEMS),
    c("ConnectorRightAngleConnector", i(Base::Connector)).g(n_!("Right-Angle Connector")).cmd_with("connector.style", r#"{"style":"right_angle"}"#),
    c("ConnectorStraightConnector", i(Base::Line)).g(n_!("Straight Connector")).cmd_with("connector.style", r#"{"style":"straight"}"#),
    c("ConnectorCurvedConnector", i(Base::Arc)).g(n_!("Curved Connector")).cmd_with("connector.style", r#"{"style":"curved"}"#),
    c("ConnectorReverseEnds", i(Base::Swap)).g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
    c("ConnectorResetConnector", i(Base::Refresh)).l(n_!("Reset Connector")).cmd("connector.reset"),
    c("ConnectorReroute", i(Base::Connector)).g(n_!("Reroute")).menu(REROUTE_ITEMS),
];

/// The rows of the menu at the right of the Connector button of Home, Tools: the three routing styles for the connectors selected, as the connector's right-click menu
/// has them (`connector.style`), and **Reverse Ends**. **Their ids and captions are ours**: the map gives the button no menu, and the
/// button itself still picks the Connector tool.
const CONNECTOR_TOOL_ITEMS: &[Ctl] = &[
    c("ConnectorToolRightAngle", i(Base::Connector)).g(n_!("Right-Angle Connector")).cmd_with("connector.style", r#"{"style":"right_angle"}"#),
    c("ConnectorToolStraight", i(Base::Line)).g(n_!("Straight Connector")).cmd_with("connector.style", r#"{"style":"straight"}"#),
    c("ConnectorToolCurved", i(Base::Arc)).g(n_!("Curved Connector")).cmd_with("connector.style", r#"{"style":"curved"}"#),
    c("ConnectorToolReverseEnds", i(Base::Swap)).g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
];

/// The buttons that align the text of a shape: the Paragraph group's, and the rows of the mini toolbar's Align Text menu (`mini_strip.rs`), which are these and no copies.
const TEXT_ALIGN_TOP: Ctl =
    c("TextAlignTop", i(Base::TextTop)).k("AT").l(n_!("Align Top")).cmd_with("format.text", r#"{"valign":"top"}"#).press(Press::Top);
const TEXT_ALIGN_MIDDLE: Ctl =
    c("TextAlignMiddle", i(Base::TextMiddle)).k("AM").l(n_!("Align Middle")).cmd_with("format.text", r#"{"valign":"middle"}"#).press(Press::Middle);
const TEXT_ALIGN_BOTTOM: Ctl =
    c("TextAlignBottom", i(Base::TextBottom)).k("AB").l(n_!("Align Bottom")).cmd_with("format.text", r#"{"valign":"bottom"}"#).press(Press::Bottom);
const ALIGN_LEFT: Ctl =
    c("AlignLeft", i(Base::TextLeft)).k("AL").l(n_!("Align Left")).cmd_with("format.text", r#"{"align":"left"}"#).press(Press::Left);
const ALIGN_CENTER: Ctl =
    // i18n: The command that centres the paragraphs of a text.
    c("AlignCenter", i(Base::TextCenter)).k("AC").l(n_!("Center")).cmd_with("format.text", r#"{"align":"center"}"#).press(Press::Center);
const ALIGN_RIGHT: Ctl =
    c("AlignRight", i(Base::TextRight)).k("AR").l(n_!("Align Right")).cmd_with("format.text", r#"{"align":"right"}"#).press(Press::Right);
const ALIGN_JUSTIFY: Ctl =
    c("AlignJustify", i(Base::TextJustify)).k("AJ").l(n_!("Justify")).cmd_with("format.text", r#"{"align":"justify"}"#).press(Press::Justify);

/// The rows of the mini toolbar's Align Text menu: the three vertical alignments, a divider, and the four horizontal ones, in the order the spec gives.
const MINI_ALIGN_TEXT_ITEMS: &[Ctl] = &[
    TEXT_ALIGN_TOP,
    TEXT_ALIGN_MIDDLE,
    TEXT_ALIGN_BOTTOM,
    c("MiniAlignTextDivide", i(Base::Line)).separator(),
    ALIGN_LEFT,
    ALIGN_CENTER,
    ALIGN_RIGHT,
    ALIGN_JUSTIFY,
];

// The controls of the mini toolbar of shapes that are not the ribbon's as they are (`mini_strip.rs`). **Their ids are ours.** The others are taken from the Home tab.

/// Align: the ribbon's menu, live whatever the selection.
pub(crate) const MINI_ALIGN: Ctl = c("MiniAlign", i(Base::Align)).l(n_!("Align")).menu(ALIGN_ITEMS);
/// Align Text: a menu of the text buttons.
pub(crate) const MINI_ALIGN_TEXT: Ctl = c("MiniAlignText", i(Base::TextMiddle)).l(n_!("Align Text")).menu(MINI_ALIGN_TEXT_ITEMS);
/// Bring Forward and Send Backward of the text strip: buttons of their own, so that the strip's greying of them is not the ribbon's.
pub(crate) const MINI_BRING_FORWARD: Ctl =
    c("MiniBringForward", i(Base::Front)).g(n_!("Bring Forward")).cmd_with("arrange.order", r#"{"to":"forward"}"#);
pub(crate) const MINI_SEND_BACKWARD: Ctl =
    c("MiniSendBackward", i(Base::Back)).g(n_!("Send Backward")).cmd_with("arrange.order", r#"{"to":"backward"}"#);

static HOME: Tab = Tab {
    id: "TabHome",
    label: n_!("Home"),
    key: "H",
    groups: &[
        g(
            "GroupClipboard",
            n_!("Clipboard"),
            true,
            i(Base::Clipboard),
            &[
                Slot::Big(c("PasteMenu", i(Base::Clipboard)).k("V").l(n_!("Paste")).split(PASTE_ITEMS).cmd("clipboard.paste")),
                Slot::Stack(&[
                    c("Cut", i(Base::Scissors)).k("X").l(n_!("Cut")).cmd("clipboard.cut"),
                    c("Copy", i(Base::Pages)).k("C").l(n_!("Copy")).cmd("clipboard.copy"),
                    c("FormatPainter", i(Base::Brush)).k("FP").l(n_!("Format Painter")).cmd("format.painter"),
                ]),
            ],
        )
        .k("ZL"),
        g(
            "GroupFont",
            n_!("Font"),
            true,
            i(Base::TextA),
            &[Slot::Rows(&[
                &[
                    c("Font", i(Base::TextA)).k("FF").l(n_!("Font")).combo().cmd("format.text"),
                    c("FontSize", i(Base::TextA)).k("FS").l(n_!("Font Size")).combo().cmd("format.text"),
                    c("FontSizeIncrease", i(Base::FontUp)).k("FG").l(n_!("Increase Font Size")).cmd_with("format.size", r#"{"step":"up"}"#),
                    c("FontSizeDecrease", i(Base::FontDown)).k("FK").l(n_!("Decrease Font Size")).cmd_with("format.size", r#"{"step":"down"}"#),
                ],
                &[
                    c("Bold", i(Base::Bold)).k("1").l(n_!("Bold")).cmd_with("format.toggle", r#"{"what":"bold"}"#).press(Press::Bold),
                    c("Italic", i(Base::Italic)).k("2").l(n_!("Italic")).cmd_with("format.toggle", r#"{"what":"italic"}"#).press(Press::Italic),
                    c("Underline", i(Base::Underline))
                        .k("3")
                        .l(n_!("Underline"))
                        .cmd_with("format.toggle", r#"{"what":"underline"}"#)
                        .press(Press::Underline),
                    c("Strikethrough", i(Base::Strike))
                        .k("4")
                        .l(n_!("Strikethrough"))
                        .cmd_with("format.toggle", r#"{"what":"strike"}"#)
                        .press(Press::Strike),
                    c("ChangeCaseDialogClassic", i(Base::CaseAa)).k("5").g(n_!("Change Case")).menu(CASE_ITEMS),
                    c("FontColorGallery", i(Base::FontColor))
                        .k("FC")
                        .l(n_!("Font Color"))
                        .menu(NONE)
                        .cmd("format.text")
                        .palette("color", None)
                        .keyed_rows(),
                ],
            ])],
        )
        .k("ZF")
        .launch(c("FontDialog", i(Base::TextA)).k("FN").g(n_!("Font")).cmd_with("window.textDialog", r#"{"tab":"Font"}"#)),
        g(
            "GroupParagraph",
            n_!("Paragraph"),
            true,
            i(Base::TextLeft),
            &[Slot::Rows(&[
                &[
                    TEXT_ALIGN_TOP,
                    TEXT_ALIGN_MIDDLE,
                    TEXT_ALIGN_BOTTOM,
                    c("Bullets", i(Base::Bullets))
                        .k("U")
                        .l(n_!("Bullets"))
                        .split(BULLET_ITEMS)
                        .cmd_with("format.toggle", r#"{"what":"bullets"}"#)
                        .press(Press::Bullets),
                    c("TextRotate90Degrees", i(Base::TextTurn)).k("R").l(n_!("Rotate Text")).cmd_with("format.rotateText", r#"{"by":90}"#),
                    c("TextDirectionLeftToRight", i(Base::ArrowRight))
                        .k("AD")
                        .g(n_!("Left-to-Right"))
                        .cmd_with("format.text", r#"{"direction":"ltr"}"#)
                        .press(Press::Ltr),
                    c("TextDirectionRightToLeft", i(Base::ArrowLeft))
                        .k("AK")
                        .g(n_!("Right-to-Left"))
                        .cmd_with("format.text", r#"{"direction":"rtl"}"#)
                        .press(Press::Rtl),
                ],
                &[
                    ALIGN_LEFT,
                    ALIGN_CENTER,
                    ALIGN_RIGHT,
                    ALIGN_JUSTIFY,
                    c("TextDirectionVertical", i(Base::TextTurn))
                        .k("AV")
                        .g(n_!("Vertical Text"))
                        .cmd_with("format.toggle", r#"{"what":"vertical"}"#)
                        .press(Press::Vertical),
                    c("IndentDecreaseWord", i(Base::IndentLess))
                        .k("AO")
                        .l(n_!("Decrease Indent"))
                        .cmd_with("format.text", r#"{"indent":"decrease"}"#),
                    c("IndentIncreaseWord", i(Base::IndentMore))
                        .k("AI")
                        .l(n_!("Increase Indent"))
                        .cmd_with("format.text", r#"{"indent":"increase"}"#),
                ],
            ])],
        )
        .k("ZP")
        .launch(c("ParagraphDialog", i(Base::TextLeft)).k("G").g(n_!("Paragraph")).cmd_with("window.textDialog", r#"{"tab":"Paragraph"}"#)),
        g(
            "GroupTools",
            n_!("Tools"),
            true,
            i(Base::Pointer),
            &[
                Slot::Stack(&[
                    c("PointerTool", i(Base::Pointer)).k("P").l(n_!("Pointer Tool")).cmd("tool.pointer"),
                    c("ConnectorTool", i(Base::Connector)).k("H").l(n_!("Connector")).split(CONNECTOR_TOOL_ITEMS).cmd("tool.connector"),
                    c("TextTool", i(Base::TextA)).k("T").l(n_!("Text")).cmd("tool.text"),
                ]),
                Slot::Stack(&[
                    c("DrawingToolsMenu", i(Base::Rect)).k("D").l(n_!("Drawing Tools")).split(DRAWING_TOOLS).cmd("tool.rectangle"),
                    c("ConnectionPointTool", i(Base::Dot)).k("K").l(n_!("Connection Point")).menu(CONNECTION_POINT_ITEMS),
                    c("TextBlockTool", i(Base::TextBlock)).k("B").l(n_!("Text Block")).cmd("tool.text_block"),
                ]),
            ],
        )
        .k("ZO"),
        g(
            "GroupShapeStyles",
            n_!("Shape Styles"),
            true,
            i(Base::Swatches),
            &[
                Slot::Big(
                    c("ShapeStylesGallery", i(Base::Swatches))
                        .k("SS")
                        .l(n_!("Quick Styles"))
                        .cmd("format.quickStyle")
                        .menu(STYLES_ITEMS)
                        .body(Body::QuickStyles),
                ),
                Slot::Stack(&[
                    c("FillColorGallery", i(Base::Bucket))
                        .k("I")
                        .l(n_!("Fill"))
                        .menu(FILL_ITEMS)
                        .cmd("format.shape")
                        .palette("fill", Some(n_!("No Fill")))
                        .keyed_rows(),
                    c("LineColorGallery", i(Base::PenLine))
                        .k("L")
                        // i18n: The menu beside Fill and Effects: the colour, the weight and the dashes of a shape's outline and of a line.
                        .l(n_!("Line"))
                        .menu(LINE_ITEMS)
                        .cmd("format.shape")
                        .palette("line", Some(n_!("No Line")))
                        .keyed_rows(),
                    c("ShapeEffectsMenu", i(Base::Shadow)).k("SE").l(n_!("Effects")).menu(EFFECT_ITEMS),
                ]),
            ],
        )
        .k("ZY")
        .launch(
            c("ObjectFormatDialog", i(Base::Swatches))
                .k("SP")
                .l(n_!("Format Object"))
                .cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
        ),
        g(
            "GroupArrange",
            n_!("Arrange"),
            true,
            i(Base::Align),
            &[
                Slot::Big(c("AlignGallery", i(Base::Align)).k("AS").l(n_!("Align")).menu(ALIGN_ITEMS)),
                Slot::Big(c("PositionMenu", i(Base::Move)).k("O").l(n_!("Position")).menu(POSITION_ITEMS)),
                Slot::Stack(&[
                    c("ObjectBringToFrontMenu", i(Base::Front)).k("AF").g(n_!("Bring to Front")).menu(FRONT_ITEMS),
                    c("ObjectSendToBackMenu", i(Base::Back)).k("AE").g(n_!("Send to Back")).menu(BACK_ITEMS),
                    c("ObjectsGroupMenu", i(Base::Group)).k("AG").l(n_!("Group")).menu(GROUP_ITEMS),
                ]),
            ],
        )
        .k("ZA"),
        g(
            "GroupEditing",
            n_!("Editing"),
            true,
            i(Base::Magnifier),
            &[
                Slot::Big(c("ReplaceShape", i(Base::Swap)).k("N").l(n_!("Change Shape")).cmd("arrange.changeShape").menu(NONE).body(Body::Masters)),
                Slot::Stack(&[
                    c("FindMenu", i(Base::Magnifier)).k("FD").l(n_!("Find")).menu(FIND_ITEMS),
                    c("LayersMenu", i(Base::Layers)).k("M").l(n_!("Layers")).menu(LAYER_ITEMS),
                    c("SelectMenu", i(Base::Select)).k("E").l(n_!("Select")).menu(SELECT_ITEMS),
                ]),
            ],
        )
        .k("ZN"),
    ],
};

// -------------------------------------------------------------------------------------------------- Insert

const NEW_PAGE_ITEMS: &[Ctl] = &[
    c("BlankPageInsert", i(Base::Page).with(PLUS)).l(n_!("Blank Page")).cmd("page.add"),
    // Opens Page Setup on a new background page's draft; its OK adds the page.
    c("BackgroundPageInsert", i(Base::Page))
        .k("B")
        .l(n_!("Background Page..."))
        .cmd_with("window.pageSetup", r#"{"tab":"Page Properties","new":"background"}"#),
    c("DuplicateThisPage", i(Base::Pages)).k("D").l(n_!("Duplicate This Page")).cmd("page.duplicate"),
];
const PICTURE_ITEMS: &[Ctl] = &[
    c("PictureInsertFromFile", i(Base::Picture)).k("P").l(n_!("Pictures")).cmd("window.insertPicture"),
    c("InsertM365Picture", i(Base::Picture)).k("S").l(n_!("Stock Images")),
    c("ClipArtInsertDialog", i(Base::Picture)).k("O").l(n_!("Online Pictures")),
];
/// The rows of the Symbol menu: the symbols a drawing's text most often wants (`insert_symbol.rs`, ours: the map names the gallery and not what is in it), each sending `window.symbol`, and More Symbols.
const SYMBOL_ITEMS: &[Ctl] = &[
    c("SymbolCopyright", i(Base::Symbol)).g(n_!("\u{a9} Copyright")).cmd_with("window.symbol", r#"{"text":"\u00a9"}"#),
    c("SymbolRegistered", i(Base::Symbol)).g(n_!("\u{ae} Registered")).cmd_with("window.symbol", r#"{"text":"\u00ae"}"#),
    c("SymbolTrademark", i(Base::Symbol)).g(n_!("\u{2122} Trademark")).cmd_with("window.symbol", r#"{"text":"\u2122"}"#),
    c("SymbolDegree", i(Base::Symbol)).g(n_!("\u{b0} Degree")).cmd_with("window.symbol", r#"{"text":"\u00b0"}"#),
    c("SymbolPlusMinus", i(Base::Symbol)).g(n_!("\u{b1} Plus-Minus")).cmd_with("window.symbol", r#"{"text":"\u00b1"}"#),
    c("SymbolMultiply", i(Base::Symbol)).g(n_!("\u{d7} Multiplication")).cmd_with("window.symbol", r#"{"text":"\u00d7"}"#),
    c("SymbolDivide", i(Base::Symbol)).g(n_!("\u{f7} Division")).cmd_with("window.symbol", r#"{"text":"\u00f7"}"#),
    c("SymbolEuro", i(Base::Symbol)).g(n_!("\u{20ac} Euro")).cmd_with("window.symbol", r#"{"text":"\u20ac"}"#),
    c("SymbolPound", i(Base::Symbol)).g(n_!("\u{a3} Pound")).cmd_with("window.symbol", r#"{"text":"\u00a3"}"#),
    c("SymbolYen", i(Base::Symbol)).g(n_!("\u{a5} Yen")).cmd_with("window.symbol", r#"{"text":"\u00a5"}"#),
    c("SymbolSection", i(Base::Symbol)).g(n_!("\u{a7} Section")).cmd_with("window.symbol", r#"{"text":"\u00a7"}"#),
    c("SymbolBullet", i(Base::Symbol)).g(n_!("\u{2022} Bullet")).cmd_with("window.symbol", r#"{"text":"\u2022"}"#),
    c("SymbolEllipsis", i(Base::Symbol)).g(n_!("\u{2026} Ellipsis")).cmd_with("window.symbol", r#"{"text":"\u2026"}"#),
    c("SymbolOmega", i(Base::Symbol)).g(n_!("\u{3a9} Omega")).cmd_with("window.symbol", r#"{"text":"\u03a9"}"#),
    c("SymbolAlmostEqual", i(Base::Symbol)).g(n_!("\u{2248} Almost Equal")).cmd_with("window.symbol", r#"{"text":"\u2248"}"#),
    c("SymbolsDialog", i(Base::Symbol)).g(n_!("More Symbols")).cmd("window.symbols"),
];
const TEXT_BOX_ITEMS: &[Ctl] = &[
    c("TextBoxInsertHorizontal", i(Base::TextBlock)).l(n_!("Draw Horizontal Text Box")).cmd("tool.text"),
    c("TextBoxInsertVertical", i(Base::TextBlock)).k("V").l(n_!("Vertical Text Box")).cmd("tool.vertical_text"),
];

static INSERT: Tab = Tab {
    id: "TabInsert",
    // i18n: The name of the tab whose controls put things into the drawing.
    label: nc_!("ribbon.tab", "Insert"),
    key: "N",
    groups: &[
        g(
            "GroupInsertPages",
            n_!("Pages"),
            true,
            i(Base::Page),
            &[Slot::Big(c("BlankPageInsertMenu", i(Base::Page).with(PLUS)).k("N1").l(n_!("New Page")).split(NEW_PAGE_ITEMS).cmd("page.add"))],
        )
        .k("ZP"),
        g(
            "GroupInsertIllustrations",
            n_!("Illustrations"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(c("FlyoutAnchorInsertPictures", i(Base::Picture)).k("P").l(n_!("Pictures")).menu(PICTURE_ITEMS)),
                Slot::Big(c("IconInsertFromFile", i(Base::Star)).k("NS").l(n_!("Icons"))),
                Slot::Big(c("ChartInsert", i(Base::Chart)).k("C").l(n_!("Chart"))),
                Slot::Big(c("CadDrawing", i(Base::Ruler)).k("D").l(n_!("CAD Drawing"))),
            ],
        )
        .k("ZI"),
        g(
            "GroupDiagramParts",
            n_!("Diagram Parts"),
            true,
            i(Base::Container),
            &[
                Slot::Big(
                    c("ContainerGallery", i(Base::Container))
                        .k("O")
                        .l(n_!("Container"))
                        .cmd("window.containerAdd")
                        .menu(NONE)
                        .body(Body::ContainerStyles),
                ),
                // i18n: A drawn label with a line to the shape it speaks of; the button opens the gallery of them.
                Slot::Big(c("CalloutGallery", i(Base::Callout)).k("A").l(n_!("Callout")).cmd("window.callout").menu(NONE).body(Body::Callouts)),
                Slot::Big(c("QuickConnectorTool", i(Base::Connector)).k("Q").l(n_!("Connector"))),
            ],
        )
        .k("ZD"),
        g(
            "GroupInsertLinks",
            n_!("Links"),
            true,
            i(Base::Link),
            &[Slot::Big(c("HyperlinkInsert", i(Base::Link)).k("H").l(n_!("Link")).cmd("window.hyperlinks"))],
        )
        .k("ZL"),
        g(
            "GroupTextBoxText",
            n_!("Text"),
            true,
            i(Base::TextBlock),
            &[
                Slot::Big(c("TextBoxInsertMenu", i(Base::TextBlock)).k("X").l(n_!("Text Box")).split(TEXT_BOX_ITEMS).cmd("tool.text")),
                Slot::Stack(&[
                    c("ScreenTip", i(Base::Callout)).k("S").l(n_!("ScreenTip")).cmd("window.screenTip"),
                    // i18n: A thing made by another program, put into the drawing whole.
                    c("OleObjectctInsert", i(Base::Window)).k("J").l(n_!("Object")),
                    // i18n: A field in a text: a value the program writes there, such as the date or a value of the shape data.
                    c("FieldInsert", i(Base::Mark)).k("T").l(n_!("Field")).cmd("window.field"),
                ]),
                Slot::Big(c("SymbolInsertGallery", i(Base::Symbol)).k("U").l(n_!("Symbol")).menu(SYMBOL_ITEMS)),
            ],
        )
        .k("ZT"),
    ],
};

// ---------------------------------------------------------------------------------------------------- Draw

static DRAW: Tab = Tab {
    id: "TabDrawInk",
    // i18n: The name of the tab for drawing by hand with a pen.
    label: n_!("Draw"),
    key: "JI",
    groups: &[
        g(
            "GroupWrite",
            n_!("Tools"),
            true,
            i(Base::Pencil),
            &[
                Slot::Big(c("DrawSelectTool", i(Base::Select)).k("P").l(n_!("Select"))),
                Slot::Stack(&[
                    c("FingerPaintingMode", i(Base::Pointer)).k("W").l(n_!("Draw with Touch")),
                    c("InkEraser", i(Base::Pencil).with(Badge::Cross)).k("E").l(n_!("Stroke Eraser")),
                    c("LassoSelect", i(Base::Select)).k("L").l(n_!("Lasso Select")).cmd("tool.lasso_select"),
                ]),
            ],
        )
        .k("ZT"),
        g(
            "GroupPens",
            n_!("Pens"),
            true,
            i(Base::PenLine),
            &[
                Slot::Big(
                    c("PensGallery", i(Base::Pencil))
                        .k("G")
                        .l(n_!("Pens"))
                        .menu(&[c("PenAddFavorite", i(Base::Star)).k("A").l(n_!("Add Current Pen to Favorite Pens"))]),
                ),
                Slot::Stack(&[
                    c("InkColorPicker", i(Base::Palette)).k("C").l(n_!("Color")).menu(NONE),
                    c("LineThickness", i(Base::PenLine))
                        .k("T1")
                        .l(n_!("Thickness"))
                        .menu(&[c("PenPressure", i(Base::PenLine)).k("P").l(n_!("Pen Pressure"))]),
                ]),
            ],
        )
        .k("ZP"),
        g(
            "GroupDrawCreate",
            n_!("Create"),
            false,
            i(Base::Rect),
            &[Slot::Stack(&[
                c("InkShapeClose", i(Base::Freeform)).k("S").g(n_!("Close Shape")).cmd("draw.closeShape"),
                c("InkAutoCreateShapes", i(Base::Rect)).k("A").g(n_!("Auto-Create Shapes")),
                c("DrawConvertInkToGeometry", i(Base::Freeform).with(Badge::Arrow)).k("I").g(n_!("Ink to Shape")),
            ])],
        )
        .k("ZC"),
        g(
            "GroupDrawConvert",
            n_!("Convert"),
            true,
            i(Base::TextA),
            &[Slot::Big(c("DrawConvertInkToText", i(Base::TextA).with(Badge::Arrow)).k("T2").l(n_!("Ink to Text")))],
        )
        .k("ZO"),
        // **A DiaCraft extra beyond the map**: the shape operations are hard to find under Developer, Shape Design, so the Draw tab has a
        // menu of the same items ([`DRAW_OPERATIONS`]: the Developer menu's and Fit Curve), in a group of its own after Convert: it is the last group, so the row gives it up first when the
        // window is narrow. The control has an id of its own (`DrawShapeOperations`); Developer keeps `OperationsMenu`, as the map has it.
        g(
            "GroupDrawShapeOperations",
            n_!("Shape Operations"),
            false,
            i(Base::Rect),
            &[Slot::Big(c("DrawShapeOperations", i(Base::Rect)).k("O").g(n_!("Operations")).menu(DRAW_OPERATIONS))],
        )
        .k("ZS"),
    ],
};

// -------------------------------------------------------------------------------------------------- Design

/// The items of Orientation. **Their ids and captions are ours**: the map names the control and says nothing of what is in it. The row of the way the page
/// is held is marked (`page.setup`'s `orientation`).
const ORIENTATION_ITEMS: &[Ctl] = &[
    c("PageOrientationPortrait", i(Base::PagePortrait))
        .g(n_!("Portrait"))
        .cmd_with("page.orientation", r#"{"orientation":"portrait"}"#)
        .mark(Mark::Orientation("portrait")),
    c("PageOrientationLandscape", i(Base::PageLandscape))
        .g(n_!("Landscape"))
        .cmd_with("page.orientation", r#"{"orientation":"landscape"}"#)
        .mark(Mark::Orientation("landscape")),
];
/// The rows of Size under its list of named sizes. Fit to Drawing fits the page in view to its shapes (`page.fit_to_drawing`); More Page Sizes
/// opens Page Setup on its Page Size tab.
const FIT_ITEMS: &[Ctl] = &[
    c("PageFitToDrawing", i(Base::Fit)).k("F").l(n_!("Fit to Drawing")).cmd("page.fit_to_drawing"),
    c("MorePageSizes", i(Base::Page)).k("M").l(n_!("More Page Sizes...")).cmd_with("window.pageSetup", r#"{"tab":"Page Size"}"#),
];
/// The row under Change Style's tiles (the id is the map's): **Apply Automatic Layouts to Shape Styles**, a check item checked when the window
/// opens. The mark is the window's own (provisional), and a family chosen sends it as `orgchart.change_family`'s `layout` (`org_ui.rs`).
const ORG_FAMILY_ITEMS: &[Ctl] =
    &[c("LayoutApplyToShapeStyle", i(Base::Swap)).l(n_!("Apply Automatic Layouts to Shape Styles")).check().cmd("window.orgChartAutoLayout")];
/// The rows under the Themes gallery's tiles. No Theme is ours (names it and the map has no id for it): it sends `theme.apply` with `none`.
/// Apply Theme to New Shapes is the person's setting (`theme.apply_to_new_shapes`): the box shows it, and a press sends the other state.
const THEME_TILES: &[Ctl] = &[
    c("ThemeNone", i(Base::Square)).g(n_!("No Theme")).cmd_with("theme.apply", r#"{"theme":"none"}"#).mark(Mark::NoTheme),
    c("ThemeApplyToNewShapes", i(Base::Palette)).k("A").l(n_!("Apply Theme to New Shapes")).check().cmd("theme.apply_to_new_shapes"),
];
/// The row under the Colors menu's colour variants, the drawing's own sets and the built-in sets: New Theme Colors (`theme_colours_dialog.rs`), quiet on a page with no theme.
const COLOUR_ITEMS: &[Ctl] = &[c("ThemeColorsCreateNew", i(Base::Plus)).l(n_!("Create New Theme Colors...")).cmd("window.themeColors")];
/// The four levels of the Embellishment sub-menu: each sends `theme.embellishment` for the page on view, and the page's is marked.
const EMBELLISHMENT_ITEMS: &[Ctl] = &[
    c("EmbellishmentAutomatic", i(Base::Star))
        .l(n_!("Automatic"))
        .cmd_with("theme.embellishment", r#"{"level":"automatic"}"#)
        .mark(Mark::Embellishment("automatic")),
    c("EmbellishmentLow", i(Base::Star)).l(n_!("Low")).cmd_with("theme.embellishment", r#"{"level":"low"}"#).mark(Mark::Embellishment("low")),
    c("EmbellishmentMedium", i(Base::Star))
        .l(n_!("Medium"))
        .cmd_with("theme.embellishment", r#"{"level":"medium"}"#)
        .mark(Mark::Embellishment("medium")),
    c("EmbellishmentHigh", i(Base::Star)).l(n_!("High")).cmd_with("theme.embellishment", r#"{"level":"high"}"#).mark(Mark::Embellishment("high")),
];
/// The rows of the Variants menu: its four sub-menus.
const VARIANT_ITEMS: &[Ctl] = &[
    c("ThemeColorsGallery", i(Base::Palette)).l(n_!("Colors")).cmd("theme.color_set").menu(COLOUR_ITEMS).body(Body::VariantColours),
    c("ThemeEffectsGallery", i(Base::Shadow)).g(n_!("Effects")).cmd("theme.effects").menu(NONE).body(Body::ThemeEffects),
    c("ThemeConnectorsGallery", i(Base::Connector)).l(n_!("Connectors")).cmd("theme.connectors").menu(NONE).body(Body::ThemeConnectors),
    c("EmbellishmentGallery", i(Base::Star)).l(n_!("Embellishment")).cmd("theme.embellishment").menu(EMBELLISHMENT_ITEMS),
];
/// The rows of Connectors. The three styles style the connectors selected, and the page's default for new connectors when none is (`connector.style`;
/// the window adds `ids` and `page`, `ribbon/design.rs`); the row of the page's default is marked. Show Line Jumps is the page's check box
/// (`connector.line_jumps`, which the window sends with the state the page is not in).
const CONNECTOR_ITEMS: &[Ctl] = &[
    c("ConnectorRightAngle", i(Base::Connector))
        .k("R")
        .l(n_!("Right Angle"))
        .cmd_with("connector.style", r#"{"style":"right_angle"}"#)
        .mark(Mark::ConnectorStyle("right_angle")),
    c("ConnectorStraightLines", i(Base::Line))
        .k("S")
        .l(n_!("Straight Lines"))
        .cmd_with("connector.style", r#"{"style":"straight"}"#)
        .mark(Mark::ConnectorStyle("straight")),
    c("ConnectorCurvedLines", i(Base::Arc))
        .k("C")
        .l(n_!("Curved Lines"))
        .cmd_with("connector.style", r#"{"style":"curved"}"#)
        .mark(Mark::ConnectorStyle("curved")),
    c("ConnectorShowLineJumps", i(Base::Freeform)).k("J").l(n_!("Show Line Jumps")).check().cmd_with("connector.line_jumps", r#"{"show":true}"#),
];

static DESIGN: Tab = Tab {
    id: "TabDesign",
    // i18n: The name of the tab that holds the page's setup, the themes and the backgrounds.
    label: n_!("Design"),
    key: "G",
    groups: &[
        g(
            "GroupPrintPreviewPageSetup",
            n_!("Page Setup"),
            true,
            i(Base::Page),
            &[
                Slot::Big(c("PageOrientation", i(Base::PagePortrait)).k("O").l(n_!("Orientation")).menu(ORIENTATION_ITEMS)),
                // i18n: The size of the page. The group that sizes a container has the same name.
                Slot::Big(c("PageSize", i(Base::Resize)).k("SZ").l(n_!("Size")).menu(FIT_ITEMS).body(Body::PageSizes)),
                Slot::Big(c("AutoSizePage", i(Base::Fit)).k("A").l(n_!("Auto Size")).cmd("page.auto_size").press(Press::AutoSize)),
            ],
        )
        .k("ZS")
        .launch(c("PageSetupDialog", i(Base::Page)).k("SP").l(n_!("Page Setup")).cmd_with("window.pageSetup", r#"{"tab":"Page Size"}"#)),
        g(
            "GroupThemes",
            n_!("Themes"),
            true,
            i(Base::Palette),
            &[Slot::Gallery(c("ThemesGallery", i(Base::Palette)).k("H").g(n_!("Themes")).cmd("theme.apply").body(Body::Themes).gallery(THEME_TILES))],
        )
        .k("ZT"),
        g(
            "GroupThemeVariants",
            n_!("Variants"),
            true,
            i(Base::Palette),
            &[Slot::Gallery(
                c("ThemeVariantsGallery", i(Base::Swatches))
                    .k("V")
                    .l(n_!("Variants"))
                    .cmd("theme.variant")
                    .body(Body::Variants)
                    .gallery(VARIANT_ITEMS),
            )],
        )
        .k("ZP"),
        g(
            "GroupBackgrounds",
            n_!("Backgrounds"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(
                    c("BackgroundsGallery", i(Base::Picture))
                        .k("B")
                        .l(n_!("Backgrounds"))
                        .cmd("page.design_background")
                        // Background Color opens the Fill menu's palette beside its row, with no No Fill.
                        .menu(&[c("BackgroundColor", i(Base::Bucket))
                            .k("B")
                            .l(n_!("Background Color"))
                            .cmd("format.backgroundColor")
                            .palette("background_color", None)])
                        .body(Body::PageBackgrounds),
                ),
                Slot::Big(
                    c("BordersAndTitlesGallery", i(Base::Table))
                        .k("D")
                        .l(n_!("Borders & Titles"))
                        .cmd("page.design_border")
                        .menu(NONE)
                        .body(Body::PageBorders),
                ),
            ],
        )
        .k("ZB")
        .launch(c("PageSetupPageDialog", i(Base::Page)).k("SB").l(n_!("Page Setup")).cmd_with("window.pageSetup", r#"{"tab":"Page Properties"}"#)),
        g(
            "GroupLayoutRouting",
            n_!("Layout"),
            true,
            i(Base::Connector),
            &[
                Slot::Big(
                    c("PageRelayoutGallery", i(Base::Swap))
                        .k("R")
                        .l(n_!("Re-Layout Page"))
                        .cmd("window.relayout")
                        .menu(&[c("LayoutMoreOptions", i(Base::Gear)).k("M").l(n_!("More Layout Options...")).cmd("window.relayoutOptions")])
                        .body(Body::Layouts),
                ),
                Slot::Big(c("ConnectorsGallery", i(Base::Connector)).k("C").l(n_!("Connectors")).menu(CONNECTOR_ITEMS)),
            ],
        )
        .k("ZL")
        .launch(
            c("PageSetupLayoutAndRoutingDialog", i(Base::Connector))
                .k("LR")
                .l(n_!("Layout & Routing"))
                .cmd_with("window.pageSetup", r#"{"tab":"Layout and Routing"}"#),
        ),
    ],
};

// ---------------------------------------------------------------------------------------------------- Data

/// The menu of Refresh All: Refresh All, Refresh Data... and the check item Autolink After Refresh (the caption the spec gives; its id is ours).
const REFRESH_ITEMS: &[Ctl] = &[
    c("DataRefreshAllDialog", i(Base::Refresh)).g(n_!("Refresh All")).cmd("window.refreshAll"),
    c("DataRefreshDialog", i(Base::Refresh)).k("D").l(n_!("Refresh Data...")).cmd("window.refreshData"),
    c("DataAutolinkAfterRefresh", i(Base::Refresh)).k("L").g(n_!("Autolink After Refresh")).check().cmd("window.autolinkAfterRefresh"),
];
/// Insert Legend (`data-graphics.md`): Horizontal lays the field containers of the legend side by side and Vertical one under the next (`data_graphic.legend`). The KeyTips are the spec's.
const LEGEND_ITEMS: &[Ctl] = &[
    c("LegendInsertHorizontal", i(Base::Table)).k("H").g(n_!("Horizontal")).cmd_with("data_graphic.legend", r#"{"direction":"horizontal"}"#),
    c("LegendInsertVertical", i(Base::Table)).k("V").g(n_!("Vertical")).cmd_with("data_graphic.legend", r#"{"direction":"vertical"}"#),
];
/// The rows of Advanced Data Graphics under the gallery's tiles: the two dialogs and the drawing's own Apply after Linking Data to Shapes (`data_graphic.after_link`).
/// The captions are the spec's.
const ADV_GRAPHICS: &[Ctl] = &[
    c("DataGraphicCreateNew", i(Base::Chart).with(PLUS)).k("C").l(n_!("Create New Data Graphic...")).cmd("window.newDataGraphic"),
    c("DataGraphicEdit", i(Base::Chart)).k("E").l(n_!("Edit Data Graphic...")).cmd("window.editDataGraphic"),
    c("DataGraphicApplyAfterLinkingData", i(Base::Chart)).k("A").l(n_!("Apply after Linking Data to Shapes")).check().cmd("data_graphic.after_link"),
];

/// The choices of Position (`data-graphics.md`): the six presets, then the submenus Horizontal and Vertical (`POSITION_HORIZONTAL`, `POSITION_VERTICAL`). Each choice
/// moves the items of the field highlighted in Data Graphic Fields (`window.dataGraphicPosition`, `panes/data_graphic_fields.rs`). The ids are ours. A preset gives both sides of
/// the item's own position at once.
const DATA_POSITION_ITEMS: &[Ctl] = &[
    c("DataGraphicPositionAboveLeft", i(Base::Move))
        .g(n_!("Above shape, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"above"}"#),
    c("DataGraphicPositionBelowLeft", i(Base::Move))
        .g(n_!("Below shape, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"below"}"#),
    c("DataGraphicPositionTopFarRight", i(Base::Move))
        .g(n_!("Top, far right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right","vertical":"top"}"#),
    c("DataGraphicPositionBottomFarRight", i(Base::Move))
        .g(n_!("Bottom, far right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right","vertical":"bottom"}"#),
    c("DataGraphicPositionTopLeft", i(Base::Move))
        .g(n_!("Top, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"top"}"#),
    c("DataGraphicPositionTopRight", i(Base::Move))
        .g(n_!("Top, right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right","vertical":"top"}"#),
    c("DataGraphicPositionHorizontal", i(Base::Move)).g(n_!("Horizontal")).menu(POSITION_HORIZONTAL),
    c("DataGraphicPositionVertical", i(Base::Move)).g(n_!("Vertical")).menu(POSITION_VERTICAL),
];
/// The seven places of Horizontal, left to right (ours until the reference's order is read).
const POSITION_HORIZONTAL: &[Ctl] = &[
    c("DataGraphicPositionFarLeft", i(Base::Move)).g(n_!("Far Left")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_left"}"#),
    c("DataGraphicPositionLeftEdge", i(Base::Move)).g(n_!("Left Edge")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left_edge"}"#),
    c("DataGraphicPositionLeft", i(Base::Move)).g(n_!("Left")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left"}"#),
    c("DataGraphicPositionCenter", i(Base::Move))
        // i18n: A place in a list: the data graphic stands at the centre of its shape, between Left and Right.
        .g(nc_!("ribbon.data-graphic", "Center"))
        .of("ribbon.data-graphic")
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"center"}"#),
    c("DataGraphicPositionRight", i(Base::Move)).g(n_!("Right")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right"}"#),
    c("DataGraphicPositionRightEdge", i(Base::Move)).g(n_!("Right Edge")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right_edge"}"#),
    c("DataGraphicPositionFarRight", i(Base::Move)).g(n_!("Far Right")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right"}"#),
];
/// The seven places of Vertical, top to bottom (ours until the reference's order is read).
const POSITION_VERTICAL: &[Ctl] = &[
    c("DataGraphicPositionAbove", i(Base::Move)).g(n_!("Above Shape")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"above"}"#),
    c("DataGraphicPositionTopEdge", i(Base::Move)).g(n_!("Top Edge")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"top_edge"}"#),
    c("DataGraphicPositionTop", i(Base::Move)).g(n_!("Top")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"top"}"#),
    c("DataGraphicPositionMiddle", i(Base::Move)).g(n_!("Middle")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"middle"}"#),
    c("DataGraphicPositionBottom", i(Base::Move)).g(n_!("Bottom")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"bottom"}"#),
    c("DataGraphicPositionBottomEdge", i(Base::Move)).g(n_!("Bottom Edge")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"bottom_edge"}"#),
    c("DataGraphicPositionBelow", i(Base::Move)).g(n_!("Below Shape")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"below"}"#),
];

static DATA: Tab = Tab {
    id: "TabData",
    label: n_!("Data"),
    key: "A",
    groups: &[
        g(
            "GroupCreateFromData",
            n_!("Create from Data"),
            true,
            i(Base::Database),
            // i18n: A button that makes a diagram from data, and the name of the group whose buttons make shapes of what was drawn.
            &[Slot::Big(c("AttachDataSource", i(Base::Database).with(PLUS)).k("C3").l(n_!("Create")))],
        )
        .k("ZC"),
        g(
            "GroupExternalData",
            n_!("External Data"),
            true,
            i(Base::Database),
            &[
                Slot::Big(c("QuickDataLinkDataToShapes", i(Base::Table).with(Badge::Arrow)).k("Q").l(n_!("Quick Import")).cmd("window.quickImport")),
                Slot::Big(c("DataLinkDataToShapes", i(Base::Table).with(Badge::Arrow)).k("I1").l(n_!("Custom Import")).cmd("window.dataSelector")),
                Slot::Big(c("RefreshMenu", i(Base::Refresh)).k("R").l(n_!("Refresh All")).split(REFRESH_ITEMS).cmd("window.refreshAll")),
            ],
        )
        .k("ZE"),
        g(
            "GroupDataGraphics",
            n_!("Data Graphics"),
            true,
            i(Base::Chart),
            &[
                Slot::Big(
                    c("DataGraphicCalloutsGallery", i(Base::Chart))
                        .k("D1")
                        .l(n_!("Data Graphics"))
                        .cmd("data_graphic.apply")
                        .menu(&[c("MoreDataGraphics", i(Base::Chart)).g(n_!("More Data Graphics")).cmd("window.newDataGraphic")])
                        .body(Body::DataGraphics),
                ),
                Slot::Big(c("DataGraphicPosition", i(Base::Move)).k("Y").l(n_!("Position")).menu(DATA_POSITION_ITEMS)),
                Slot::Big(c("DataGraphicsConfigure", i(Base::Gear)).k("C1").l(n_!("Configure")).cmd("window.dataGraphicConfigure")),
                Slot::Big(c("SmartSpace", i(Base::Align)).k("S").l(n_!("Auto Space")).cmd("window.autoSpace")),
            ],
        )
        .k("ZG"),
        g(
            "GroupDisplayData",
            n_!("Display Data"),
            true,
            i(Base::Table),
            &[Slot::Big(c("LegendInsertGallery", i(Base::Table)).k("I2").l(n_!("Insert Legend")).menu(LEGEND_ITEMS))],
        )
        .k("ZD"),
        g(
            "GroupDataShowHide",
            n_!("Show/Hide"),
            true,
            i(Base::Eye),
            &[Slot::Stack(&[
                c("ShapeDataWindow", i(Base::Window)).k("H").l(n_!("Shape Data Window")).check().cmd_with("window.pane", r#"{"pane":"shape_data"}"#),
                c("ExternalDataWindow", i(Base::Window)).k("E").l(n_!("External Data Window")).check().cmd("window.externalData"),
                c("DataOptionsPane", i(Base::Window))
                    .k("F")
                    .l(n_!("Data Graphic Fields"))
                    .check()
                    .cmd_with("window.pane", r#"{"pane":"data_graphic_fields"}"#),
            ])],
        )
        .k("ZS"),
        g(
            "GroupAdvancedDataLinking",
            n_!("Advanced Data Linking"),
            true,
            i(Base::Link),
            &[
                Slot::Big(c("DataAutomaticallyLink", i(Base::Link)).k("C2").l(n_!("Link Data")).cmd("window.linkData")),
                Slot::Big(
                    c("DataGraphicsGallery", i(Base::Chart)).k("D2").l(n_!("Advanced Data Graphics")).menu(ADV_GRAPHICS).body(Body::DataGraphics),
                ),
            ],
        )
        .k("ZA"),
    ],
};

// -------------------------------------------------------------------------------------------------- Process

const LINK_EXISTING: &[Ctl] = &[
    c("SubprocessBrowseToOtherDocument", i(Base::FolderOpen)).k("B").l(n_!("Browse to Other Document")),
    c("SubprocessEditLink", i(Base::Link)).k("L").l(n_!("Edit Link")),
];
const CHECK_ITEMS: &[Ctl] = &[
    c("DiagramCheck", i(Base::Spelling)).l(n_!("Check Diagram")).cmd("window.checkDiagram"),
    c("RulesToCheck", i(Base::Gear)).k("R").l(n_!("Rules to Check")).cmd("process.rule_sets").menu(NONE).body(Body::RuleSets),
    c("RulesImportFrom", i(Base::FolderOpen)).k("M").l(n_!("Import Rules From")).cmd("process.import_rules").menu(NONE).body(Body::RuleSources),
];
const IGNORE_ITEMS: &[Ctl] = &[
    c("IgnoreThisIssue", i(Base::Eye)).l(n_!("Ignore This Issue")).cmd_with("window.ignoreIssue", r#"{"rule":false,"on":true}"#),
    c("IgnoreRule", i(Base::Eye)).l(n_!("Ignore Rule")).cmd_with("window.ignoreIssue", r#"{"rule":true,"on":true}"#),
    c("StopIgnoringThisIssue", i(Base::Eye)).l(n_!("Stop Ignoring This Issue")).cmd_with("window.ignoreIssue", r#"{"rule":false,"on":false}"#),
    c("StopIgnoringRule", i(Base::Eye)).l(n_!("Stop Ignoring Rule")).cmd_with("window.ignoreIssue", r#"{"rule":true,"on":false}"#),
    c("ShowIgnoredIssues", i(Base::Eye)).l(n_!("Show Ignored Issues")).cmd("window.showIgnoredIssues"),
];

static PROCESS: Tab = Tab {
    id: "TabProcess",
    // i18n: The name of the tab with the tools for process diagrams.
    label: n_!("Process"),
    key: "P",
    groups: &[
        g(
            "GroupSubProcess",
            n_!("Subprocess"),
            true,
            i(Base::Pages),
            &[
                Slot::Big(c("SubprocessCreateNew", i(Base::Page).with(PLUS)).k("N").l(n_!("Create New"))),
                Slot::Big(c("SubprocessLinkToExisting", i(Base::Link)).k("L").l(n_!("Link to Existing")).menu(LINK_EXISTING)),
                Slot::Big(c("SubprocessCreateFromSelection", i(Base::Select)).k("S").l(n_!("Create from Selection"))),
            ],
        )
        .k("ZS"),
        g(
            "GroupDiagramValidation",
            n_!("Diagram Validation"),
            true,
            i(Base::Spelling),
            &[
                Slot::Big(c("DiagramCheckMenu", i(Base::Spelling)).k("D").l(n_!("Check Diagram")).cmd("window.checkDiagram").split(CHECK_ITEMS)),
                Slot::Big(c("IgnoreThisIssueMenu", i(Base::Eye)).k("I").g(n_!("Ignore This Issue")).menu(IGNORE_ITEMS)),
                Slot::Big(c("IssuesWindow", i(Base::Window)).k("W").l(n_!("Issues Window")).check().cmd_with("window.pane", r#"{"pane":"issues"}"#)),
            ],
        )
        .k("ZV"),
        g(
            "GroupSharepointWorkflow",
            n_!("SharePoint Workflow"),
            true,
            i(Base::Globe),
            &[
                Slot::Stack(&[
                    c("SharePointWorkflowImport", i(Base::FolderOpen)).k("P").l(n_!("Import")),
                    // i18n: A button that writes data out for another program, and the name of a group of such buttons.
                    c("SharePointWorkflowExport", i(Base::Save)).k("E").l(n_!("Export")),
                ]),
                Slot::Stack(&[
                    c("CreateStageViewDiagram", i(Base::Page)).k("T").l(n_!("Stage Outline")),
                    c("CreateWorkflowDiagram", i(Base::Page)).k("O").l(n_!("Create Workflow")),
                ]),
            ],
        )
        .k("ZW"),
        g(
            "GroupExport",
            n_!("Export"),
            true,
            i(Base::Save),
            // i18n: Word is the name of another program and stays as it is.
            &[Slot::Big(c("ExportToWord", i(Base::Page).with(Badge::Arrow)).k("R").l(n_!("Word")))],
        )
        .k("ZE"),
    ],
};

// -------------------------------------------------------------------------------------------------- Review

const LANGUAGE_ITEMS: &[Ctl] = &[
    c("SetLanguage", i(Base::Globe)).k("L").l(n_!("Set Proofing Language...")).cmd("window.language"),
    c("LanguagePreferences", i(Base::Gear)).k("P").l(n_!("Language Preferences...")).cmd("window.languagePreferences"),
];
/// The menu under the arrow of the Comments Pane split button: the pane, and the comments' markers on the page, each with a tick
/// while it shows. Previous and Next are buttons of the pane and not of this menu.
const COMMENT_ITEMS: &[Ctl] = &[
    c("CommentingPane", i(Base::Bubble)).l(n_!("Comments Pane")).check().cmd_with("window.pane", r#"{"pane":"comments"}"#),
    c("ShowTags", i(Base::Bubble)).k("G").l(n_!("Reveal Tags")).check().cmd("comment.markers"),
];

static REVIEW: Tab = Tab {
    id: "TabReviewWord",
    // i18n: The name of the tab with proofing, language and comments.
    label: n_!("Review"),
    key: "R",
    groups: &[
        g(
            "GroupProofing",
            n_!("Proofing"),
            true,
            i(Base::Spelling),
            &[
                Slot::Big(c("Spelling", i(Base::Spelling)).k("S").l(n_!("Spelling")).cmd("window.spelling")),
                Slot::Stack(&[c("ResearchPane", i(Base::Book)).k("R").g(n_!("Research")), c("Thesaurus", i(Base::Book)).k("E").l(n_!("Thesaurus"))]),
            ],
        )
        .k("ZP"),
        g(
            "GroupAccessibility",
            n_!("Accessibility"),
            true,
            i(Base::Eye),
            &[Slot::Big(
                c("AccessibilityChecker", i(Base::Eye).with(Badge::Check))
                    .k("A")
                    .l(n_!("Check Accessibility"))
                    .cmd_with("window.pane", r#"{"pane":"accessibility","shown":true}"#),
            )],
        )
        .k("ZA"),
        g(
            "GroupLanguage",
            n_!("Language"),
            true,
            i(Base::Globe),
            &[
                Slot::Big(c("Translate", i(Base::Globe)).k("T").g(n_!("Translate"))),
                Slot::Big(c("LanguageCommands", i(Base::Globe)).k("U").l(n_!("Language")).menu(LANGUAGE_ITEMS)),
            ],
        )
        .k("ZL"),
        g(
            "GroupComments",
            n_!("Comments"),
            true,
            i(Base::Bubble),
            &[
                Slot::Big(c("ReviewNewComment", i(Base::Bubble).with(PLUS)).k("C").l(n_!("New Comment")).cmd("window.newComment")),
                Slot::Big(
                    c("CommentsPaneSplitButton", i(Base::Bubble))
                        .k("P")
                        .l(n_!("Comments Pane"))
                        .split(COMMENT_ITEMS)
                        .cmd_with("window.pane", r#"{"pane":"comments"}"#),
                ),
            ],
        )
        .k("ZC"),
        g(
            "GroupReports",
            n_!("Reports"),
            true,
            i(Base::Table),
            &[Slot::Big(c("ShapeReports", i(Base::Table)).k("O").l(n_!("Shape Reports")).cmd("window.shapeReports"))],
        )
        .k("ZR"),
        // DiaCraft's own: the reference's Review tab has no control that compares two drawings.
        g(
            "GroupCompare",
            n_!("Compare"),
            true,
            i(Base::Swap),
            &[Slot::Big(c("CompareDrawings", i(Base::Swap)).k("D").l(n_!("Compare Drawings")).cmd("window.compareDrawings"))],
        )
        .k("ZD"),
    ],
};

// ---------------------------------------------------------------------------------------------------- View

const TASK_PANES: &[Ctl] = &[
    c("ShapesWindow", i(Base::Window)).k("S").l(n_!("Shapes")).check().cmd("window.shapes"),
    c("ShapeDataWindowShowHide", i(Base::Window)).k("H").l(n_!("Shape Data")).check().cmd_with("window.pane", r#"{"pane":"shape_data"}"#),
    c("PanAndZoomWindow", i(Base::Window)).k("P").l(n_!("Pan & Zoom")).check().cmd_with("window.pane", r#"{"pane":"pan_zoom"}"#),
    c("SizeAndPositionWindow", i(Base::Window)).k("O").l(n_!("Size & Position")).check().cmd_with("window.pane", r#"{"pane":"size_position"}"#),
    c("DiagramNavigationPane", i(Base::Window)).k("N").l(n_!("Navigation")).check(),
];
/// The rows under the list of windows in Switch Windows: Close Window is DiaCraft's, for closing the window in front without a pointer.
const SWITCH_WINDOWS: &[Ctl] =
    &[c("WindowsMenuLine", i(Base::Line)).separator(), c("WindowCloseWindow", i(Base::Window)).g(n_!("Close Window")).cmd("window.closeView")];

static VIEW: Tab = Tab {
    id: "TabView",
    label: n_!("View"),
    key: "W",
    groups: &[
        // The map gives this group the one control, PowerPoint. Picture is ours (no id of the map, a caption of ours): it opens the same
        // dialog as Export in the File view and writes the page on view as a PNG, an SVG or a PDF.
        g(
            "GroupViewExport",
            n_!("Export"),
            true,
            i(Base::Save),
            &[
                Slot::Big(c("ExportPicture", i(Base::Picture).with(Badge::Arrow)).k("PI").g(n_!("Picture")).cmd("file.export")),
                // i18n: PowerPoint is the name of another program and stays as it is.
                Slot::Big(c("ExportToPowerPoint", i(Base::Page).with(Badge::Arrow)).k("PP").g(n_!("PowerPoint"))),
            ],
        )
        .k("ZE"),
        // Presentation Mode (`presentation.rs`): the drawing's pages one at a time, full screen, F5. Full Screen is ours: the browser
        // version's own full screen, which asks the browser for the keys it keeps (`page_host.rs`); the map has no such control, and it is another thing than Presentation Mode
        // Neither starts the other. On the desktop the Full Screen control cannot run, and says why.
        g(
            "GroupDocumentViews",
            n_!("Views"),
            true,
            i(Base::Play),
            &[
                Slot::Big(c("ViewFullScreenView", i(Base::Play)).k("S").l(n_!("Presentation Mode")).cmd("window.presentation")),
                Slot::Stack(&[c("BrowserFullScreen", i(Base::Resize)).k("U").g(n_!("Full Screen")).check().cmd("window.fullScreen")]),
            ],
        )
        .k("ZV"),
        g(
            "GroupViewShowHide",
            // i18n: The name of the group of check boxes that show the ruler, the grid, the guides and the like.
            n_!("Show"),
            true,
            i(Base::Eye),
            &[
                Slot::Stack(&[
                    c("ShowRuler", i(Base::Ruler)).k("R").l(n_!("Ruler")).check().cmd("view.rulers"),
                    // i18n: The grid of the page: a check box shows it, and a menu of the page sets it.
                    c("ShowGrid", i(Base::Grid)).k("G").l(n_!("Grid")).check().cmd("view.grid"),
                    c("ShowPageBreaks", i(Base::Page)).k("B").l(n_!("Page Breaks")).check().cmd("view.pageBreaks"),
                ]),
                Slot::Stack(&[
                    c("ShowGuides", i(Base::Line)).k("H").l(n_!("Guides")).check().cmd("view.guides"),
                    c("TaskPanesMenu", i(Base::Window)).k("V").l(n_!("Task Panes")).menu(TASK_PANES),
                ]),
            ],
        )
        .k("ZS")
        // The launcher opens the Ruler & Grid dialog (`ruler_grid_dialog.rs`).
        .launch(c("RulerAndGridDialog", i(Base::Ruler)).k("L").l(n_!("Ruler & Grid")).cmd("window.rulerGrid")),
        g(
            "GroupZoom",
            n_!("Zoom"),
            true,
            i(Base::Magnifier),
            &[
                // Opens the Zoom dialog (`zoom_dialog.rs`).
                Slot::Big(c("ZoomDialog", i(Base::Magnifier)).k("Q").l(n_!("Zoom")).cmd("window.zoomDialog")),
                Slot::Big(c("ZoomFitToWindow", i(Base::Fit)).k("F").g(n_!("Fit to Window")).cmd("view.fitPage")),
                Slot::Big(c("ZoomPageWidth", i(Base::Resize)).k("I").g(n_!("Page Width")).cmd("view.fitWidth")),
            ],
        )
        .k("ZZ"),
        // Dynamic Grid is the document's `dynamic_grid` (`snap.set`; a press sends the option the other way from how the document has it, so
        // the `true` here only names the option); AutoConnect is the drawing's box (`autoconnect.set`: the arrows on a shape the pointer rests on); Connection Points is
        // the window's own (`view.connectionPoints`, read from the file's drawing window); the launcher opens the Snap & Glue dialog.
        // The second column is **DiaCraft's own addition, beside the dialog** (the desktop reference application has no Snap box on its View tab, only its
        // web application does): Snap is the dialog's Snap switch and Snap to Grid its Snap to > Grid box, each the document's own option
        // (`snap`, `grid`) read and sent the same way Dynamic Grid is. The ids are the map's names of the commands that are off its ribbon (`SnapToggle`,
        // `SnapToGrid`); the captions are ours.
        g(
            "GroupVisualAids",
            n_!("Visual Aids"),
            true,
            i(Base::Magnet),
            &[
                Slot::Stack(&[
                    c("DynamicGrid", i(Base::Grid)).k("D").l(n_!("Dynamic Grid")).check().cmd_with("snap.set", r#"{"dynamic_grid":true}"#),
                    c("AutoConnect", i(Base::Connector)).k("C").l(n_!("AutoConnect")).check().cmd("view.autoConnect"),
                    c("ConnectionPoints", i(Base::Dot)).k("T").l(n_!("Connection Points")).check().cmd("view.connectionPoints"),
                ]),
                Slot::Stack(&[
                    // i18n: A check box: a shape that is moved is pulled to the grid, the guides and other shapes.
                    c("SnapToggle", i(Base::Magnet)).k("M").g(n_!("Snap")).check().cmd_with("snap.set", r#"{"snap":true}"#),
                    c("SnapToGrid", i(Base::Grid)).k("X").g(n_!("Snap to Grid")).check().cmd_with("snap.set", r#"{"grid":true}"#),
                ]),
            ],
        )
        .k("ZA")
        .launch(c("SnapAndGlueDialog", i(Base::Magnet)).k("K").l(n_!("Snap & Glue")).cmd_with("window.snapGlue", r#"{"tab":"General"}"#)),
        g(
            "GroupWindow",
            n_!("Window"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("WindowNew", i(Base::Window).with(PLUS)).k("N").l(n_!("New Window")).cmd("window.newView")),
                Slot::Big(c("WindowsArrangeAll", i(Base::Window)).k("A").l(n_!("Arrange All"))),
                Slot::Big(c("WindowsCascade", i(Base::Pages)).k("E").l(n_!("Cascade"))),
                Slot::Big(
                    c("WindowSwitchWindowsMenuWord", i(Base::Window))
                        .k("W")
                        .l(n_!("Switch Windows"))
                        .cmd("window.showView")
                        .menu(SWITCH_WINDOWS)
                        .body(Body::Windows),
                ),
            ],
        )
        .k("ZW"),
        g(
            "GroupMacros",
            n_!("Macros"),
            true,
            i(Base::Play),
            &[
                Slot::Big(c("MacroPlay", i(Base::Play)).k("PM").g(n_!("Macros"))),
                Slot::Big(c("AddOnsMenu", i(Base::Gear)).k("O").l(n_!("Add-Ons")).menu(ADD_ONS_ITEMS)),
            ],
        )
        .k("ZM"),
    ],
};

// ------------------------------------------------------------------------------------------------ Developer

/// The three items of Show ShapeSheet's menu: the sheet of the shape selected, of the page on view and of the document. Shape needs a shape selected (`sheet_open_verdict`).
const SHEET_ITEMS: &[Ctl] = &[
    // i18n: A row of Show ShapeSheet: the sheet of the shape selected.
    c("ShowShapeSheetShape", i(Base::Table)).l(n_!("Shape")).cmd_with("window.shapesheet", r#"{"of":"shape"}"#),
    // i18n: A row of Show ShapeSheet, the sheet of the page; also the button that adds a page.
    c("ShowShapeSheetPage", i(Base::Table)).l(n_!("Page")).cmd_with("window.shapesheet", r#"{"of":"page"}"#),
    // i18n: A row of Show ShapeSheet: the sheet of the document.
    c("ShowShapeSheetDocument", i(Base::Table)).l(n_!("Document")).cmd_with("window.shapesheet", r#"{"of":"document"}"#),
];

/// The first row of the right-click menus of a shape and of the page while the Developer tab is on: the sheet of the shape under the
/// pointer, or the page's when the click was on no shape. **The id is ours.**
pub(crate) const CANVAS_SHOW_SHEET: Ctl = c("CanvasShowShapeSheet", i(Base::Table)).l(n_!("Show ShapeSheet")).cmd_with("window.shapesheet", "{}");
/// The Operations menu: Union, Combine, Fragment, Intersect, Subtract, Join, Trim and Offset run the window's `operations.*` commands on the shapes selected
/// (Offset's row opens its dialog, `operations.offsetDialog`) and are enabled when the engine says the operation can run on them (`operations.rs`); Update Alignment Box runs
/// `operations.updateAlignmentBox` and is enabled with a shape selected. **The Developer tab's menu has the nine items the map lists** (`OperationsMenu`): Fit Curve is not among
/// them (R200 lists `FitCurve` and `FitCurveDialog` as commands that are not on the ribbon), so the tab that is ours, Draw, is where it is ([`DRAW_OPERATIONS`]).
const OPERATIONS: &[Ctl] = &[
    // i18n: Shape operation: one shape with the outline of all the shapes selected.
    c("ShapesObjectUnion", i(Base::Rect)).g(n_!("Union")).cmd("operations.union"),
    // i18n: Shape operation: one shape of the shapes selected, with a hole where they overlap.
    c("ShapesObjectCombine", i(Base::Rect)).g(n_!("Combine")).cmd("operations.combine"),
    // i18n: Shape operation: cut the shapes selected into the pieces their outlines make.
    c("ShapesObjectFragment", i(Base::Rect)).g(n_!("Fragment")).cmd("operations.fragment"),
    // i18n: Shape operation: keep only the part that all the shapes selected share.
    c("ShapesObjectIntersect", i(Base::Rect)).g(n_!("Intersect")).cmd("operations.intersect"),
    // i18n: Shape operation: take the other shapes selected away from the first one.
    c("ShapesObjectSubtract", i(Base::Rect)).g(n_!("Subtract")).cmd("operations.subtract"),
    // i18n: Shape operation: join the lines selected end to end into one path.
    c("ShapesObjectJoin", i(Base::Rect)).g(n_!("Join")).cmd("operations.join"),
    // i18n: Shape operation: cut the lines selected where they cross.
    c("ShapesObjectTrim", i(Base::Rect)).l(n_!("Trim")).cmd("operations.trim"),
    // i18n: Shape operation: draw outlines at a distance from the shape selected.
    c("ShapesObjectOffset", i(Base::Rect)).g(n_!("Offset")).cmd("operations.offsetDialog"),
    c("ShapesObjectUpdateAlignmentBox", i(Base::Rect)).g(n_!("Update Alignment Box")).cmd("operations.updateAlignmentBox"),
];

/// The Draw tab's Shape Operations menu (ours): the items of [`OPERATIONS`] and **Fit Curve** (`FitCurveDialog`, the command's id, which opens
/// the dialog, `operations.fitCurveDialog`), a DiaCraft extra beyond the reference app's ribbon, which lists it among the commands that are not on it. Both menus run the same
/// commands and are enabled alike.
const DRAW_OPERATIONS: &[Ctl] = &[
    c("ShapesObjectUnion", i(Base::Rect)).g(n_!("Union")).cmd("operations.union"),
    c("ShapesObjectCombine", i(Base::Rect)).g(n_!("Combine")).cmd("operations.combine"),
    c("ShapesObjectFragment", i(Base::Rect)).g(n_!("Fragment")).cmd("operations.fragment"),
    c("ShapesObjectIntersect", i(Base::Rect)).g(n_!("Intersect")).cmd("operations.intersect"),
    c("ShapesObjectSubtract", i(Base::Rect)).g(n_!("Subtract")).cmd("operations.subtract"),
    c("ShapesObjectJoin", i(Base::Rect)).g(n_!("Join")).cmd("operations.join"),
    c("ShapesObjectTrim", i(Base::Rect)).l(n_!("Trim")).cmd("operations.trim"),
    c("ShapesObjectOffset", i(Base::Rect)).g(n_!("Offset")).cmd("operations.offsetDialog"),
    c("FitCurveDialog", i(Base::Rect)).g(n_!("Fit Curve")).cmd("operations.fitCurveDialog"),
    c("ShapesObjectUpdateAlignmentBox", i(Base::Rect)).g(n_!("Update Alignment Box")).cmd("operations.updateAlignmentBox"),
];

/// The label of the Developer tab.
pub(crate) const DEVELOPER_TAB: &str = n_!("Developer");

static DEVELOPER: Tab = Tab {
    id: "TabDeveloper",
    label: DEVELOPER_TAB,
    key: "L",
    groups: &[
        g(
            "GroupCode",
            // i18n: The name of the Developer tab's group for macros and program code.
            n_!("Code"),
            true,
            i(Base::Gear),
            &[
                Slot::Big(c("VisualBasic", i(Base::Gear)).k("V").g(n_!("Visual Basic"))),
                Slot::Big(c("MacroPlayDeveloper", i(Base::Play)).k("PM").g(n_!("Macros"))),
                Slot::Stack(&[
                    c("MacroRecord", i(Base::Play)).k("R").l(n_!("Record Macro")),
                    c("MacroRecorderPause", i(Base::Play)).k("S").g(n_!("Pause Recording")),
                    c("MacroSecurity", i(Base::Gear)).k("AS").l(n_!("Macro Security")),
                ]),
                Slot::Stack(&[
                    c("RecorderStop", i(Base::Play)).g(n_!("Stop Recording")),
                    c("RecorderResume", i(Base::Play)).g(n_!("Resume Recording")),
                ]),
            ],
        )
        .k("ZC"),
        g("GroupAddins", n_!("Add-ins"), true, i(Base::Gear), &[Slot::Big(c("ComAddInsDialog", i(Base::Gear)).k("J").l(n_!("COM Add-ins")))]).k("ZA"),
        g(
            "GroupControls",
            n_!("Controls"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("ControlsGallery", i(Base::Window)).g(n_!("Insert")).menu(NONE)),
                Slot::Stack(&[
                    c("DesignMode", i(Base::Pencil)).k("DM").g(n_!("Design Mode")),
                    c("ControlProperties", i(Base::Table)).k("L").g(n_!("Properties")),
                    c("ViewVisualBasicCode", i(Base::Page)).k("C").g(n_!("View Code")),
                ]),
            ],
        )
        .k("ZN"),
        g(
            "GroupShapeDesign",
            n_!("Shape Design"),
            true,
            i(Base::Table),
            &[
                Slot::Big(
                    c("ShowShapeSheet", i(Base::Table)).k("H").l(n_!("Show ShapeSheet")).cmd_with("window.shapesheet", "{}").split(SHEET_ITEMS),
                ),
                Slot::Stack(&[
                    c("DeveloperDrawingTools", i(Base::Rect)).k("T").g(n_!("Drawing Tools")).split(DRAWING_TOOLS).cmd("tool.rectangle"),
                    c("OperationsMenu", i(Base::Rect)).k("O").l(n_!("Operations")).menu(OPERATIONS),
                    c("ObjectsGroupMenu", i(Base::Group)).k("AG").l(n_!("Group")).menu(GROUP_ITEMS),
                ]),
                Slot::Stack(&[
                    c("ShapeName", i(Base::TextA)).k("N").l(n_!("Shape Name")),
                    c("ShapeBehavior", i(Base::Gear)).k("B").l(n_!("Behavior")).cmd("window.behavior"),
                    c("ShapeProtection", i(Base::Gear)).k("PR").l(n_!("Protection")).cmd("window.protection"),
                ]),
            ],
        )
        .k("ZD"),
        g(
            "GroupNewStencil",
            n_!("Stencil"),
            true,
            i(Base::Pages),
            &[
                Slot::Big(c("NewBlankStencilUS", i(Base::Pages).with(PLUS)).k("F").l(n_!("New Stencil (US Units)"))),
                Slot::Big(c("NewBlankStencilMetric", i(Base::Pages).with(PLUS)).k("E").l(n_!("New Stencil (Metric)"))),
            ],
        )
        .k("ZS"),
        g(
            "GroupShowHideDeveloper",
            n_!("Show/Hide"),
            true,
            i(Base::Eye),
            &[Slot::Stack(&[
                c("DocumentStencil", i(Base::Pages)).k("U").l(n_!("Document Stencil")).check(),
                c("DrawingExplorer", i(Base::Window))
                    .k("W")
                    .l(n_!("Drawing Explorer"))
                    .check()
                    .cmd_with("window.pane", r#"{"pane":"drawing_explorer"}"#),
                c("MasterExplorer", i(Base::Window)).k("M").l(n_!("Master Explorer")).check(),
            ])],
        )
        .k("ZH"),
        g(
            "GroupSdkTools",
            n_!("Tools"),
            true,
            i(Base::Gear),
            &[Slot::Stack(&[
                c("EventMonitor", i(Base::Eye)).k("K").g(n_!("Event Monitor")),
                c("PersistentEvents", i(Base::Gear)).k("Q").g(n_!("Persistent Events")),
                c("PrintShapeSheet", i(Base::Table)).k("X").g(n_!("Print ShapeSheet")),
            ])],
        )
        .k("ZT"),
    ],
};

// ------------------------------------------------------------------------------------------------ Org Chart

/// The Layout gallery of the Org Chart tab: the six layouts of a whole chart (`orgchart.layout`, `draw/relayout/org.rs`), a menu of rows.
const ORG_LAYOUT_ITEMS: &[Ctl] = &[
    c("OrgChartLayoutTopToBottom", i(Base::TextBottom))
        .g(n_!("Top to Bottom"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"top_to_bottom"}"#)
        .mark(Mark::OrgLayout("top_to_bottom")),
    c("OrgChartLayoutBottomToTop", i(Base::TextTop))
        .g(n_!("Bottom to Top"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"bottom_to_top"}"#)
        .mark(Mark::OrgLayout("bottom_to_top")),
    c("OrgChartLayoutLeftToRight", i(Base::ArrowRight))
        .g(n_!("Left to Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"left_to_right"}"#)
        .mark(Mark::OrgLayout("left_to_right")),
    c("OrgChartLayoutRightToLeft", i(Base::ArrowLeft))
        .g(n_!("Right to Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"right_to_left"}"#)
        .mark(Mark::OrgLayout("right_to_left")),
    c("OrgChartLayoutHangingRight", i(Base::Align))
        .g(n_!("Hanging, to the Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"hanging_right"}"#)
        .mark(Mark::OrgLayout("hanging_right")),
    c("OrgChartLayoutHangingLeft", i(Base::Align))
        .g(n_!("Hanging, to the Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"hanging_left"}"#)
        .mark(Mark::OrgLayout("hanging_left")),
];

/// The menu of Arrange Subordinates: how the reports of the position selected sit (`orgchart.arrange`).
const ORG_ARRANGE_ITEMS: &[Ctl] = &[
    c("OrgChartArrangeHorizontal", i(Base::TextBottom))
        .g(n_!("Horizontal"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"horizontal"}"#)
        .mark(Mark::OrgArrangement("horizontal")),
    c("OrgChartArrangeVerticalRight", i(Base::Align))
        .g(n_!("Vertical, to the Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"vertical_right"}"#)
        .mark(Mark::OrgArrangement("vertical_right")),
    c("OrgChartArrangeVerticalLeft", i(Base::Align))
        .g(n_!("Vertical, to the Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"vertical_left"}"#)
        .mark(Mark::OrgArrangement("vertical_left")),
    c("OrgChartArrangeInherit", i(Base::Swap))
        .g(n_!("Same as the Chart"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"inherit"}"#)
        .mark(Mark::OrgArrangement("inherit")),
];

/// Insert Picture's menu: one picture for the position selected (several from a folder are not built).
const ORG_PICTURE_ITEMS: &[Ctl] = &[
    c("OrgChartPictureInsertOne", i(Base::Picture)).g(n_!("Picture...")).cmd_with("window.orgChartDo", r#"{"op":"picture"}"#),
    c("OrgChartPictureInsertMultiple", i(Base::Picture)).g(n_!("Multiple Pictures...")),
];

static ORG_CHART: Tab = Tab {
    id: "TabOrgChart",
    label: n_!("Org Chart"),
    key: "O",
    groups: &[
        g(
            "GroupOrgChartLayout",
            n_!("Layout"),
            true,
            i(Base::Connector),
            &[
                Slot::Big(c("OrgChartLayoutGallery", i(Base::Connector)).k("V").g(n_!("Layout")).menu(ORG_LAYOUT_ITEMS)),
                Slot::Stack(&[
                    c("OrgChartRelayout", i(Base::Swap)).k("R").g(n_!("Re-Layout")).cmd_with("window.orgChartDo", r#"{"op":"relayout"}"#),
                    c("OrgChartFitToPage", i(Base::Fit)).k("B").g(n_!("Fit to Page")),
                    c("OrgChartSynchronize", i(Base::Refresh)).k("Y").g(n_!("Synchronize")).menu(NONE),
                ]),
                Slot::Big(c("OrgChartArrangeSubordinates", i(Base::Align)).k("LA").g(n_!("Arrange Subordinates")).menu(ORG_ARRANGE_ITEMS)),
            ],
        )
        .k("Z1"),
        g(
            "GroupOrgChartArrange",
            n_!("Arrange"),
            true,
            i(Base::Move),
            &[
                Slot::Stack(&[
                    c("OrgChartReportMoveFurther", i(Base::Move)).k("P").g(n_!("Move Further")),
                    c("OrgChartReportMoveCloser", i(Base::Move)).k("O").g(n_!("Move Closer")),
                    c("Move", i(Base::Move)).g(n_!("Move")),
                ]),
                Slot::Stack(&[
                    c("OrgChartReportMoveLeft", i(Base::ArrowLeft)).k("Q").g(n_!("Move Left")),
                    c("OrgChartReportMoveRight", i(Base::ArrowRight)).k("W").g(n_!("Move Right")),
                    c("OrgChartSubordinatesShowHide", i(Base::Eye)).k("U").g(n_!("Show/Hide Subordinates")),
                ]),
            ],
        )
        .k("Z2"),
        g(
            "GroupOrgChartShapes",
            n_!("Shapes"),
            true,
            i(Base::Rect),
            &[
                // Change Style is the gallery of the families, as the reference's; the twelve styles are Card Styles, a label and an id of
                // DiaCraft's own (no specification names them).
                Slot::Big(
                    c("OrgChartChangeStyle", i(Base::Rect))
                        .k("T")
                        .g(n_!("Change Style"))
                        .cmd("orgchart.change_family")
                        .menu(ORG_FAMILY_ITEMS)
                        .body(Body::OrgFamilies),
                ),
                Slot::Big(
                    c("OrgChartCardStyles", i(Base::Rect)).k("C").g(n_!("Card Styles")).cmd("orgchart.change_style").menu(NONE).body(Body::OrgStyles),
                ),
                Slot::Stack(&[
                    c("OrgChartShapeHeight", i(Base::Resize)).g(n_!("Height")),
                    c("OrgChartShapeWidth", i(Base::Resize)).g(n_!("Width")),
                    c("OrgChartPositionTypeChange", i(Base::Move)).k("N").g(n_!("Position Type")),
                ]),
            ],
        )
        .k("Z3"),
        g(
            "GroupOrgChartPicture",
            n_!("Picture"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(c("OrgChartPictureInsert", i(Base::Picture).with(PLUS)).k("I").g(n_!("Insert Picture")).menu(ORG_PICTURE_ITEMS)),
                Slot::Stack(&[
                    c("OrgChartPictureChange", i(Base::Picture)).k("A").g(n_!("Change Picture")).cmd_with("window.orgChartDo", r#"{"op":"picture"}"#),
                    c("OrgChartPictureDelete", i(Base::Picture).with(Badge::Cross))
                        .k("D")
                        .g(n_!("Delete Picture"))
                        .cmd_with("window.orgChartDo", r#"{"op":"picture_delete"}"#),
                    c("OrgChartPictureHide", i(Base::Eye))
                        .k("SX")
                        .g(n_!("Hide Picture"))
                        .cmd_with("window.orgChartDo", r#"{"op":"picture_hide"}"#)
                        .check(),
                ]),
            ],
        )
        .k("Z4"),
        g(
            "GroupOrgChartOrganizationData",
            n_!("Organization Data"),
            true,
            i(Base::Database),
            &[Slot::Stack(&[
                c("OrgChartDataImport", i(Base::FolderOpen)).k("M").g(n_!("Import")).cmd("orgchart.import"),
                c("OrgChartDataExport", i(Base::Save)).k("X").g(n_!("Export")),
                // i18n: A button that compares the organization data of two drawings, and the name of the group that compares two drawings.
                c("OrgChartDataCompare", i(Base::Swap)).k("E").g(n_!("Compare")).cmd_with("window.compareDrawings", r#"{"scope":"org"}"#),
            ])],
        )
        .k("Z5"),
    ],
};

// ---------------------------------------------------------------------------------------------------- Help

/// The five buttons of the reference's tab and About DiaCraft, DiaCraft's own addition after What's New.
/// `OfficeFeedbackIcon` of Microsoft's control list is drawn nowhere.
static HELP: Tab = Tab {
    id: "HelpTab",
    label: n_!("Help"),
    key: "E",
    groups: &[g(
        "GroupHelpAndSupport",
        n_!("Help & Support"),
        false,
        i(Base::Help),
        &[
            Slot::Big(c("Help", i(Base::Help)).k("H").g(n_!("Help")).cmd("window.help")),
            Slot::Stack(&[
                c("ContactUs", i(Base::Bubble)).k("C").g(n_!("Contact Support")).cmd_with("window.help", r#"{"topic":"get-help"}"#),
                c("OfficeFeedbackHelpTab", i(Base::Bubble)).k("K").g(n_!("Feedback")).cmd("app.feedback"),
                c("ShowTraining", i(Base::Play)).k("S").g(n_!("Show Training")).cmd_with("window.help", r#"{"topic":"learn"}"#),
            ]),
            Slot::Stack(&[
                c("WhatsNewRecentUpdates", i(Base::Star)).k("W").g(n_!("What's New")).cmd_with("window.help", r#"{"topic":"whats-new"}"#),
                c("AboutDiaCraft", i(Base::Window)).k("A").g(n_!("About DiaCraft")).cmd("app.about"),
            ]),
        ],
    )
    .k("Z")],
};

// ------------------------------------------------------------------------------------------------ Container Format

/// The nine lengths of the Container Format tab's Margins menu in a metric drawing: the rows the spec gives, each sending its
/// inches to `container.margin`. The window shows this list or [`CONTAINER_MARGIN_ITEMS_US`] by the page's units (`features/container.rs`).
pub(crate) const CONTAINER_MARGIN_ITEMS_METRIC: &[Ctl] = &[
    c("ContainerMargin1", i(Base::Resize))
        .g(n_!("0 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0"}"#)
        .mark(Mark::ContainerMargin("0 mm")),
    c("ContainerMargin2", i(Base::Resize))
        .g(n_!("2.5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.098425"}"#)
        .mark(Mark::ContainerMargin("2.5 mm")),
    c("ContainerMargin3", i(Base::Resize))
        .g(n_!("5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.19685"}"#)
        .mark(Mark::ContainerMargin("5 mm")),
    c("ContainerMargin4", i(Base::Resize))
        .g(n_!("7.5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.295276"}"#)
        .mark(Mark::ContainerMargin("7.5 mm")),
    c("ContainerMargin5", i(Base::Resize))
        .g(n_!("10 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.393701"}"#)
        .mark(Mark::ContainerMargin("10 mm")),
    c("ContainerMargin6", i(Base::Resize))
        .g(n_!("15 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.590551"}"#)
        .mark(Mark::ContainerMargin("15 mm")),
    c("ContainerMargin7", i(Base::Resize))
        .g(n_!("20 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.787402"}"#)
        .mark(Mark::ContainerMargin("20 mm")),
    c("ContainerMargin8", i(Base::Resize))
        .g(n_!("30 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1.181102"}"#)
        .mark(Mark::ContainerMargin("30 mm")),
    c("ContainerMargin9", i(Base::Resize))
        .g(n_!("40 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1.574803"}"#)
        .mark(Mark::ContainerMargin("40 mm")),
];

/// The same nine rows in a drawing of US units: the lengths the spec gives in inches.
pub(crate) const CONTAINER_MARGIN_ITEMS_US: &[Ctl] = &[
    c("ContainerMargin1", i(Base::Resize))
        .g(n_!("0 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0"}"#)
        .mark(Mark::ContainerMargin("0 in")),
    c("ContainerMargin2", i(Base::Resize))
        .g(n_!("0.0625 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.0625"}"#)
        .mark(Mark::ContainerMargin("0.0625 in")),
    c("ContainerMargin3", i(Base::Resize))
        .g(n_!("0.125 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.125"}"#)
        .mark(Mark::ContainerMargin("0.125 in")),
    c("ContainerMargin4", i(Base::Resize))
        .g(n_!("0.1875 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.1875"}"#)
        .mark(Mark::ContainerMargin("0.1875 in")),
    c("ContainerMargin5", i(Base::Resize))
        .g(n_!("0.25 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.25"}"#)
        .mark(Mark::ContainerMargin("0.25 in")),
    c("ContainerMargin6", i(Base::Resize))
        .g(n_!("0.375 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.375"}"#)
        .mark(Mark::ContainerMargin("0.375 in")),
    c("ContainerMargin7", i(Base::Resize))
        .g(n_!("0.5 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.5"}"#)
        .mark(Mark::ContainerMargin("0.5 in")),
    c("ContainerMargin8", i(Base::Resize))
        .g(n_!("0.75 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.75"}"#)
        .mark(Mark::ContainerMargin("0.75 in")),
    c("ContainerMargin9", i(Base::Resize))
        .g(n_!("1 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1"}"#)
        .mark(Mark::ContainerMargin("1 in")),
];
const CONTAINER_RESIZE_ITEMS: &[Ctl] = &[
    c("AutomaticResizeNone", i(Base::Resize))
        .k("N")
        .l(n_!("No Automatic Resize"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"none"}"#)
        .mark(Mark::ContainerResize("none")),
    c("AutomaticResizeExpandAsNeeded", i(Base::Resize))
        .k("E")
        .l(n_!("Expand as Needed"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"expand"}"#)
        .mark(Mark::ContainerResize("expand")),
    c("AutomaticResizeAlwaysFitToContents", i(Base::Fit))
        .k("A")
        .l(n_!("Always Fit to Contents"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"fit"}"#)
        .mark(Mark::ContainerResize("fit")),
];
const CONTAINER_HEADING_ITEMS: &[Ctl] = &[
    c("ContainerHeadingTop", i(Base::TextTop))
        .k("T")
        .g(n_!("Top"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"top"}"#)
        .mark(Mark::ContainerHeading("top")),
    c("ContainerHeadingRight", i(Base::TextRight))
        .k("R")
        .g(n_!("Right"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"right"}"#)
        .mark(Mark::ContainerHeading("right")),
    c("ContainerHeadingBottom", i(Base::TextBottom))
        .k("B")
        .g(n_!("Bottom"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"bottom"}"#)
        .mark(Mark::ContainerHeading("bottom")),
    c("ContainerHeadingLeft", i(Base::TextLeft))
        .k("L")
        .g(n_!("Left"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"left"}"#)
        .mark(Mark::ContainerHeading("left")),
    c("ContainerRotateHeading", i(Base::TurnRight))
        .k("H")
        .g(n_!("Rotate Heading"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"rotate"}"#),
];

/// The contextual tab of a selected container: Size, Container Styles and Membership. The ids are the map's.
static CONTAINER_FORMAT: Tab = Tab {
    id: "TabFormat",
    label: n_!("Container Format"),
    key: "JC",
    groups: &[
        g(
            "GroupContainerSize",
            n_!("Size"),
            true,
            i(Base::Resize),
            &[
                Slot::Big(
                    c("ContainerMargins", i(Base::Resize)).k("M").l(n_!("Margins")).cmd("window.containerDo").menu(&[]).body(Body::ContainerMargins),
                ),
                Slot::Big(c("FitToContents", i(Base::Fit)).k("F").l(n_!("Fit to Contents")).cmd_with("window.containerDo", r#"{"op":"fit"}"#)),
                Slot::Big(
                    c("AutomaticResize", i(Base::Resize)).k("A").l(n_!("Automatic Resize")).cmd("window.containerDo").menu(CONTAINER_RESIZE_ITEMS),
                ),
            ],
        )
        .k("ZS"),
        g(
            "GroupContainerStyles",
            n_!("Container Styles"),
            true,
            i(Base::Container),
            &[
                Slot::Big(
                    c("ContainerStyles", i(Base::Container))
                        .k("S")
                        .l(n_!("Container Styles"))
                        .cmd_with("window.containerDo", r#"{"op":"style"}"#)
                        .menu(NONE)
                        .body(Body::ContainerStyles),
                ),
                Slot::Big(
                    c("ContainerHeadingStyles", i(Base::TextTop))
                        .k("H")
                        .l(n_!("Heading Style"))
                        .cmd("window.containerDo")
                        .menu(CONTAINER_HEADING_ITEMS),
                ),
            ],
        )
        .k("ZC"),
        g(
            "GroupMembership",
            n_!("Membership"),
            true,
            i(Base::Group),
            &[
                Slot::Big(
                    c("ContainerLock", i(Base::Magnet)).k("L").l(n_!("Lock Container")).cmd_with("window.containerDo", r#"{"op":"lock"}"#).check(),
                ),
                Slot::Big(
                    c("SelectContents", i(Base::Select))
                        .k("C")
                        .l(n_!("Select Contents"))
                        .cmd_with("window.containerDo", r#"{"op":"select_contents"}"#),
                ),
                Slot::Big(
                    c("ContainerDisband", i(Base::Group).with(Badge::Cross))
                        .k("D")
                        .l(n_!("Disband Container"))
                        .cmd_with("window.containerDo", r#"{"op":"disband"}"#),
                ),
            ],
        )
        .k("ZM"),
    ],
};

/// The label of the Cross-Functional Flowchart tab.
pub(crate) const CROSS_FUNCTIONAL_TAB: &str = n_!("Cross-Functional Flowchart");

/// The contextual tab of a page that has swimlanes ("Cross-functional Flowchart" tab, groups Insert ("Swimlane") and Design ("Rotate Lane Label"); lists
/// a third group between them, Anordnen in the German screenshot it was read from, whose English name and controls no source gives: ours is Arrange, holding the orientation, which
/// puts on the template's tab, and the two steps that move a lane along its list). The ids are ours.
static CROSS_FUNCTIONAL_FLOWCHART: Tab = Tab {
    id: "TabCrossFunctionalFlowchart",
    label: CROSS_FUNCTIONAL_TAB,
    key: "S",
    groups: &[
        g(
            "GroupSwimlaneInsert",
            n_!("Insert"),
            true,
            i(Base::Table),
            &[
                Slot::Big(
                    c("InsertSwimlane", i(Base::Table).with(PLUS))
                        .k("Y1")
                        .l(n_!("Swimlane"))
                        .cmd_with("window.swimlaneDo", r#"{"op":"insert"}"#)
                        .split(SWIMLANE_INSERT_ITEMS),
                ),
                Slot::Big(
                    // i18n: A line across the swimlanes that parts two phases of a cross-functional flowchart.
                    c("InsertSeparator", i(Base::Line).with(PLUS)).k("H").g(n_!("Separator")).cmd_with("window.swimlaneDo", r#"{"op":"separator"}"#),
                ),
                Slot::Big(c("InsertPage", i(Base::Page)).k("P").l(n_!("Page")).cmd("page.add")),
            ],
        )
        .k("ZI"),
        g(
            "GroupSwimlaneArrange",
            n_!("Arrange"),
            false,
            i(Base::Swap),
            &[
                Slot::Big(
                    c("SwimlaneOrientation", i(Base::Swap)).k("O").g(n_!("Orientation")).cmd("window.swimlaneDo").menu(SWIMLANE_ORIENTATION_ITEMS),
                ),
                // After Orientation, as the reference's Arrange group has it.
                Slot::Big(
                    c("SwimlaneDirection", i(Base::ArrowRight)).k("D").l(n_!("Direction")).cmd("window.swimlaneDo").menu(SWIMLANE_DIRECTION_ITEMS),
                ),
                Slot::Big(
                    c("ContainerMargins", i(Base::Resize)).k("M").l(n_!("Margins")).cmd("window.containerDo").menu(&[]).body(Body::ContainerMargins),
                ),
                Slot::Stack(&[
                    c("SwimlaneEarlier", i(Base::ArrowLeft)).k("E").g(n_!("Move Earlier")).cmd_with("window.swimlaneDo", r#"{"op":"earlier"}"#),
                    c("SwimlaneLater", i(Base::ArrowRight)).k("L").g(n_!("Move Later")).cmd_with("window.swimlaneDo", r#"{"op":"later"}"#),
                ]),
            ],
        )
        .k("ZA"),
        g(
            "GroupSwimlaneDesign",
            // i18n: The name of a group: its controls set the look of the swimlanes of a cross-functional flowchart.
            nc_!("ribbon.group", "Design"),
            true,
            i(Base::TextTurn),
            &[
                Slot::Big(
                    c("RotateLaneLabel", i(Base::TextTurn))
                        .k("R")
                        .l(n_!("Rotate Lane Label"))
                        .cmd_with("window.swimlaneDo", r#"{"op":"rotate_label"}"#),
                ),
                // The twelve styles of R260 as amended (four rows of three), the one the structure has marked.
                Slot::Big(
                    c("SwimlaneStyles", i(Base::Container)).k("T").l(n_!("Style")).cmd("window.swimlaneDo").menu(NONE).body(Body::SwimlaneStyles),
                ),
            ],
        )
        .k("ZD"),
    ],
};

// ------------------------------------------------------------------------------------------------ ShapeSheet Design

/// The label of the ShapeSheet Design tab.
pub(crate) const SHEET_DESIGN_TAB: &str = n_!("ShapeSheet Design");

/// The contextual tab of the ShapeSheet window: View, Sections, Rows, Editing and
/// Formula Tracing. It shows while the sheet has the focus. **The ids and the labels are the map's and the spec's** (the April 2025 image names Link and Style Explorer). In this
/// feature View's Formulas, Values and Sections work, and so do the Sections, Rows and Editing groups (Insert and Delete Section and Row, Edit Formula, and Shape
/// Data, Link and Shape Action, which add a row to the sheet); Style Explorer and Formula Tracing are later work: they are drawn quiet, with the tooltip "(not available yet)".
static SHEET_DESIGN: Tab = Tab {
    id: "TabShapeSheetDesign",
    label: SHEET_DESIGN_TAB,
    key: "JS",
    groups: &[
        g(
            "GroupShapeSheetView",
            n_!("View"),
            true,
            i(Base::Table),
            &[
                Slot::Stack(&[
                    c("ShapeSheetShowFormulas", i(Base::TextA))
                        .k("F")
                        // i18n: ShapeSheet: each cell shows its formula.
                        .l(n_!("Formulas"))
                        .check()
                        .cmd_with("window.sheetView", r#"{"formulas":true}"#),
                    // i18n: ShapeSheet: each cell shows its value.
                    c("ShapeSheetShowValues", i(Base::Table)).k("V").l(n_!("Values")).check().cmd_with("window.sheetView", r#"{"values":true}"#),
                    c("ShapeSheetShowSections", i(Base::Layers))
                        .k("S")
                        .l(n_!("Sections"))
                        .cmd("window.sheetSections")
                        .menu(NONE)
                        .body(Body::SheetSections),
                ]),
                Slot::Big(c("StyleExplorer", i(Base::Palette)).k("L").l(n_!("Style Explorer")).check()),
            ],
        )
        .k("ZV"),
        g(
            "GroupShapeSheetSections",
            n_!("Sections"),
            true,
            i(Base::Layers),
            &[Slot::Stack(&[
                // i18n: A button that puts a thing in (a section or a row of the ShapeSheet, a control), and the name of a group of such buttons.
                c("ShapeSheetInsertSection", i(Base::Layers).with(PLUS)).k("I").l(n_!("Insert")).cmd("window.sheetInsertSection"),
                c("ShapeSheetDeleteSection", i(Base::Layers).with(Badge::Cross)).k("X").l(n_!("Delete")).cmd("window.sheetDeleteSection"),
            ])],
        )
        .k("ZS"),
        g(
            "GroupShapeSheetRows",
            n_!("Rows"),
            true,
            i(Base::Table),
            &[Slot::Stack(&[
                c("ShapeSheetInsertRow", i(Base::Table).with(PLUS)).k("N").l(n_!("Insert")).cmd_with("window.sheetInsertRow", r#"{"at":"after"}"#),
                c("ShapeSheetDeleteRow", i(Base::Table).with(Badge::Cross)).k("C").l(n_!("Delete")).cmd("window.sheetDeleteRow"),
            ])],
        )
        .k("ZR"),
        g(
            "GroupShapeSheetEditing",
            n_!("Editing"),
            true,
            i(Base::TextA),
            &[
                Slot::Big(c("ShapeSheetEditFormula", i(Base::TextA)).k("E").l(n_!("Edit Formula")).cmd("window.sheetEditFormula")),
                Slot::Stack(&[
                    c("ShapeData", i(Base::Database)).k("D").l(n_!("Shape Data")).cmd_with("window.sheetAddRow", r#"{"section":"Prop"}"#),
                    c("SheetHyperlinkAdd", i(Base::Link)).k("H").l(n_!("Link")).cmd_with("window.sheetAddRow", r#"{"section":"Hyperlink"}"#),
                    c("ShapeSheetShapeAction", i(Base::Gear))
                        .k("A")
                        .l(n_!("Shape Action"))
                        .cmd_with("window.sheetAddRow", r#"{"section":"Actions"}"#),
                ]),
            ],
        )
        .k("ZC"),
        g(
            "GroupShapeSheetFormulaTracing",
            n_!("Formula Tracing"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("ShowFormulaTracingWindow", i(Base::Window)).k("W").l(n_!("Show Window"))),
                Slot::Stack(&[
                    c("TracePrecedentCells", i(Base::TurnLeft)).k("P").l(n_!("Trace Precedents")),
                    c("TraceDependentCells", i(Base::TurnRight)).k("T").l(n_!("Trace Dependents")),
                ]),
                // i18n: Formula tracing in the ShapeSheet: go back to the cell looked at before.
                Slot::Big(c("TraceBack", i(Base::Undo)).k("B").l(n_!("Back"))),
                // i18n: Formula tracing in the ShapeSheet: go forward again to the cell that Back left.
                Slot::Big(c("TraceForward", i(Base::Redo)).k("O").l(n_!("Forward"))),
            ],
        )
        .k("ZF"),
    ],
};
/// The name of the File tab, which comes first and opens the File view, not a ribbon body.
pub(crate) const FILE_TAB: &str = n_!("File");

/// The id of the File tab, as the other tabs have theirs ([`Tab::id`]): the translated labels are looked up by it.
pub(crate) const FILE_TAB_ID: &str = "TabFile";

/// What kind of control it is, which decides how it draws and what a press does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Runs its command.
    Button,
    /// Opens a menu of [`Ctl::items`].
    Menu,
    /// Runs its command, with a separate arrow that opens the menu.
    Split,
    /// A check box: its command toggles.
    Check,
    /// A box with a drop-down arrow (a font, a size).
    Combo,
    /// A strip of tiles with a drop-down arrow at its end.
    Gallery,
    /// The name over a group of rows of a menu: it does nothing, takes no focus and is not a control.
    Heading,
    /// The line between two groups of rows of a menu: it does nothing, takes no focus and has no caption.
    Separator,
}

/// What a control that stands for a style or an alignment shows of the selection (`format.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    None,
    Bold,
    Italic,
    Underline,
    Strike,
    Left,
    Center,
    Right,
    Justify,
    /// The lines of the paragraphs fill the margins, the last too (`HorzAlign` 4). No ribbon button has it (`ParagraphDistributed` is off the ribbon): the Text dialog's
    /// Alignment choices do.
    Distributed,
    Top,
    Middle,
    Bottom,
    /// The paragraphs have a bullet.
    Bullets,
    /// The text runs down the block (`TextDirection` 1).
    Vertical,
    /// The paragraphs read left to right, or right to left (`Flags`).
    Ltr,
    Rtl,
    /// The letters show as capitals, or as small capitals (Change Case).
    AllCaps,
    SmallCaps,
    /// Auto Size of the page on view (`page.auto_size`): pressed when the page grows by itself.
    AutoSize,
}

/// What a menu holds besides its items: a list the window makes from the document or from the engine's tables, which a table of `&'static` controls
/// cannot hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    None,
    /// The named page sizes, in the groups of `page.presets`, with the size of the page on view marked (`page.size`).
    PageSizes,
    /// The tiles of the Themes gallery, from `theme.list` (`ribbon/design.rs`).
    Themes,
    /// The tiles of the Variants gallery: the four variants of the page's theme.
    Variants,
    /// The four colour variants of the page's theme, as the rows of the Colors menu.
    VariantColours,
    /// The tiles of the Variants menu's Effects sub-menu: the schemes of `theme.list`, each drawn by the renderer (`ribbon/scheme_tiles.rs`).
    ThemeEffects,
    /// The tiles of the Variants menu's Connectors sub-menu: the same schemes, each drawn with their connectors (`ribbon/scheme_tiles.rs`).
    ThemeConnectors,
    /// The tiles of the container gallery (`features/container.rs`).
    ContainerStyles,
    /// The nine margins of the Container Format tab, in the units of the page on view (`features/container.rs`).
    ContainerMargins,
    /// The tiles of the Callout gallery: the engine's fourteen, drawn as pictures (`ribbon/callouts.rs`).
    Callouts,
    /// The tiles of the Re-Layout Page gallery: the layouts of the engine, each a picture of what it makes (`relayout_ui.rs`).
    Layouts,
    /// The tiles of the Change Shape gallery: the masters of the stencils that are open, for the shapes selected (`ribbon/change_shape.rs`).
    Masters,
    /// The Variant Styles and the Theme Styles of the Quick Styles gallery, for the first shape selected (`ribbon/quick_styles.rs`).
    QuickStyles,
    /// The check boxes of the ShapeSheet window's Show Sections card, one for each section the sheet on top shows (`sheet/cards.rs`).
    SheetSections,
    /// The tiles of the Backgrounds gallery: the engine's page background designs, drawn by the renderer (`features/page_design.rs`).
    PageBackgrounds,
    /// The tiles of the Borders & Titles gallery (`features/page_design.rs`).
    PageBorders,
    /// The tiles of the Card Styles gallery of the Org Chart tab: the default and the twelve style families (`features/org/style.rs`).
    OrgStyles,
    /// The tiles of the Change Style gallery of the Org Chart tab: the families of org chart shapes (`features/org/family.rs`).
    OrgFamilies,
    /// The Data Graphics gallery of the Data tab: the fields of the shape, the sixteen styles and No Data Graphic (`features/data/graphic.rs`).
    DataGraphics,
    /// The tiles of the Cross-Functional Flowchart tab's Style gallery: the engine's twelve styles as named pictures (`features/swimlane.rs`).
    SwimlaneStyles,
    /// The rows of Rules to Check: the drawing's rule sets, each ticked while it is checked (`ribbon/rule_rows.rs`).
    RuleSets,
    /// The rows of Import Rules From: the rule sets DiaCraft ships (`ribbon/rule_rows.rs`).
    RuleSources,
    /// The data sets of Show Linked Row, for a shape linked to rows of several (`ribbon/linked_rows.rs`). The menu gives the row this body while it is so (`controls::menu_item_now`).
    LinkedRows,
    /// The windows of the drawing, in the order they were opened, the one in front ticked (`ribbon/window_rows.rs`).
    Windows,
}

/// What a row of a menu stands for in the state of the page on view, so that the row of the one the page has is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    /// The page is held this way, `portrait` or `landscape`.
    Orientation(&'static str),
    /// The page's default connector style is this one, as `connector.style` spells it (`right_angle`, `straight`, `curved`), and no connector is selected.
    ConnectorStyle(&'static str),
    /// The page has no theme.
    NoTheme,
    /// The page's embellishment level is this one, as `theme.embellishment` spells it (`automatic`, `low`, `medium`, `high`).
    Embellishment(&'static str),
    /// The letters of the selection show this case, as `text.format` spells it (`normal`, `all_caps`, `initial_caps`, `small_caps`).
    Case(&'static str),
    /// The paragraphs of the selection have this bullet (0 for none).
    Bullet(u8),
    /// The containers selected resize this way, as `container.auto_resize` spells it (`none`, `expand`, `fit`).
    ContainerResize(&'static str),
    /// The containers selected have their heading on this side (`top`, `right`, `bottom`, `left`).
    ContainerHeading(&'static str),
    /// The containers selected have this margin, a word of `container.margin` (`none`, `narrow`, `medium`, `wide`).
    ContainerMargin(&'static str),
    /// The lanes of the page's structure lie this way, as `swimlane.orientation` spells it (`horizontal`, `vertical`).
    SwimlaneOrientation(&'static str),
    /// The structure of lanes selected (else the page's first) runs this way, as `swimlane.direction` spells it (`left_to_right`, `right_to_left`).
    SwimlaneDirection(&'static str),
    /// The page's org chart is laid out this way, a word of `orgchart.layout`.
    OrgLayout(&'static str),
    /// The position selected arranges its reports this way, a word of `orgchart.arrange`.
    OrgArrangement(&'static str),
}

/// A caption of a part of a menu that the map does not list as a control (a row of a palette): its words, and whether the map confirms them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caption {
    pub text: &'static str,
    /// The map confirms [`Caption::text`]. None of the palette's does: the map names the galleries and not what is in them.
    pub confirmed: bool,
}

/// A palette of colours at the top of a menu: a press on a colour runs the menu control's command with the colour as `#rrggbb` (or `theme:accent2:40`, `default`, `none`) under `key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub key: &'static str,
    /// The row that sends `none` under `key` (No Fill, No Line), if the colour can be taken away.
    pub none: Option<Caption>,
    /// The row that opens the Colors dialog (More Colors...).
    pub more: Caption,
    /// The row that hands the colour to the theme (Use Default), sent as `default`.
    pub default: Caption,
    /// Whether the command takes a colour of the page's theme and `default` under `key`: the palette then has Use Default, Theme Colors and Variant Colors above the fixed colours.
    pub themed: bool,
    /// Whether its rows take KeyTips in an open menu: Use Default U, No Fill or No Line N, More Colors M. The swatches take none.
    pub keyed: bool,
}

/// What a menu item draws at its left, in place of an icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sample {
    Icon,
    /// A line of this weight, in points.
    Weight(f32),
    /// A line of this dash pattern (`LinePattern`, 1 to 23).
    Dash(u8),
    /// The end of a line with this line end number, at its begin or its end.
    Arrow {
        number: u8,
        begin: bool,
    },
    /// DiaCraft's line end at this place of `diacraft_engine::line_styles::END_DESIGNS`, at the line's begin or its end.
    Marker {
        index: u8,
        begin: bool,
    },
    /// DiaCraft's dash style at this place of `diacraft_engine::line_styles::DASH_STYLES`.
    Style(u8),
    /// A line with both its ends: the begin end and the end end, by their line end numbers (`arrow_pairs.rs`).
    Ends {
        begin: u8,
        end: u8,
    },
}

/// How a group lays a control out.
#[derive(Clone, Copy, Debug)]
pub enum Slot {
    Big(Ctl),
    Stack(&'static [Ctl]),
    Rows(&'static [&'static [Ctl]]),
    Gallery(Ctl),
}

/// A tab.
#[derive(Clone, Copy, Debug)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    /// Its KeyTip on the first level (`""`: none).
    pub key: &'static str,
    pub groups: &'static [Group],
}

/// What decides which tabs are on the row beyond the default ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabContext {
    /// The Developer tab is on (it is off until turned on).
    pub developer: bool,
    /// The document holds an org chart, which brings its own tab.
    pub org_chart: bool,
    /// A container is selected, which brings the Container Format tab at the right end of the row, after Help.
    pub container: bool,
    /// The page on view has swimlanes, which brings the Cross-Functional Flowchart tab after Help, before the Container Format tab.
    pub swimlane: bool,
    /// A ShapeSheet window is open and has the focus, which brings the ShapeSheet Design tab at the right end of the row.
    pub sheet: bool,
}

pub(super) const fn i(base: Base) -> Icon {
    Icon::of(base)
}

/// The rows of `head` followed by those of `tail`, as one table of `N` rows: a menu that ends in rows of its own where a shared list ends before them. A table of another length
/// than `N` is cut or padded with its first row, and a test of each menu holds the counts.
pub(super) const fn joined<const N: usize>(head: &[Ctl], tail: &[Ctl]) -> [Ctl; N] {
    let pad = match head {
        [first, ..] => *first,
        [] => c("", i(Base::PenLine)),
    };
    let mut rows = [pad; N];
    let mut at = 0;
    while at < head.len() && at < N {
        rows[at] = head[at];
        at += 1;
    }
    let mut from = 0;
    while from < tail.len() && at < N {
        rows[at] = tail[from];
        at += 1;
        from += 1;
    }
    rows
}

/// A button with this id and icon, and the id as its caption until [`Ctl::l`] or [`Ctl::g`] says otherwise.
pub(super) const fn c(id: &'static str, icon: Icon) -> Ctl {
    Ctl {
        id,
        label: id,
        context: RIBBON,
        confirmed: false,
        icon,
        kind: Kind::Button,
        command: None,
        args: "",
        press: Press::None,
        palette: None,
        sample: Sample::Icon,
        mark: Mark::None,
        body: Body::None,
        items: &[],
        key: "",
    }
}

const fn g(id: &'static str, label: &'static str, confirmed: bool, icon: Icon, slots: &'static [Slot]) -> Group {
    Group { id, label, confirmed, slots, launcher: None, icon, key: "" }
}

/// The name over a group of rows of a menu (`Kind::Heading`), as the reference's galleries name their groups (`shape-effects.md`). It does nothing and has no command.
const fn heading(id: &'static str, label: &'static str) -> Ctl {
    let mut ctl = c(id, i(Base::Shadow)).l(label);
    ctl.kind = Kind::Heading;
    ctl
}

/// The tabs with a ribbon body that show for `cx`, in the order of the row (Home, Insert, Draw, Design,
/// Data, Process, Review, View, then Developer if on, Org Chart for an org chart, Help).
pub fn visible_tabs(cx: TabContext) -> Vec<&'static Tab> {
    let mut tabs = vec![&HOME, &INSERT, &DRAW, &DESIGN, &DATA, &PROCESS, &REVIEW, &VIEW];
    if cx.developer {
        tabs.push(&DEVELOPER);
    }
    if cx.org_chart {
        tabs.push(&ORG_CHART);
    }
    tabs.push(&HELP);
    // A contextual tab is added at the right end of the row, and goes when its object is not selected: a template's tab first, then Container Format.
    if cx.swimlane {
        tabs.push(&CROSS_FUNCTIONAL_FLOWCHART);
    }
    if cx.container {
        tabs.push(&CONTAINER_FORMAT);
    }
    if cx.sheet {
        tabs.push(&SHEET_DESIGN);
    }
    tabs
}

/// The whole row for `cx`, File first: each tab's id and its label.
pub(crate) fn tab_row(cx: TabContext) -> Vec<(&'static str, &'static str)> {
    std::iter::once((FILE_TAB_ID, FILE_TAB)).chain(visible_tabs(cx).into_iter().map(|t| (t.id, t.label))).collect()
}

/// A tab's name in the window's language: the row for a tab's name where a catalog has one, else the ribbon's row.
pub(crate) fn tab_caption(label: &'static str) -> &'static str {
    ribbon_label_in(RIBBON_TAB, label)
}

/// The labels of the whole row for `cx`, File first.
pub fn tab_names(cx: TabContext) -> Vec<&'static str> {
    tab_row(cx).into_iter().map(|(_, label)| label).collect()
}

/// The tab with this label, whether or not it shows now.
pub fn tab_by_label(label: &str) -> Option<&'static Tab> {
    visible_tabs(TabContext { developer: true, org_chart: true, container: true, swimlane: true, sheet: true }).into_iter().find(|t| t.label == label)
}

/// The control of the Home tab with this id, wherever it sits: what a pane that does what a Home control does asks for (Format Shape's colours).
pub(crate) fn home_control(id: &str) -> Option<&'static Ctl> {
    let mut found = None;
    for group in HOME.groups {
        group.walk(&mut |c| {
            if c.id == id && found.is_none() {
                found = Some(*c);
            }
        });
    }
    // `walk` hands out copies; the table's own entry is the one with that id in a slot.
    found.and_then(|c| HOME.groups.iter().flat_map(|g| g.top_level()).find(|top| top.id == c.id))
}

/// Every tab that can show, for tests and the parity count.
pub fn all_tabs() -> Vec<&'static Tab> {
    visible_tabs(TabContext { developer: true, org_chart: true, container: true, swimlane: true, sheet: true })
}
