//! **Symbols** (S-R7, M18): signs, pictograms, hazard marks and weather marks, drawn by DiaCraft in its own sign frame (a rounded square, or a circle and a triangle for the
//! prohibition and warning signs). Each glyph is our own figure of the subject: nothing is traced from an ISO original or another application's drawing.
//!
//! * Our rule: where M18 names a Tabler glyph, DiaCraft draws its own simple figure of the same subject in this release; the Tabler files the spec maps are a named gap
//!   (they come through the icon path).

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::family_engineering_process::kit::paths;
use crate::stencil::family_general::figure::{Facts, enclosed, inked};
use crate::stencil::{MasterSpec, Units};

/// DiaCraft's rounded square sign frame.
const FRAME: &str =
    "~G 0.08 0 0.92 0 1 0.08 1 0.92 0.92 1 0.08 1 0 0.92 0 0.08; ~G 0.12 0.06 0.88 0.06 0.94 0.12 0.94 0.88 0.88 0.94 0.12 0.94 0.06 0.88 0.06 0.12";

/// The glyphs inside the frame, in drawing words (shares of the box, y up).
const GLYPHS: [(&str, &str); 34] = [
    ("zone", ZONE),
    ("no-sign", "~C 0.5 0.5 0.48; ~C 0.5 0.5 0.4; M 0.22 0.78 L 0.78 0.22"),
    ("no-smoking", "~C 0.5 0.5 0.48; M 0.22 0.78 L 0.78 0.22; ~R 0.2 0.44 0.68 0.52; ~R 0.7 0.44 0.78 0.52; M 0.74 0.56 A 0.74 0.7 0.78 0.63"),
    ("warning-sign", "~G 0.5 0.98 0.98 0.04 0.02 0.04; ~G 0.5 0.86 0.88 0.1 0.12 0.1; M 0.5 0.66 L 0.5 0.32; M 0.5 0.22 L 0.5 0.17"),
    ("square-box", "~R 0 0 1 1; ~R 0.06 0.06 0.94 0.94"),
    ("information", "M 0.5 0.7 L 0.5 0.66; M 0.42 0.55 L 0.52 0.55 L 0.52 0.25; M 0.42 0.25 L 0.6 0.25"),
    ("airport", "M 0.5 0.85 L 0.5 0.15; M 0.2 0.5 L 0.5 0.62 L 0.8 0.5; M 0.38 0.2 L 0.5 0.26 L 0.62 0.2"),
    (
        "rail-transportation",
        "~R 0.3 0.25 0.7 0.82; ~R 0.36 0.55 0.64 0.75; ~C 0.4 0.35 0.03; ~C 0.6 0.35 0.03; M 0.32 0.15 L 0.4 0.25; M 0.68 0.15 L 0.6 0.25",
    ),
    (
        "bus-station",
        "~R 0.28 0.2 0.72 0.82; ~R 0.33 0.52 0.67 0.75; ~C 0.36 0.32 0.03; ~C 0.64 0.32 0.03; M 0.33 0.2 L 0.33 0.13; M 0.67 0.2 L 0.67 0.13",
    ),
    (
        "bicycle",
        "~C 0.3 0.35 0.13; ~C 0.7 0.35 0.13; M 0.3 0.35 L 0.45 0.6 L 0.62 0.6 L 0.7 0.35; M 0.45 0.6 L 0.52 0.35 L 0.3 0.35; M 0.4 0.68 L 0.5 0.68",
    ),
    ("service-station", "~R 0.28 0.18 0.58 0.8; ~R 0.33 0.55 0.53 0.73; M 0.58 0.6 L 0.68 0.6 L 0.68 0.3 L 0.74 0.3 L 0.74 0.65 L 0.68 0.72"),
    ("men", "~C 0.5 0.8 0.07; M 0.38 0.68 L 0.62 0.68 L 0.62 0.45; M 0.38 0.68 L 0.38 0.45; M 0.44 0.6 L 0.44 0.15; M 0.56 0.6 L 0.56 0.15"),
    ("women", "~C 0.5 0.8 0.07; G 0.5 0.7 0.64 0.38 0.36 0.38; M 0.45 0.38 L 0.45 0.15; M 0.55 0.38 L 0.55 0.15"),
    ("handicap", "~C 0.45 0.8 0.06; M 0.45 0.72 L 0.45 0.5 L 0.62 0.5 L 0.7 0.3; ~C 0.42 0.38 0.17; M 0.45 0.62 L 0.58 0.62"),
    ("coffee", "~G 0.28 0.6 0.66 0.6 0.62 0.25 0.32 0.25; ~C 0.71 0.47 0.06; M 0.4 0.68 L 0.42 0.78; M 0.5 0.68 L 0.52 0.78; M 0.24 0.2 L 0.7 0.2"),
    ("dining", "M 0.35 0.82 L 0.35 0.15; M 0.3 0.82 L 0.3 0.62 L 0.4 0.62 L 0.4 0.82; M 0.62 0.15 L 0.62 0.82 L 0.7 0.6 L 0.62 0.5"),
    ("drinks", "~G 0.3 0.75 0.7 0.75 0.5 0.45; M 0.5 0.45 L 0.5 0.2; M 0.38 0.2 L 0.62 0.2; M 0.6 0.75 L 0.7 0.85"),
    ("telephone", "~G 0.3 0.75 0.42 0.78 0.46 0.66 0.4 0.6 0.55 0.42 0.62 0.48 0.74 0.42 0.7 0.3 0.6 0.27 0.33 0.52"),
    ("lodging", "M 0.15 0.3 L 0.85 0.3; M 0.15 0.65 L 0.15 0.22; M 0.85 0.45 L 0.85 0.22; ~R 0.35 0.3 0.85 0.45; ~C 0.25 0.38 0.06"),
    ("post", "~R 0.2 0.3 0.8 0.7; M 0.2 0.7 L 0.5 0.48 L 0.8 0.7"),
    ("park", "~G 0.35 0.85 0.52 0.4 0.18 0.4; M 0.35 0.4 L 0.35 0.2; ~G 0.65 0.75 0.8 0.38 0.5 0.38; M 0.65 0.38 L 0.65 0.2"),
    ("stair", "M 0.15 0.2 L 0.35 0.2 L 0.35 0.35 L 0.5 0.35 L 0.5 0.5 L 0.65 0.5 L 0.65 0.65 L 0.85 0.65; ~C 0.42 0.72 0.05; M 0.42 0.66 L 0.42 0.5"),
    (
        "trash-bin",
        "~G 0.4 0.6 0.72 0.6 0.68 0.15 0.44 0.15; M 0.36 0.65 L 0.76 0.65; ~C 0.25 0.75 0.05; M 0.25 0.69 L 0.25 0.4; M 0.25 0.6 L 0.36 0.55",
    ),
    (
        "fragile",
        "~G 0.35 0.82 0.65 0.82 0.6 0.55 0.4 0.55; M 0.5 0.55 L 0.5 0.25; M 0.38 0.2 L 0.62 0.2; M 0.5 0.82 L 0.46 0.72 L 0.53 0.66 L 0.48 0.58",
    ),
    (
        "radioactive",
        "~G 0.5 0.98 0.98 0.04 0.02 0.04; ~C 0.5 0.38 0.04; ~G 0.5 0.44 0.42 0.62 0.58 0.62; ~G 0.44 0.34 0.3 0.22 0.36 0.38; ~G 0.56 0.34 0.7 0.22 0.64 0.38",
    ),
    ("biohazard", "~C 0.5 0.5 0.08; ~C 0.5 0.68 0.15; ~C 0.35 0.42 0.15; ~C 0.65 0.42 0.15"),
    (
        "recycle-1",
        "M 0.5 0.82 L 0.28 0.42; M 0.32 0.32 L 0.72 0.32; M 0.78 0.42 L 0.58 0.78; G 0.28 0.42 0.22 0.52 0.34 0.5; G 0.72 0.32 0.66 0.24 0.66 0.4; G 0.58 0.78 0.66 0.76 0.6 0.68",
    ),
    ("recycle-2", "~C 0.5 0.5 0.28; G 0.78 0.5 0.72 0.6 0.84 0.6; G 0.36 0.26 0.32 0.16 0.26 0.28; G 0.36 0.74 0.44 0.82 0.3 0.84"),
    (
        "sunny",
        "~C 0.5 0.5 0.18; M 0.5 0.75 L 0.5 0.92; M 0.5 0.25 L 0.5 0.08; M 0.75 0.5 L 0.92 0.5; M 0.25 0.5 L 0.08 0.5; M 0.68 0.68 L 0.8 0.8; M 0.32 0.32 L 0.2 0.2; M 0.68 0.32 L 0.8 0.2; M 0.32 0.68 L 0.2 0.8",
    ),
    (
        "partly-cloudy",
        "~C 0.35 0.65 0.12; M 0.35 0.9 L 0.35 0.98; M 0.12 0.65 L 0.05 0.65; M 0.18 0.82 L 0.12 0.88; ~G 0.3 0.15 0.85 0.15 0.92 0.3 0.82 0.45 0.65 0.5 0.5 0.42 0.32 0.4 0.25 0.28",
    ),
    ("cloudy", "~G 0.12 0.15 0.85 0.15 0.95 0.4 0.82 0.65 0.62 0.75 0.45 0.65 0.25 0.62 0.08 0.4"),
    (
        "rain",
        "~G 0.15 0.45 0.82 0.45 0.9 0.62 0.8 0.78 0.62 0.84 0.45 0.78 0.28 0.75 0.12 0.6; M 0.3 0.35 L 0.25 0.2; M 0.5 0.35 L 0.45 0.2; M 0.7 0.35 L 0.65 0.2",
    ),
    ("lightning", "G 0.55 0.95 0.3 0.45 0.48 0.45 0.4 0.05 0.7 0.58 0.52 0.58"),
    (
        "storm",
        "~G 0.15 0.45 0.82 0.45 0.9 0.62 0.8 0.78 0.62 0.84 0.45 0.78 0.28 0.75 0.12 0.6; G 0.55 0.42 0.42 0.22 0.52 0.22 0.46 0.05 0.62 0.28 0.52 0.28; M 0.3 0.35 L 0.26 0.22; M 0.72 0.35 L 0.68 0.22",
    ),
];

