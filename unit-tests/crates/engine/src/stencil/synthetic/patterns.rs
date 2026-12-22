//! A family of the tests' own: one stencil of pattern masters, as the stencils of custom patterns declare theirs, installed beside the shipped ones. **Compiled only with the
//! `test-support` feature.** Its series is far past every band of a family (`family.rs`), and no shipped stencil meets it.
//!
//! [`STENCIL`] (`syn-pat`, series 60,100) holds a fill pattern of each tiling ([`BRICKS`] repeated, [`BADGE`] centred, [`STRETCH`] stretched, [`SCALED`] repeated and scaled with the page), two
//! line patterns ([`ZIGZAG`] deformed and scaled, [`DASHES`] tiled) and a master that is no pattern ([`PLAIN`]). A fill tile is a blue square inset in its box; a line tile is a zigzag across its box.

use super::super::catalogue::Catalogue;
use super::super::dress::{Dress, More};
use super::super::family::{FAMILIES, Family};
use super::super::look::Flag;
use super::super::meta::{Catalog, LineMode, Pattern, Tiling};
use super::super::{MasterSpec, Outline, PathSpec, Seg, StencilSpec, TextBox, fh, fw, tree};
use super::{Installed, hold};

/// The stencil.
pub const STENCIL: &str = "syn-pat";
/// A fill pattern repeated: flags 4.
pub const BRICKS: &str = "syn-pat.bricks";
/// A fill pattern of one centred copy: flags 4100.
pub const BADGE: &str = "syn-pat.badge";
/// A fill pattern of one stretched copy: flags 8196.
pub const STRETCH: &str = "syn-pat.stretch";
/// A fill pattern repeated and scaled with the page: flags 16388.
pub const SCALED: &str = "syn-pat.scaled";
/// A line pattern deformed along the line and scaled with the page: flags 65.
pub const ZIGZAG: &str = "syn-pat.zigzag";
/// A line pattern tiled: flags 17.
pub const DASHES: &str = "syn-pat.dashes";
/// A master of the stencil that is no pattern: flags 0.
pub const PLAIN: &str = "syn-pat.plain";

/// The names of the masters, by id, in the stencil's order.
pub const NAMES: [(&str, &str); 7] = [
    (BRICKS, "Pattern Bricks"),
    (BADGE, "Pattern Badge"),
    (STRETCH, "Pattern Stretch"),
    (SCALED, "Pattern Scaled"),
    (ZIGZAG, "Pattern Zigzag"),
    (DASHES, "Pattern Dashes"),
    (PLAIN, "Pattern Plain"),
];

const SERIES: u16 = 60_100;

/// A blue square inset by a tenth of the box on each side.
static SQUARE: [(f64, f64); 5] = [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9), (0.1, 0.1)];
static BLUE: Dress = Dress { fill: Some("RGB(0,0,255)"), fill_pattern: Some(1), line_pattern: Some(Flag::Off), ..Dress::NONE };
static BLUE_MORE: More = More { dress: Some(&BLUE), hidden: false, brings: &[] };

/// A zigzag from the box's lower-left corner up to the middle of its top and down to its lower-right corner, outlined and not filled.
static ZIGZAG_PATH: [PathSpec; 1] = [PathSpec {
    fill: false,
    segs: &[Seg::Move(fw(0.0), fh(0.0)), Seg::Line(fw(0.5), fh(1.0)), Seg::Line(fw(1.0), fh(0.0))],
    no_show: Flag::Off,
    no_line: Flag::Off,
}];

static LINE: Dress = Dress { fill_pattern: Some(0), ..Dress::NONE };
static LINE_MORE: More = More { dress: Some(&LINE), hidden: false, brings: &[] };

static BRICKS_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }), ..Catalog::NONE };
static BADGE_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Fill { tiling: Tiling::Centre, scaled: false }), ..Catalog::NONE };
static STRETCH_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Fill { tiling: Tiling::Stretch, scaled: false }), ..Catalog::NONE };
static SCALED_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }), ..Catalog::NONE };
static ZIGZAG_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: true }), ..Catalog::NONE };
static DASHES_CATALOG: Catalog = Catalog { pattern: Some(Pattern::Line { mode: LineMode::Tiled, scaled: false }), ..Catalog::NONE };

fn fill_master(at: u16, id: &'static str, name: &'static str) -> MasterSpec {
    MasterSpec { identity: (SERIES, at), more: &BLUE_MORE, id, name, width: 0.5, height: 0.5, outline: Outline::Polygon(&SQUARE), points: &[] }
}

fn line_master(at: u16, id: &'static str, name: &'static str) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        more: &LINE_MORE,
        id,
        name,
        width: 0.5,
        height: 0.2,
        outline: Outline::Paths { paths: &ZIGZAG_PATH, text: TextBox::FULL },
        points: &[],
    }
}

fn family() -> &'static Family {
    let masters: &'static [MasterSpec] = Box::leak(Box::new([
        fill_master(1, BRICKS, NAMES[0].1),
        fill_master(2, BADGE, NAMES[1].1),
        fill_master(3, STRETCH, NAMES[2].1),
        fill_master(4, SCALED, NAMES[3].1),
        line_master(5, ZIGZAG, NAMES[4].1),
        line_master(6, DASHES, NAMES[5].1),
        fill_master(7, PLAIN, NAMES[6].1),
    ]));
    let stencils = vec![StencilSpec::closed(STENCIL, "Pattern Fixtures", &tree::GENERAL, masters)];
    let catalog: Vec<((u16, u16), &'static Catalog)> = vec![
        ((SERIES, 1), &BRICKS_CATALOG),
        ((SERIES, 2), &BADGE_CATALOG),
        ((SERIES, 3), &STRETCH_CATALOG),
        ((SERIES, 4), &SCALED_CATALOG),
        ((SERIES, 5), &ZIGZAG_CATALOG),
        ((SERIES, 6), &DASHES_CATALOG),
    ];
    Box::leak(Box::new(Family {
        stencils: Box::leak(stencils.into_boxed_slice()),
        series: &[(STENCIL, SERIES)],
        catalog: Box::leak(catalog.into_boxed_slice()),
        ..Family::EMPTY
    }))
}

/// The shipped stencils and the shipped families, and then the family above.
fn build() -> &'static Catalogue {
    let family = family();
    let mut stencils: Vec<StencilSpec> = super::super::shipped_stencils().to_vec();
    stencils.extend(family.stencils.iter().copied());
    let mut families: Vec<&'static Family> = FAMILIES.to_vec();
    families.push(family);
    Box::leak(Box::new(Catalogue::with_families(Box::leak(stencils.into_boxed_slice()), Box::leak(families.into_boxed_slice()))))
}

/// For as long as it lives, the engine of the calling thread reads the shipped stencils and the pattern fixtures. **Make the session after it.**
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: std::cell::Cell<Option<&'static Catalogue>> = const { std::cell::Cell::new(None) };
    }
    hold(&BUILT, build)
}
