//! The colours a theme gives a colour palette, and what picking one writes ( `docs/commands/themes.md`).
//!
//! A theme pick is a formula, so that the colour follows the theme: `THEMEGUARD(THEMEVAL("AccentColor2"))`, or with a tint
//! `THEMEGUARD(MSOTINT(THEMEVAL("AccentColor2"),40))`.
//! A Standard Colors pick is the fixed colour `RGB(r,g,b)`, which no theme changes. The palette is [`colours`]:
//! ten [`COLUMNS`], the third and fourth repeating Light and Dark, with the shade rows of each, seven variant colours and ten standard colours. Each
//! swatch is worked out by the evaluator, on a copy of the drawing with the formula in a scratch cell of the page ([`evaluate_picks`]), so what the
//! palette shows and what a pick writes cannot differ.

mod swatch;
mod theme_pick;

pub use swatch::Swatch;
pub use theme_pick::ThemePick;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Value as Calc};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, SheetRef, WriteOrigin};

use super::apply::selection_of;
use crate::draw::Problem;
use crate::formatting::Rgb;

/// The steps the evaluator may spend on the palette of one page: a call of `THEMEVAL` is a handful, and the palette is sixty-one of them.
const PALETTE_STEPS: u64 = 4_000_000;

/// The prefix of a theme pick in a command's parameter: `theme:accent2:40`.
pub(crate) const PICK_PREFIX: &str = "theme:";

/// The largest tint a pick holds, in percent (holds `delta` to -100 to 100).
const MAX_TINT: i8 = 100;

/// The columns of the Theme Colors section, left to right: ten. The third and fourth repeat the first two until a source settles what they are.
pub const COLUMNS: [ThemeSlot; 10] = [
    ThemeSlot::Light,
    ThemeSlot::Dark,
    ThemeSlot::Light,
    ThemeSlot::Dark,
    ThemeSlot::Accent(1),
    ThemeSlot::Accent(2),
    ThemeSlot::Accent(3),
    ThemeSlot::Accent(4),
    ThemeSlot::Accent(5),
    ThemeSlot::Accent(6),
];

/// A standard colour: our own set of ten (ten swatches and no page lists them), picked for this application, from dark
/// red round to purple.
pub const STANDARD_COLOURS: [(&str, Rgb); 10] = [
    ("Dark Red", Rgb(0xA6, 0x1C, 0x1C)),
    ("Red", Rgb(0xE5, 0x39, 0x35)),
    ("Orange", Rgb(0xF5, 0x7C, 0x00)),
    ("Yellow", Rgb(0xFD, 0xD8, 0x35)),
    ("Light Green", Rgb(0x8B, 0xC3, 0x4A)),
    ("Green", Rgb(0x2E, 0x9E, 0x4F)),
    ("Light Blue", Rgb(0x29, 0xB6, 0xF6)),
    ("Blue", Rgb(0x1E, 0x6F, 0xD9)),
    ("Dark Blue", Rgb(0x17, 0x35, 0x8F)),
    ("Purple", Rgb(0x7B, 0x3F, 0xB5)),
];

/// A colour a theme names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSlot {
    /// `lt1`, the theme's light colour (`THEMEVAL("Light")`).
    Light,
    /// `dk1`, the theme's dark colour (`THEMEVAL("Dark")`).
    Dark,
    /// The theme's background (`THEMEVAL("BackgroundColor")`).
    Background,
    /// One of the six accents, 1 to 6 (`THEMEVAL("AccentColor")`, `"AccentColor2"` and on).
    Accent(u8),
    /// One of the seven colours of the page's colour variant, 1 to 7 (`THEMEVAL("VariantColor1")` and on).
    Variant(u8),
}

/// A column of the Theme Colors section: the colour and its five shades under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Where the column stands, 1 to 10, left to right: two columns name the same colour (the third repeats the first), so the slot alone does not say which is which.
    pub column: usize,
    pub slot: ThemeSlot,
    /// The colour itself, then its shades, top to bottom (six swatches).
    pub swatches: Vec<Swatch>,
}

/// What a palette shows for a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub page: u32,
    /// Whether the page selects a theme. With none, the colours are the table that `THEMEVAL` gives with no theme, which is what a pick would be worked out to.
    pub themed: bool,
    pub columns: Vec<Column>,
    /// The seven colours of the page's colour variant.
    pub variants: Vec<Swatch>,
}

