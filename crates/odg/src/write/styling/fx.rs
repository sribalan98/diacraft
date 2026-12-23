//! Shadows, gradients and hatches made in DiaCraft, written natively: a style says what it can for a program that draws it, and DiaCraft's data
//! carries the exact cells.
//!
//! A shadow's attributes are the cells' own (`stylemap`, [`display_of`]), the blur and the size are carried, and an inner shadow is written hidden
//! ([`inner_shadow`]). A hatch ([`HatchKey`]) and a gradient ([`GradientKey`], in
//! [`odf_angle_tenths`]) are definitions of DiaCraft's own in `office:styles`, each made from its name ([`Fx::of_name`]): a save that names one adds
//! it when the file lacks it and takes it out when no style names it after the save, by the machinery line ends use (`markers.rs`). A stipple stays
//! as it was, carried with the marks' colour as its fill.
mod fill;
mod gradient_key;
mod hatch_key;
mod tile_def;

use diacraft_doc::{Cell, FormulaSlot, SectionKey, Sheet, Value};
use diacraft_sort::SharedSort as _;

use super::stylemap::{CellVal, Op, Val};
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::{elements, splice};
pub(crate) use fill::Fill;
pub(crate) use gradient_key::{GradientKey, lo_scale_of};
pub(crate) use hatch_key::HatchKey;
pub(crate) use tile_def::TileDef;

/// The most stops a gradient has.
pub(crate) const MOST_STOPS: usize = 10;

/// The namespace of LibreOffice's extension, in which its gradient stops and its shadow's blur are written.
pub(crate) const LOEXT_URI: &str = crate::read::values::names::LOEXT_URI;

/// The separator a name uses: a space, as ODF writes it.
const SEP: &str = "_20_";

/// One stop of a gradient: its colour (`0xRRGGBB`) and its place in thousandths of the way along (0 to 1000).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Stop {
    pub rgb: u32,
    pub pos: u16,
}

/// What a name in `office:styles` of DiaCraft's own makes: a gradient, a hatch or a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Fx {
    Gradient(GradientKey),
    Hatch(HatchKey),
    Tile(TileDef),
}

impl Fx {
    /// The definition a name in `office:styles` is, when it is one of DiaCraft's own.
    pub(crate) fn of_name(name: &str) -> Option<Fx> {
        GradientKey::of_name(name)
            .map(Fx::Gradient)
            .or_else(|| HatchKey::of_name(name).map(Fx::Hatch))
            .or_else(|| TileDef::of_name(name).map(Fx::Tile))
    }

    pub(crate) fn name(&self) -> String {
        match self {
            Fx::Gradient(g) => g.name(),
            Fx::Hatch(h) => h.name(),
            Fx::Tile(t) => t.name(),
        }
    }

    /// The element, as `office:styles` holds it. A tile's needs the XLink prefix, which its writer gives ([`TileDef::element`]): here it is none.
    pub(crate) fn element(&self, draw: &str, svg: &str, declare: &str) -> String {
        match self {
            Fx::Gradient(g) => g.element(draw, svg, declare),
            Fx::Hatch(h) => h.element(draw, declare),
            Fx::Tile(_) => String::new(),
        }
    }
}

fn hex6(rgb: u32) -> String {
    format!("{:06x}", rgb & 0x00ff_ffff)
}

