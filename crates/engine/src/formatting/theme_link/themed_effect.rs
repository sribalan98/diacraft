//! An effect whose cells a theme can answer.

use super::super::quick::SHADOW_CELLS;

/// The glow's cells a theme answers.
const GLOW_CELLS: [&str; 3] = ["GlowColor", "GlowColorTrans", "GlowSize"];

/// The reflection's.
const REFLECTION_CELLS: [&str; 4] = ["ReflectionBlur", "ReflectionDist", "ReflectionSize", "ReflectionTrans"];

/// The soft edges'.
const SOFT_EDGES_CELLS: [&str; 1] = ["SoftEdgesSize"];

/// The top bevel's, with its contour, material and light. The bottom bevel and the depth have no theme entry.
const BEVEL_CELLS: [&str; 8] = [
    "BevelTopType",
    "BevelTopWidth",
    "BevelTopHeight",
    "BevelContourColor",
    "BevelContourSize",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
];

/// The sketch's four amounts. `SketchEnabled` is a theme cell too and is painted as a constant, and so is `SketchSeed`.
const SKETCH_CELLS: [&str; 4] = ["SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"];

/// An effect whose cells a theme can answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemedEffect {
    Shadow,
    Glow,
    Reflection,
    SoftEdges,
    Bevel,
    Sketch,
}

impl ThemedEffect {
    /// The cells of the effect that are passed on as a link with the theme: **the one list** of what the Format Painter links.
    ///
    /// The shadow's, the top bevel's type and width and the sketch's are read from the reference application. The glow, the reflection, the soft edges and the bevel's
    /// contour, material and light are linked by the same rule, until a reading of them says otherwise; leaving a cell out of this list
    /// paints it as a constant.
    pub fn cells(self) -> &'static [&'static str] {
        match self {
            ThemedEffect::Shadow => &SHADOW_CELLS,
            ThemedEffect::Glow => &GLOW_CELLS,
            ThemedEffect::Reflection => &REFLECTION_CELLS,
            ThemedEffect::SoftEdges => &SOFT_EDGES_CELLS,
            ThemedEffect::Bevel => &BEVEL_CELLS,
            ThemedEffect::Sketch => &SKETCH_CELLS,
        }
    }

    /// The effect's key in `effects_theme` of `shape.formatting` (the shadow has a key of its own, `shadow_theme`).
    pub fn key(self) -> &'static str {
        match self {
            ThemedEffect::Shadow => "shadow",
            ThemedEffect::Glow => "glow",
            ThemedEffect::Reflection => "reflection",
            ThemedEffect::SoftEdges => "soft_edges",
            ThemedEffect::Bevel => "bevel",
            ThemedEffect::Sketch => "sketch",
        }
    }

    /// The effect in words, for a refusal.
    pub fn words(self) -> &'static str {
        match self {
            ThemedEffect::SoftEdges => "soft edges",
            other => other.key(),
        }
    }
}