impl ThemeSlot {
    /// The name `THEMEVAL` is asked for the colour by (`AccentColor` is the first accent: there is no `AccentColor1`).
    fn themeval_name(self) -> String {
        match self {
            ThemeSlot::Light => "Light".to_owned(),
            ThemeSlot::Dark => "Dark".to_owned(),
            ThemeSlot::Background => "BackgroundColor".to_owned(),
            ThemeSlot::Accent(1) => "AccentColor".to_owned(),
            ThemeSlot::Accent(n) => format!("AccentColor{n}"),
            ThemeSlot::Variant(n) => format!("VariantColor{n}"),
        }
    }

    /// The word a command takes for it: `light`, `dark`, `background`, `accent1` to `accent6`, `variant1` to `variant7`.
    pub fn id(self) -> String {
        match self {
            ThemeSlot::Light => "light".to_owned(),
            ThemeSlot::Dark => "dark".to_owned(),
            ThemeSlot::Background => "background".to_owned(),
            ThemeSlot::Accent(n) => format!("accent{n}"),
            ThemeSlot::Variant(n) => format!("variant{n}"),
        }
    }

    /// The caption a palette gives it: `Accent 2`.
    pub fn label(self) -> String {
        match self {
            ThemeSlot::Light => "Light".to_owned(),
            ThemeSlot::Dark => "Dark".to_owned(),
            ThemeSlot::Background => "Background".to_owned(),
            ThemeSlot::Accent(n) => format!("Accent {n}"),
            ThemeSlot::Variant(n) => format!("Variant {n}"),
        }
    }

    /// The slot a word names: its [`id`](ThemeSlot::id), or the name `THEMEVAL` takes (`AccentColor2`), without regard to case.
    pub fn parse(word: &str) -> Option<ThemeSlot> {
        let word = word.trim().to_ascii_lowercase();
        let numbered = |prefix: &str, longer: &str, most: u8| -> Option<u8> {
            let digits = word.strip_prefix(longer).or_else(|| word.strip_prefix(prefix))?;
            let n: u8 = digits.parse().ok()?;
            (1..=most).contains(&n).then_some(n)
        };
        match word.as_str() {
            "light" => return Some(ThemeSlot::Light),
            "dark" => return Some(ThemeSlot::Dark),
            "background" | "backgroundcolor" => return Some(ThemeSlot::Background),
            // THEMEVAL's first accent has no number.
            "accentcolor" => return Some(ThemeSlot::Accent(1)),
            _ => {}
        }
        if let Some(n) = numbered("accent", "accentcolor", 6) {
            return Some(ThemeSlot::Accent(n));
        }
        numbered("variant", "variantcolor", 7).map(ThemeSlot::Variant)
    }
}

/// The tints of a column's five shade rows under its colour (the colour itself is the top row). Accents are lightened three times and darkened twice, light colours
/// darkened five times and dark colours lightened five times (the tints the files saved by the reference app of the sample files hold are 80, 60, 40, -25 and -50 on an accent, 5 to 50 on
/// `Dark` and -5 to -50 on `Light`).
pub fn shades(slot: ThemeSlot) -> [i8; 5] {
    match slot {
        ThemeSlot::Light | ThemeSlot::Background => [-5, -15, -25, -35, -50],
        ThemeSlot::Dark => [50, 35, 25, 15, 5],
        ThemeSlot::Accent(_) | ThemeSlot::Variant(_) => [80, 60, 40, -25, -50],
    }
}