/// The colour of a `#rrggbb` text, in either case; `None` for any other text.
pub(crate) fn rgb_of(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// The lines of a hatch: `draw:style`, the direction of its lines in degrees counterclockwise from the right (`draw:rotation`), and the distance between lines in inches
/// (`render`'s `pattern.rs` draws the same number's lines this far apart, across the lines: in a cell of 6 points).
pub(crate) fn hatch_form(pattern: u8) -> Option<(&'static str, u16, &'static str)> {
    Some(match pattern {
        2 => ("single", 45, "0.058926in"),
        3 => ("double", 0, "0.083333in"),
        4 => ("double", 45, "0.058926in"),
        5 => ("single", 135, "0.058926in"),
        6 => ("single", 0, "0.083333in"),
        7 => ("single", 90, "0.083333in"),
        13 => ("single", 0, "0.041667in"),
        14 => ("single", 90, "0.041667in"),
        15 => ("single", 135, "0.029463in"),
        16 => ("single", 45, "0.029463in"),
        19 => ("single", 0, "0.041667in"),
        20 => ("single", 90, "0.041667in"),
        21 => ("single", 135, "0.029463in"),
        22 => ("single", 45, "0.029463in"),
        23 => ("double", 0, "0.041667in"),
        _ => return None,
    })
}

/// The share of the marks' colour in the flat mixture `render`'s `pattern.rs` paints for a stipple (8 to 12, 17, 18 and 24): "a speckle too fine to see as dots at any zoom the window shows is the
/// same colour from a distance". `None` for any other number.
pub(crate) fn stipple_share(pattern: u8) -> Option<f64> {
    Some(match pattern {
        8 => 0.85,
        9 | 17 | 24 => 0.5,
        10 => 0.35,
        11 => 0.2,
        12 => 0.1,
        18 => 0.6,
        _ => return None,
    })
}

/// The colour of a stipple of `marks` over `ground` and `share` of marks: each channel blended straight and rounded, as `Rgba::lerp` does.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a blended channel is rounded and clamped to 0 to 255")]
pub(crate) fn mixture(ground: u32, marks: u32, share: f64) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (f64::from((ground >> shift) & 255), f64::from((marks >> shift) & 255));
        ((a + (b - a) * share).round().clamp(0.0, 255.0)) as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The number a cell holds as a constant (no formula of its own, no error, nothing else of its own), finite. **An inherited cell (`F="Inh"`) is the value it shows**: DiaCraft's data says beside the
/// display form that the shape holds no formula.
fn constant(sheet: &Sheet, name: &str) -> Option<f64> {
    plain(sheet.cell(name)?).and_then(Value::number).filter(|n| n.is_finite())
}

fn plain(cell: &Cell) -> Option<&Value> {
    let no_formula = matches!(cell.formula, diacraft_doc::FormulaSlot::Absent | diacraft_doc::FormulaSlot::Inherit);
    (no_formula && cell.extra.is_none() && cell.error.is_none()).then_some(())?;
    cell.value.as_ref()
}

/// The colour a cell holds as `#rrggbb`: its constant, or **the value it was worked out to** when it has a formula of its own (`RGB(192,0,0)` is what `shape.gradient` writes; the formula rides
/// in DiaCraft's data beside the display form, and is never lost).
fn constant_colour(cell: Option<&Cell>) -> Option<u32> {
    let cell = cell?;
    let shown = !matches!(cell.formula, diacraft_doc::FormulaSlot::NoFormula);
    (shown && cell.extra.is_none() && cell.error.is_none()).then_some(())?;
    rgb_of(cell.value.as_ref()?.text())
}

/// **Where a linear gradient of `FillGradientAngle` `a` is written for a shape's frame `w` by `h`**, so that a program whose bands are square to the angle and run from corner to corner
/// (`draw:style="linear"`) draws DiaCraft's unit box: the angle `a' = atan2(w sin a, h cos a)`, which is `a` itself for a frame of no positive size, and the number `S = |cos a| + |sin a|`
/// of times the places move toward the middle (a place `p` is written at `0.5 + (p - 0.5) / S`). At 0, 90, 180 and 270 degrees `a'` is `a` and `S` is 1.
pub(crate) fn box_layout(a: f64, w: f64, h: f64) -> (f64, f64) {
    let (sin, cos) = a.sin_cos();
    let sized = |v: f64| v.is_finite() && v > 0.0;
    let turned = if sized(w) && sized(h) { (w * sin).atan2(h * cos) } else { a };
    (turned, cos.abs() + sin.abs())
}

/// The stops of the shape's own `FillGradient` rows: `GradientStopColor` and `GradientStopPosition` of each, constants, a colour of `#rrggbb` and a place from 0 to 1, in place order (a
/// stable sort), each place moved toward the middle by `squeeze` (1 leaves it). `None` when the shape has no such rows, more than [`MOST_STOPS`] or fewer than two, or a row
/// with a cell that is not a constant of that form.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a stop's place is rounded and clamped to 0 to 1000, inside u16")]
fn stops_of(sheet: &Sheet, squeeze: f64) -> Option<([Stop; MOST_STOPS], usize)> {
    let section = sheet.section(&SectionKey::new("FillGradient", None))?;
    if section.del {
        return None;
    }
    let mut list: Vec<Stop> = Vec::new();
    for row in section.rows.iter() {
        if row.del {
            continue;
        }
        if list.len() >= MOST_STOPS {
            return None;
        }
        let rgb = constant_colour(row.cells.get("GradientStopColor"))?;
        let at = plain(row.cells.get("GradientStopPosition")?)?.number().filter(|n| n.is_finite() && (0.0..=1.0).contains(n))?;
        let at = 0.5 + (at - 0.5) / squeeze;
        list.push(Stop { rgb, pos: (at * 1000.0).round().clamp(0.0, 1000.0) as u16 });
    }
    if list.len() < 2 {
        return None;
    }
    list.shared_sort_by_key(|s| s.pos);
    let mut stops = [Stop::default(); MOST_STOPS];
    for (slot, stop) in stops.iter_mut().zip(&list) {
        *slot = *stop;
    }
    Some((stops, list.len()))
}

/// The angle a `FillGradientAngle` of `radians` is as `draw:angle` says it, in tenths of a degree (0 to 3599): 90 degrees less the angle, since DiaCraft's turns clockwise from the right and
/// ODF's counterclockwise from a start at the top (measured).
#[expect(clippy::cast_possible_truncation, reason = "a finite angle in tenths saturates at i64's range, and rem_euclid keeps it 0 to 3599")]
pub(crate) fn odf_angle_tenths(radians: f64) -> u16 {
    let degrees = 90.0 - radians.to_degrees();
    let tenths = (degrees.rem_euclid(360.0) * 10.0).round();
    // A finite number from 0 to 3600; 3600 is 0.
    if tenths.is_finite() { (tenths as i64).rem_euclid(3600) as u16 } else { 0 }
}

/// The fill a shape's own cells say, as a display form: **a gradient** when `FillGradientEnabled` is a constant other than 0 beside a `FillPattern` that is a constant other than 0, with a
/// layout ODF has a form for and its own stops; **a hatch** when `FillPattern` is a constant of a hatch's and the marks and the ground are constant colours. `None` for any other fill: it is
/// written as it always was. **A linear gradient is laid out for the shape's frame** (its `Width` and `Height`), so its name depends on the box's proportions.
pub(crate) fn fill_of(sheet: &Sheet) -> Option<Fill> {
    fill_as(sheet, true)
}

/// [`fill_of`] with a linear gradient's angle and places as the cells give them, whatever the box: two sheets that differ only in size give the same answer, so a change of it is a change of the
/// gradient's cells.
pub(crate) fn fill_of_cells(sheet: &Sheet) -> Option<Fill> {
    fill_as(sheet, false)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "FillGradientDir is checked whole from 0 to 13 and FillPattern whole up to 255, saturating below 0"
)]
fn fill_as(sheet: &Sheet, for_box: bool) -> Option<Fill> {
    // A master as the pattern, whose tile the save was given: `FillPattern` 254 by a formula of its own that is `USE("<name>")`.
    if let Some(tile) = tile_of(sheet) {
        return Some(tile);
    }
    // The pattern the shape has of its own; a shape that has none paints the one its style gives, which `shape.gradient` has made one that paints.
    let pattern = match sheet.cell("FillPattern") {
        None => None,
        Some(_) => Some(constant(sheet, "FillPattern")?),
    };
    if pattern.is_some_and(|p| p == 0.0 || p.fract() != 0.0 || p > 255.0) {
        return None;
    }
    if constant(sheet, "FillGradientEnabled").is_some_and(|e| e != 0.0) {
        let dir = constant(sheet, "FillGradientDir").unwrap_or(0.0);
        if !(0.0..=13.0).contains(&dir) || dir.fract() != 0.0 {
            return None;
        }
        let dir = dir as u8;
        // A cell that is there and is not a constant is the model's own, which the markup cannot say.
        let angle = match sheet.cell("FillGradientAngle") {
            None => std::f64::consts::FRAC_PI_2,
            Some(_) => constant(sheet, "FillGradientAngle")?,
        };
        let (angle, squeeze) = if dir == 0 && for_box {
            let size = |name: &str| elements::own::cell_number(sheet, name).unwrap_or(f64::NAN);
            box_layout(angle, size("Width"), size("Height"))
        } else {
            (angle, 1.0)
        };
        let (stops, n) = stops_of(sheet, squeeze)?;
        let key = GradientKey { dir, angle: if dir == 0 { odf_angle_tenths(angle) } else { 0 }, n: u8::try_from(n).ok()?, stops };
        return key.valid().then_some(Fill::Gradient(key));
    }
    let pattern = pattern? as u8;
    let marks = constant_colour(sheet.cell("FillForegnd"))?;
    let ground = constant_colour(sheet.cell("FillBkgnd"))?;
    if hatch_form(pattern).is_some() {
        return Some(Fill::Hatch(HatchKey { pattern, rgb: marks }, ground));
    }
    // A stipple is one flat colour, which has the opacity of its marks and ground only while both are opaque.
    let opaque = |name: &str| sheet.cell(name).is_none() || constant(sheet, name) == Some(0.0);
    (opaque("FillForegndTrans") && opaque("FillBkgndTrans")).then_some(())?;
    Some(Fill::Stipple(mixture(ground, marks, stipple_share(pattern)?)))
}