/// The masters drawn without the square frame: the prohibition, warning and hazard signs, the weather marks and the frames themselves.
const UNFRAMED: [&str; 14] = [
    "zone",
    "no-sign",
    "no-smoking",
    "warning-sign",
    "square-box",
    "radioactive",
    "biohazard",
    "recycle-1",
    "recycle-2",
    "sunny",
    "partly-cloudy",
    "cloudy",
    "rain",
    "lightning",
];

/// The outline of the Zone.
const ZONE: &str = "G 0.08 0 0.92 0 1 0.08 1 0.92 0.92 1 0.08 1 0 0.92 0 0.08";
/// The empty middle of the Zone.
const ZONE_MIDDLE: &str = "~R 0.15 0.15 0.85 0.85";

/// The Zone, a thick frame with an empty middle (M18): its own line is off, so the frame is the member "Figure", filled between the outline and the middle.
fn zone(facts: &Facts, fig: &mut Figure) {
    looks::words(fig, "^R 0 0 1 1");
    let (width, height) = facts.metric_mm;
    let aspect = width / height;
    let ring = [paths(ZONE, aspect), paths(ZONE_MIDDLE, aspect)].concat();
    fig.pen.member(inked("Figure", enclosed(&ring, (width / 25.4, height / 25.4))));
}

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    if short == "zone" {
        zone(facts, fig);
        return;
    }
    let Some((_, glyph)) = GLYPHS.iter().find(|(id, _)| *id == short) else {
        looks::plain(facts, fig);
        return;
    };
    let framed = !UNFRAMED.contains(&short) && short != "storm";
    let text = if framed { format!("{FRAME}; {glyph}") } else { format!("^R 0 0 1 1; {glyph}") };
    looks::words(fig, &text);
}
