//! DiaCraft fonts: the font database, the stand-ins for names the machine lacks, what a layout reads from a face (advances, raised and lowered letters, the lines it recommends, outlines) and OpenType shaping.
//!
//! **Where faces come from, in the order a name is searched:** faces a caller adds ([`FontDb::add_font_data`]), the craft-fonts faces built in when
//! `CRAFT_FONTS_DIR` named a checkout at build time, the machine's faces, and last the bundled Hack, Ubuntu Light and DejaVu Sans,
//! with the handwriting face ([`HANDWRITING_FAMILY`]) on a desktop build, which draws only where it is named or where nothing else has a letter. A name nothing
//! has gets a stand-in ([`standin`]). No Microsoft face is bundled, and the crate builds, tests and runs with none of the optional sources.
//! **The web build:** the machine's font folders are read behind one seam, `system`, which does nothing on `wasm32`; a browser shell hands in font bytes.
//! **Hostile input:** font files and names come from the machine and from drawings. Every table read is bounds-checked by `skrifa` and `harfrust`, and names,
//! glyphs, files and folders are capped (`catalog`, `system`); a damaged face is skipped once and never fails a lookup.
//! **The font reader:** a face holds one `skrifa::Font`, which `harfrust` shapes and everything else reads; no type of either crate is in this crate's API.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod script;
pub mod standin;

mod catalog;
mod db;
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the advance and weight are clamped to their OpenType fields")]
mod face;
mod system;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;

pub use catalog::{Hint, Origin};
pub use db::{AddReport, Cover, CoverStep, CoverTrace, FontDb, FontStyle, MatchKind, Resolved, Verdict, is_ignorable};
pub use face::{Face, Outline, ScriptBox, ShapeParams, ShapedGlyph, Stroke};
pub use kurbo::BezPath;
pub use script::{FontSlot, ScriptTag};
pub use standin::GenericClass;
pub use system::{font_dirs, xdg_font_dirs};
pub use test_support::work;

/// The family name of the handwriting face DiaCraft carries: Caveat, under the SIL Open Font
/// License, the upstream file unchanged (`faces/handwriting/`). A desktop build holds it among the bundled faces, so
/// [`FontDb::families`] lists it and [`FontDb::resolve`] finds it by this name. The web module does not carry it: a browser shell
/// fetches the file and hands it in with [`FontDb::add_font_data`]. A search for a face that has a letter the named faces lack looks at
/// it after every other face.
pub const HANDWRITING_FAMILY: &str = "Caveat";

/// The two DejaVu Sans faces every build carries: Regular, then Bold. The themes name DejaVu Sans, release 2.37, the upstream files
/// unchanged (`faces/dejavu/`), under the DejaVu fonts licence (the Bitstream Vera licence, public domain changes and the Arev fonts
/// licence; `faces/dejavu/LICENSE`). **Every build carries its Regular and its Bold, the web module too**, so a drawing in those
/// themes is measured and broken into lines alike on every machine and in the browser. A face of this name the machine has comes
/// first, as an installed face does.
pub(crate) static DEJAVU_SANS_FACES: [&[u8]; 2] = [
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/dejavu/DejaVuSans.ttf")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/dejavu/DejaVuSans-Bold.ttf")),
];

/// A face from the optional craft-fonts build input (empty unless `CRAFT_FONTS_DIR` was set when building: see `build.rs`).
pub(crate) struct CraftFont {
    pub family: &'static str,
    pub style: &'static str,
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/craft_fonts.rs"));

// `HANDWRITING_FACE`: the handwriting face's bytes, or none on `wasm32` (see `build.rs`).
include!(concat!(env!("OUT_DIR"), "/handwriting.rs"));

/// Is `face` one of the two DejaVu Sans faces every build carries, and not a face of that name the machine has?
/// The window takes its interface faces and its faces for Arabic and Hebrew from the machine alone (`ui-egui/src/fonts.rs`), as it did
/// before the faces were carried: the carried ones are for a drawing's words.
pub fn is_carried_dejavu_sans(face: &Face) -> bool {
    let data = face.data();
    DEJAVU_SANS_FACES.iter().any(|bytes| bytes.as_ptr() == data.as_ptr() && bytes.len() == data.len())
}

/// How many faces the build embedded from craft-fonts: 0 unless `CRAFT_FONTS_DIR` was set when this crate was built.
pub fn craft_font_count() -> usize {
    CRAFT_FONTS.len()
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/fonts/test_support.rs"]
pub mod test_support;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/fonts/src/lib/synth.rs"]
pub mod synth;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/fonts/src/lib/kani_proofs.rs"]
mod kani_proofs;