/// The tile a shape's own `FillPattern` names: 254 with a formula of its own that is `USE` of a master whose tile the save holds (`tiles.rs`). `None` for any other fill.
fn tile_of(sheet: &Sheet) -> Option<Fill> {
    let cell = sheet.cell("FillPattern")?;
    let diacraft_doc::FormulaSlot::Local(formula) = &cell.formula else { return None };
    (cell.value.as_ref()?.number() == Some(254.0)).then_some(())?;
    let tile = splice::styles::tiles::find(splice::styles::tiles::used_name(&formula.source)?)?;
    Some(Fill::Tile { def: TileDef { hash: tile.hash }, repeat: tile.repeat, width: tile.width, height: tile.height })
}

/// **Whether the shape's shadow is an inner one**: the value of its own `ShapeShdwType` is 3, whatever formula gives it. ODF has no inner shadow, so a visible `draw:shadow`
/// would draw an outer one at the same offsets: the shadow is written hidden and its cells ride in DiaCraft's data.
pub(crate) fn inner_shadow(sheet: &Sheet) -> bool {
    sheet.cell("ShapeShdwType").and_then(|c| c.value.as_ref()?.number()) == Some(3.0)
}

/// Whether the shape's own `ShdwPattern` shows a shadow: any value that is not 0, a theme's marker among them.
pub(crate) fn shadow_on(sheet: &Sheet) -> bool {
    sheet.cell("ShdwPattern").and_then(|c| c.value.as_ref()).is_some_and(|v| v.number() != Some(0.0))
}

