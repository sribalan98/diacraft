//! The link with the theme that the cells of a shape's effects hold, as the Format Painter passes it on:
//! which cells of an effect call `THEMEVAL()`, and the whole numbers the call reads.
//!
//! `shape.formatting` reads it ([`ThemeLink`] for each effect), and `shape.shadow`, `shape.glow`, `shape.reflection`, `shape.soft_edges`,
//! `shape.bevel` and `shape.sketch` write it back with `theme` ([`plan_theme_link`]), so that the shape painted draws the source's effect and follows
//! a later theme change as the source does. **Which cells can be a link** is [`ThemedEffect::cells`], the one list. A cell not in it is painted as
//! the constant the source shows: the bottom bevel, the depth, the 3-D rotation, and the sketch's switch and seed.

mod themed_effect;

pub use themed_effect::ThemedEffect;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, SheetRef, Source, cell_info};

use super::look::Reader;
use super::quick::SCHEME_CELLS;
use super::{Edits, New, local_cell};

/// The cells of a shape the theme's call reads for its effects, beside the scheme cells: the entry of the effect list the effect is, and the colour that stands for the theme's
/// `phClr`. The sketch's line style is picked by the same entry number.
const QUICK_CELLS: [&str; 2] = ["QuickStyleEffectsMatrix", "QuickStyleShadowColor"];

/// The numbers a [`ThemeLink`] carries: the Quick Style cells above and the eight scheme cells, in this order.
pub const THEME_NUMBER_CELLS: [&str; 10] = [
    QUICK_CELLS[0],
    QUICK_CELLS[1],
    SCHEME_CELLS[0],
    SCHEME_CELLS[1],
    SCHEME_CELLS[2],
    SCHEME_CELLS[3],
    SCHEME_CELLS[4],
    SCHEME_CELLS[5],
    SCHEME_CELLS[6],
    SCHEME_CELLS[7],
];

/// The most a whole number of the theme's cells is (`ColorSchemeIndex` 65535 names a custom colour set).
pub const THEME_NUMBER_MAX: u32 = 65_535;

/// How the cells of one effect of a shape follow the theme: the cells that hold the call `THEMEVAL()`, and the whole numbers the call reads on the sheet of the shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeLink {
    /// In the order of [`ThemedEffect::cells`].
    pub cells: Vec<&'static str>,
    /// In the order of [`THEME_NUMBER_CELLS`].
    pub quick: Vec<(&'static str, u32)>,
}

impl ThemeLink {
    /// Whether it names neither a cell nor a number.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.quick.is_empty()
    }

    /// Whether the cell `name` is one the link makes the theme's call.
    pub fn names(&self, name: &str) -> bool {
        self.cells.contains(&name)
    }
}

/// Whether `link` names the cell `name`; no link names none.
pub(super) fn linked(link: Option<&ThemeLink>, name: &str) -> bool {
    link.is_some_and(|link| link.names(name))
}

/// Whether the cell found at `name` of the sheet holds the call `THEMEVAL()`: the shape's own, a master's or a style's (`F="Inh"` finds the one the shape inherits). A call with a
/// value saved beside it counts, as a file the reference application saved holds it; a cell with no formula, or one that calls nothing of the theme, does not.
pub(super) fn calls_theme(r: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    r.res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| {
        found.reads_theme()
            || found.formula.cell.is_some_and(|cell| matches!(&cell.formula, FormulaSlot::Local(formula) if formula.calls("THEMEVAL")))
    })
}

/// How the cells of `effect` of the shape at `sheet` follow the theme: the cells that call `THEMEVAL()` and the whole numbers the call reads. `None` where no cell of the effect
/// does, an effect of constants.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 0 to THEME_NUMBER_MAX")]
pub(super) fn link_of(r: &Reader<'_, '_>, sheet: &SheetRef, effect: ThemedEffect) -> Option<ThemeLink> {
    let cells: Vec<&'static str> = effect.cells().iter().copied().filter(|name| calls_theme(r, sheet, name)).collect();
    if cells.is_empty() {
        return None;
    }
    let quick = THEME_NUMBER_CELLS
        .iter()
        .filter_map(|name| {
            let n = r.held(sheet, &CellAddr::direct(name))?.number()?;
            let whole = n.is_finite() && n.fract() == 0.0 && (0.0..=f64::from(THEME_NUMBER_MAX)).contains(&n);
            whole.then_some((*name, n as u32))
        })
        .collect();
    Some(ThemeLink { cells, quick })
}

/// Whether the shape reads the theme in the cell `name` already: it holds the theme's call itself, or it holds no formula of its own there and its master or a style does.
fn follows_theme_already(r: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    let addr = CellAddr::direct(name);
    r.reads_theme(sheet, &addr)
        || (r.res.resolve(sheet, &addr).is_some_and(|found| found.formula.source != Source::Local) && calls_theme(r, sheet, name))
}

/// Whether the shape's master or one of its styles calls the theme in the cell `name`: what the shape would read there if it held no cell of its own. The walk is the one
/// [`diacraft_doc::Resolver::resolve`] makes from the master on (the first value found is the marker, or the first formula found calls `THEMEVAL()`).
fn inherits_a_call(r: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    let addr = CellAddr::direct(name);
    let Some(layers) = r.res.lookup_layers(sheet, cell_info(None, name).class) else { return false };
    let (mut value, mut formula) = (None, None);
    for (_, layer) in layers.into_iter().skip(1) {
        match r.res.lookup(layer, &addr) {
            Lookup::Deleted => break,
            Lookup::Missing => {}
            Lookup::Found(cell) => {
                if value.is_none() && cell.value.is_some() {
                    value = Some(cell);
                }
                if cell.ends_search() {
                    formula = Some(cell);
                    break;
                }
            }
        }
    }
    let calls = formula.is_some_and(|cell| matches!(&cell.formula, FormulaSlot::Local(f) if f.calls("THEMEVAL")));
    match value.and_then(|cell| cell.value.as_ref()) {
        Some(held) => held.is_themed() || calls,
        None => calls,
    }
}

/// The link with the theme written: a cell named that the shape reads the theme in already is left; one the shape
/// holds a value in, where its master or a style calls the theme, is taken out so that it reads the call (the reference application does so, read for
/// the top bevel's three cells); any other is the call `THEMEVAL()` (ours: not read). Each number is the one the shape holds unless it holds another,
/// so that the theme answers the shape as it answers the shape the link was read from.
pub(super) fn plan_theme_link(doc: &Document, r: &Reader<'_, '_>, sheet: &SheetRef, link: &ThemeLink, edits: &mut Edits) {
    for name in &link.cells {
        if follows_theme_already(r, sheet, name) {
            continue;
        }
        let addr = CellAddr::direct(name);
        if local_cell(doc, sheet, &addr).is_some() && inherits_a_call(r, sheet, name) {
            edits.remove(doc, sheet, addr);
        } else {
            edits.put(doc, sheet, addr, &New::Themed);
        }
    }
    for (name, number) in &link.quick {
        let addr = CellAddr::direct(name);
        if r.held(sheet, &addr).and_then(|value| value.number()) != Some(f64::from(*number)) {
            edits.put(doc, sheet, addr, &New::whole(*number));
        }
    }
}
