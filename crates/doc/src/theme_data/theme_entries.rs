//! Everything of the part that the theme functions read, in one place (see the module).

use super::{FillToRect, ReflectionEntry};
use diacraft_color::{ColorTransform, Rgba, SchemeSlot};

/// What a theme colour starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeBase {
    /// An `a:srgbClr`, or an `a:sysClr` with its `lastClr`.
    Rgb(Rgba),
    /// An `a:schemeClr`: `phClr` (the placeholder the selected colour stands in for), `dk1`, `accent1`, `tx1` and the rest.
    Slot(SchemeSlot),
}

/// A colour of a theme entry: a base and the modifiers that follow it, in the order the part states them. Only the seven the functions
/// apply are kept (`tint`, `shade`, `lumMod`, `lumOff`, `satMod`, `satOff`, `alpha`).
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeColour {
    pub base: ThemeBase,
    pub modifiers: Vec<ColorTransform>,
}

/// One stop of a gradient entry: `pos` is 0 to 1 (`a:gs`'s `pos` over 100000).
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeStop {
    pub pos: f64,
    pub colour: ThemeColour,
}

/// The shape of a gradient entry: `a:lin` (with its angle in degrees, clockwise as DrawingML measures it) or `a:path`. A path keeps its
/// `a:fillToRect` (`None` where the part has none, which is the whole box and so the centre): its focus picks the origin, and a
/// theme written again writes the rectangle it read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientKind {
    Linear {
        degrees: f64,
    },
    /// `a:path`'s `path` is `circle`.
    Circle {
        focus: Option<FillToRect>,
    },
    /// `rect`.
    Rect {
        focus: Option<FillToRect>,
    },
    /// `shape`.
    Shape {
        focus: Option<FillToRect>,
    },
    /// Neither `a:lin` nor `a:path`.
    Unstated,
}

/// A gradient entry of a fill or line list.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientEntry {
    pub stops: Vec<ThemeStop>,
    pub kind: GradientKind,
    /// `rotWithShape`, where the part states it.
    pub rotate_with_shape: Option<bool>,
}

/// What a fill (or the fill of a line) is in an entry.
#[derive(Clone, Debug, PartialEq)]
pub enum FillEntry {
    /// `a:solidFill`.
    Solid(ThemeColour),
    /// `a:gradFill`.
    Gradient(GradientEntry),
    /// `a:noFill`.
    NoFill,
    /// `a:pattFill`, `a:blipFill`, `a:grpFill`, or a fill the reader does not read: MS-VSDX says to ignore them.
    Other,
}

/// An entry of `a:lnStyleLst`: the `a:ln`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LineEntry {
    /// `w`, in EMU.
    pub width_emu: Option<i64>,
    /// `cap`: `rnd`, `flat` or `sq`.
    pub cap: Option<String>,
    /// `cmpd`.
    pub compound: Option<String>,
    /// `a:prstDash`'s `val`.
    pub dash: Option<String>,
    /// The `a:ln`'s fill. `None` where it holds none.
    pub fill: Option<FillEntry>,
}

/// An outer shadow of an effect entry.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowEntry {
    /// `blurRad`, in EMU.
    pub blur_emu: i64,
    /// `dist`, in EMU.
    pub dist_emu: i64,
    /// `dir`, in 60000ths of a degree.
    pub dir: i64,
    /// `sx` and `sy` over 100000, 1 where the part states none.
    pub scale_x: f64,
    pub scale_y: f64,
    /// `kx` and `ky`, the skews, in 60000ths of a degree, 0 where the part states none. A `kx` or an `sy` other than identity makes the shadow an
    /// oblique one; `ky` is kept so that a theme written again says what it read.
    pub skew_x: i64,
    pub skew_y: i64,
    pub colour: ThemeColour,
}

/// An `a:glow` of an effect entry.
#[derive(Clone, Debug, PartialEq)]
pub struct GlowEntry {
    /// `rad`, in EMU. 0 where the part states none.
    pub radius_emu: i64,
    pub colour: ThemeColour,
}

/// An `a:rot`: latitude, longitude and revolution, in 60000ths of a degree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rotation3d {
    pub lat: i64,
    pub lon: i64,
    pub rev: i64,
}

/// An `a:camera`. `preset` is `prst` as text: a name the schema does not list is kept as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraEntry {
    pub preset: String,
    pub rotation: Option<Rotation3d>,
}

/// An `a:lightRig`: `rig` and `dir` as text, and its rotation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightRigEntry {
    pub rig: String,
    pub direction: String,
    pub rotation: Option<Rotation3d>,
}

/// An `a:scene3d`: the camera and the light rig, both of which the schema asks for. A backdrop is not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene3dEntry {
    pub camera: CameraEntry,
    pub light_rig: LightRigEntry,
}

/// An `a:bevelT` or `a:bevelB`, with the schema's defaults (76200, 76200, `circle`) where the part states none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BevelEntry {
    /// `w` and `h`, in EMU.
    pub width_emu: i64,
    pub height_emu: i64,
    /// `prst`, as text.
    pub preset: String,
}