/// The value `ShdwPattern` is written with for a shadow that is hidden in the file whatever the cell says (an inner shadow).
pub(crate) fn hidden_shadow() -> CellVal {
    CellVal { text: "0".to_owned(), number: Some(0.0), unit: None }
}

/// **The blur of a visible shadow, as the file says it**: `loext:shadow-blur`, the one attribute LibreOffice reads for it (measured: 26.8.2.2 reads no `draw:shadow-blur`), under the
/// extension's namespace, which the element that holds it declares. DiaCraft's blur is a Gaussian of a standard deviation one and a half times smaller than the cell, and a blur of
/// *b* in LibreOffice is one of about *b* over two (measured, between 0.45 and 0.58 for a blur of 0.05 to 1 cm), so the file says four thirds of the cell. `None` for a shadow that is not
/// written as visible, and for a blur that is no length from 0 to 1,000 points. **Only a new style says it**: the attribute is no name of the ODF namespaces, and an edit of a style that
/// holds a shadow leaves the blur the file has.
pub(crate) fn shadow_blur_op(sheet: &Sheet, ops: &[Op]) -> Option<Op> {
    let visible = ops.iter().rev().find(|o| o.ns == Ns::Draw && o.local == "shadow").is_some_and(|o| o.val == Val::Text("visible".to_owned()));
    let blur = constant(sheet, "ShapeShdwBlur").filter(|b| *b > 0.0 && *b <= 1000.0 / 72.0)?;
    visible.then(|| Op { prop: super::stylemap::GRAPHIC, ns: Ns::Other, local: "shadow-blur", val: Val::Length(blur * 4.0 / 3.0) })
}