/// The name of a colour in words, for a swatch's tooltip: `Turquoise` ("Turquoise, Accent 6, Darker 25%"). The names are ours, by hue,
/// with `Light` or `Dark` in front of a hue that is very light or dark, and the greys by lightness.
fn colour_name(Rgb(r, g, b): Rgb) -> String {
    let (r, g, b) = (f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    if s < 0.12 {
        return match l {
            l if l < 0.1 => "Black",
            l if l < 0.35 => "Dark grey",
            l if l < 0.7 => "Grey",
            l if l < 0.93 => "Light grey",
            _ => "White",
        }
        .to_owned();
    }
    let hue = if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let base = match hue {
        h if !(15.0..345.0).contains(&h) => "red",
        h if h < 40.0 => "orange",
        h if h < 65.0 => "yellow",
        h if h < 165.0 => "green",
        h if h < 200.0 => "turquoise",
        h if h < 255.0 => "blue",
        h if h < 290.0 => "purple",
        _ => "pink",
    };
    let prefix = if l > 0.8 {
        "Light "
    } else if l < 0.28 {
        "Dark "
    } else {
        ""
    };
    let word = format!("{prefix}{base}");
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or(word)
}

/// The colours the formulas of `picks` work out to on `page` of `doc`, in order. The formulas are put in scratch cells of a copy of the page's sheet, so the drawing is not touched, and
/// each is evaluated by `calc` as the cell would be.
pub fn evaluate_picks(doc: &Document, page: u32, picks: &[ThemePick]) -> Result<Vec<Option<Rgb>>, Problem> {
    let formulas: Vec<String> = picks.iter().map(|pick| pick.formula()).collect();
    evaluate_colour_formulas(doc, page, &formulas)
}

/// The colours the formulas `formulas` work out to on `page` of `doc`, in order, as [`evaluate_picks`] does for the formulas of picks: each in a scratch cell of a copy of the page's sheet.
pub(crate) fn evaluate_colour_formulas(doc: &Document, page: u32, formulas: &[String]) -> Result<Vec<Option<Rgb>>, Problem> {
    if doc.page(page).is_none() {
        return Err(Problem::bad(format!("there is no page {page}")));
    }
    let mut scratch = doc.clone();
    let name = |n: usize| format!("ScratchColor{n}");
    let writes: Vec<CellWrite> = formulas
        .iter()
        .enumerate()
        .map(|(n, formula)| CellWrite {
            addr: CellAddr::direct(&name(n)),
            edit: CellEdit::Cell(Cell::with_formula(formula, None)),
            origin: WriteOrigin::Drawing,
        })
        .collect();
    scratch.write_cells(&SheetRef::Page(page), writes)?;
    let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(PALETTE_STEPS));
    let mut evaluator = Evaluator::new(&scratch, &mut ctx);
    Ok((0..formulas.len())
        .map(|n| match evaluator.evaluate(&CellAddress::new(SheetRef::Page(page), CellAddr::direct(&name(n)))) {
            Calc::Color(c) => Some(Rgb(c.r, c.g, c.b)),
            _ => None,
        })
        .collect())
}

/// The colour a pick comes to on `page`.
pub fn pick_colour(doc: &Document, page: u32, pick: ThemePick) -> Option<Rgb> {
    evaluate_picks(doc, page, &[pick]).ok().and_then(|found| found.first().copied().flatten())
}

/// The palette of `page`: the Theme Colors columns with their shades and the seven Variant Colors, each worked out as a cell holding the pick's formula would be. A colour two columns
/// share is worked out once and its swatches given to both.
pub fn colours(doc: &Document, page: u32) -> Result<Palette, Problem> {
    let themed = selection_of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.is_themed();
    // The colours the columns name, each once and in the order of their first column: the ten columns name eight.
    let mut slots: Vec<ThemeSlot> = Vec::with_capacity(COLUMNS.len());
    for slot in COLUMNS {
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    }
    let mut picks: Vec<ThemePick> = Vec::with_capacity(slots.len() * 6 + 7);
    for slot in &slots {
        picks.push(ThemePick { slot: *slot, tint: 0 });
        picks.extend(shades(*slot).into_iter().map(|tint| ThemePick { slot: *slot, tint }));
    }
    picks.extend((1..=7).map(|n| ThemePick { slot: ThemeSlot::Variant(n), tint: 0 }));
    let found = evaluate_picks(doc, page, &picks)?;
    let mut swatches = picks.into_iter().zip(found).map(|(pick, colour)| Swatch { pick, colour });
    let worked: Vec<(ThemeSlot, Vec<Swatch>)> = slots.iter().map(|slot| (*slot, swatches.by_ref().take(6).collect())).collect();
    let variants = swatches.collect();
    let columns = COLUMNS
        .iter()
        .enumerate()
        .map(|(at, slot)| Column {
            column: at.saturating_add(1),
            slot: *slot,
            swatches: worked.iter().find(|(held, _)| held == slot).map(|(_, found)| found.clone()).unwrap_or_default(),
        })
        .collect();
    Ok(Palette { page, themed, columns, variants })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/palette/tests.rs"]
mod tests;