/// An `a:sp3d`. What the part does not state is `None`: what a cell makes of an absent value is the evaluator's.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Shape3dEntry {
    /// `prstMaterial`, as text.
    pub material: Option<String>,
    /// `contourW`, `extrusionH` and `z`, in EMU.
    pub contour_width_emu: Option<i64>,
    pub extrusion_height_emu: Option<i64>,
    pub z_emu: Option<i64>,
    pub bevel_top: Option<BevelEntry>,
    pub bevel_bottom: Option<BevelEntry>,
    /// `a:extrusionClr` and `a:contourClr`.
    pub extrusion_colour: Option<ThemeColour>,
    pub contour_colour: Option<ThemeColour>,
}

/// An entry of `a:effectStyleLst`. The large parts are boxed: most entries of most themes hold none of them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct EffectEntry {
    pub outer_shadow: Option<ShadowEntry>,
    /// An `a:innerShdw` is there (and nothing is read from it).
    pub has_inner_shadow: bool,
    pub glow: Option<Box<GlowEntry>>,
    /// `a:softEdge`'s `rad`, in EMU.
    pub soft_edge_emu: Option<i64>,
    pub reflection: Option<Box<ReflectionEntry>>,
    pub scene3d: Option<Box<Scene3dEntry>>,
    pub sp3d: Option<Box<Shape3dEntry>>,
}

/// The three lists of an `a:fmtScheme` or a `vt:fmtConnectorScheme`. A position that could not be read is `None`. `a:bgFillStyleLst` is
/// not read: MS-VSDX's viewer ignores it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StyleLists {
    pub fills: Vec<Option<FillEntry>>,
    pub lines: Vec<Option<LineEntry>>,
    pub effects: Vec<Option<EffectEntry>>,
}

/// A `vt:lineStyle`'s `vt:lineEx` and its `vt:sketch`: what the line list's entry says that DrawingML has no place for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LineEx {
    /// `rndg`, in EMU.
    pub rounding_emu: Option<i64>,
    pub start: Option<u32>,
    pub start_size: Option<u32>,
    pub end: Option<u32>,
    pub end_size: Option<u32>,
    pub pattern: Option<u32>,
    /// The `vt:sketch` of the same `vt:lineStyle`: the line style draws its shapes sketched.
    pub sketch: Option<SketchEntry>,
}

/// A `vt:sketch`, each attribute as the part states it: what a cell makes of an absent one is the evaluator's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SketchEntry {
    /// `numPts`.
    pub points: Option<u32>,
    /// `lnAmp` and `fillAmp`, in 100000ths.
    pub line_amp: Option<i64>,
    pub fill_amp: Option<i64>,
    /// `lnWeight`, in EMU.
    pub line_weight_emu: Option<i64>,
}

/// A `vt:fillProps`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FillProps {
    pub pattern: Option<u32>,
}

/// A `vt:fontProps`: `style` is bit flags as in a `Style` cell, and `colour` is the `vt:color`.
#[derive(Clone, Debug, PartialEq)]
pub struct FontProps {
    pub style: Option<u32>,
    pub colour: Option<ThemeColour>,
}

/// A `vt:variationClrScheme`: `monotone` (false where absent) and the seven `vt:varColor`s.
#[derive(Clone, Debug, PartialEq)]
pub struct ColourVariant {
    pub monotone: bool,
    pub colours: [Option<Rgba>; 7],
}

/// One `vt:varStyle` of a style variant: the entry numbers it picks, counting from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VarStyle {
    pub fill_idx: Option<u32>,
    pub line_idx: Option<u32>,
    pub effect_idx: Option<u32>,
    pub font_idx: Option<u32>,
}

/// A `vt:variationStyleScheme`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StyleVariant {
    pub embellishment: Option<u32>,
    pub styles: Vec<VarStyle>,
}

/// Everything of the part that the theme functions read, in one place (see the module).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ThemeEntries {
    /// `vt:bkgnd`, the thirteenth colour.
    pub background: Option<Rgba>,
    /// `vt:variationClrSchemeLst`. Empty where the part has none.
    pub colour_variants: Vec<Option<ColourVariant>>,
    /// `vt:variationStyleSchemeLst`. Empty where the part has none.
    pub style_variants: Vec<Option<StyleVariant>>,
    /// `a:fmtScheme`.
    pub effect: StyleLists,
    /// `vt:fmtConnectorScheme`.
    pub connector: StyleLists,
    /// `vt:fmtSchemeLineStyles` and `vt:fmtConnectorSchemeLineStyles`: one more entry than the line list.
    pub line_ex: Vec<Option<LineEx>>,
    pub connector_line_ex: Vec<Option<LineEx>>,
    /// `vt:fillStyles`.
    pub fill_props: Vec<Option<FillProps>>,
    /// `vt:fontStyles` and `vt:connectorFontStyles`.
    pub fonts: Vec<Option<FontProps>>,
    pub connector_fonts: Vec<Option<FontProps>>,
}

impl ThemeEntries {
    /// The lists of the effect scheme, or of the connector scheme.
    pub fn lists(&self, connector: bool) -> &StyleLists {
        if connector { &self.connector } else { &self.effect }
    }

    /// The `vt:lineEx` list that goes with that scheme's line list.
    pub fn line_ex_for(&self, connector: bool) -> &[Option<LineEx>] {
        if connector { &self.connector_line_ex } else { &self.line_ex }
    }

    /// The font list of that scheme.
    pub fn fonts_for(&self, connector: bool) -> &[Option<FontProps>] {
        if connector { &self.connector_fonts } else { &self.fonts }
    }
}