/// What the display forms a style's attributes say do beside the cells written natively (see [`Display`]): read off the attributes written, so that a value a held attribute replaced is
/// not counted. `read`: the shape is one an `.odg` reader made ([`recast_colours`]).
pub(crate) fn display_of(sheet: &Sheet, ops: &[Op], read: bool) -> Display {
    let mut display = Display::default();
    // The last value written to an attribute is the one the file has.
    let last = |local: &str| ops.iter().rev().find(|o| o.ns == Ns::Draw && o.local == local && o.prop == super::stylemap::GRAPHIC).map(|o| &o.val);
    let text = |local: &str| match last(local) {
        Some(Val::Text(t)) => Some(t.as_str()),
        _ => None,
    };
    // A visible shadow reads back with `ShapeShdwType` 1 whatever the model holds.
    if text("shadow") == Some("visible") {
        display.adds.push("ShapeShdwType");
    }
    match text("fill") {
        Some("gradient") if text("fill-gradient-name").is_some_and(|n| GradientKey::of_name(n).is_some()) => {
            // The reader makes a stand-in of the gradient: the layout, the stops, and the solid pattern, and the angle of a linear one.
            display.adds.push("FillGradientDir");
            if text("fill-gradient-name").and_then(GradientKey::of_name).is_some_and(|key| key.dir == 0) {
                display.adds.push("FillGradientAngle");
            }
            display.adds_sections.push("FillGradient");
            display.unjudged.push("FillPattern");
        }
        // A tile of DiaCraft's own: the reader makes no pattern of a bitmap fill (`FillPattern` 0), and the cell, 254 by its `USE` formula, rides in DiaCraft's data.
        Some("bitmap") if text("fill-image-name").is_some_and(|n| TileDef::of_name(n).is_some()) => {
            display.unjudged.push("FillPattern");
        }
        Some("hatch") if text("fill-hatch-name").is_some_and(|n| HatchKey::of_name(n).is_some()) => {
            // The reader makes the solid pattern, and the fill colour is the ground (`draw:fill-color`): the marks' colour is the hatch's.
            display.unjudged.push("FillPattern");
            display.native.push(("FillForegnd", text("fill-color").map(|c| Cell::constant(Value::from_text(c)))));
        }
        // A stipple is the solid fill of its flat colour: the reader gives the solid pattern and that colour as the fill's, which the model's own cells are carried against.
        Some("solid") => {
            if let (Some(Fill::Stipple(mix)), Some(shown)) = (fill_of(sheet), text("fill-color"))
                && shown == format!("#{}", hex6(mix))
            {
                display.unjudged.push("FillPattern");
                display.native.push(("FillForegnd", Some(Cell::constant(Value::from_text(shown)))));
            }
        }
        _ => {}
    }
    if read {
        recast_colours(sheet, ops, &mut display);
    }
    display
}

/// The constant colours of a shape an `.odg` reader made that the model holds in another form than the file gives back (`#RRGGBB` in capitals): the attribute is written
/// (`native_style`), and the cell is carried against the reader's form, which its fingerprint stands for.
fn recast_colours(sheet: &Sheet, ops: &[Op], display: &mut Display) {
    for (name, ns, local) in
        [("FillForegnd", Ns::Draw, "fill-color"), ("LineColor", Ns::Svg, "stroke-color"), ("ShdwForegnd", Ns::Draw, "shadow-color")]
    {
        let written = ops.iter().rev().find(|o| o.ns == ns && o.local == local && o.prop == super::stylemap::GRAPHIC);
        let (Some(Val::Text(written)), Some(cell)) = (written.map(|o| &o.val), sheet.cells.get(name)) else { continue };
        let held_whole = !matches!(cell.formula, FormulaSlot::Absent) || cell.extra.is_some() || !cell.raw.is_empty();
        if !held_whole && !crate::ext::native::style_reproduced_read(name, cell) && display.native.iter().all(|(n, _)| *n != name) {
            display.native.push((name, Some(Cell::constant(Value::from_text(&written.to_ascii_uppercase())))));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/fx/tests.rs"]
mod tests;
