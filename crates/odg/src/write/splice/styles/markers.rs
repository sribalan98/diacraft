//! Line ends:
//! the `draw:marker` elements a save adds to `office:styles` of `styles.xml`, and the attributes of a style that name one.
//!
//! A marker is named `DiaCraft_20_end_20_<n>`, with `_20_t<k>` for a band class `k`, and its display name is always written. A marker the
//! file holds under the name is used whatever it draws; only missing ones are written, and one of DiaCraft's name that no style names after the save
//! is taken out. The width is the mark's spread times the `S` for the size class at the line's weight, and the band
//! class is [`band_class`]'s. The art is [`super::super::styles::marker_art`]'s; a custom end (254) is number 4's marker ([`drawn_as`]), but for
//! DiaCraft's filled diamond ([`DIAMOND`]), and its cell is carried. A line weight past [`MOST_WEIGHT_PT`] is refused in words; a number past
//! 45 and a size class outside 0 to 6 are carried with no marker.
mod def;
mod key;

use std::collections::{BTreeSet, HashMap};

use super::super::super::elements::frame::Editor;
use super::super::super::markup::emit::Pfx;
use super::super::super::markup::scan::{CommonStyles, MarkerDef, PartKind, scan_part};
use super::super::super::{WriteError, WriteWork};
use super::super::styles::marker_art;
use crate::limits::Limits;
use crate::read::styling::props::{MARKER_PREFIX, SIZE_BASES, diamond_width, spread};
pub(crate) use def::{Def, key_of};
pub(crate) use key::Key;

pub(crate) use crate::read::styling::props::DIAMOND;

/// The XLink namespace, by which a tile's fill image names its picture.
const XLINK_URI: &str = "http://www.w3.org/1999/xlink";

/// The prefix of DiaCraft's own marker names.
pub(crate) const PREFIX: &str = MARKER_PREFIX;

/// The words of a refusal of a marker the art could not be made for (every number and band class is built by a test, so this is not met).
const WORDS_ART: &str = "a line end whose marker could not be drawn";

/// The words of a refusal of a number that is no line end.
const WORDS_NUMBER: &str = "a line end number that is not 0 to 45";

/// The words of a refusal of a size class the specification gives no base for.
pub(crate) const WORDS_SIZE: &str = "a line end size that is not 0 to 6 (the file would read it back as size 2)";

/// The most a line's weight may be, in points, for the end on it to be written: the marker's width follows the weight, and a
/// weight of 3e307 inches gave `infpt`, one of 1e300 a width of three hundred digits, and a band class that was no number. A million points is 13,888 inches, far
/// past any line a drawing holds, and the widest marker at it is under 2.3 million points, so every width written is a number of at most seven whole digits.
pub(crate) const MOST_WEIGHT_PT: f64 = 1_000_000.0;

/// The words of a refusal of a line end on a line heavier than [`MOST_WEIGHT_PT`].
pub(crate) const WORDS_WEIGHT: &str = "a line end on a line whose weight is more than a million points (the width of the marker follows the weight, and would be no length a file can hold)";

/// One line end's art: the marker's `svg:viewBox` and `svg:d`, and whether centres it on the vertex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Art {
    pub view_box: String,
    pub d: String,
    pub centred: bool,
}

/// What a line end is written as: its marker and the width of it in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plan {
    pub key: Key,
    pub width: f64,
}

/// The markers a save looks for in a part: what `office:styles` holds and what the save needs and drops.
struct HeldMarkers<'a> {
    common: &'a CommonStyles,
    held: &'a [MarkerDef],
    needs: &'a BTreeSet<Def>,
    gone: &'a BTreeSet<Def>,
}

impl Editor<'_, '_> {
    /// Puts the markers `needs` into `office:styles`, after the last element it holds, and gives the ones it wrote: a marker the file holds under the name is
    /// DiaCraft's by its name alone and is used as it is, whatever it draws (a save of another program rewrites the path and rounds the curves,
    /// and the reader takes the name for DiaCraft's marker all the same). The text of each element is charged as the splice charges it, and each marker is four
    /// attributes; the work of drawing each is counted ([`WriteWork::marker_art_steps`]). The markers of DiaCraft's name in `gone` that the file holds are taken
    /// out, and the ones it took out are given too.
    pub(crate) fn put_markers(
        &mut self,
        common: Option<&CommonStyles>,
        held: &[MarkerDef],
        needs: &BTreeSet<Def>,
        gone: &BTreeSet<Def>,
    ) -> Result<(BTreeSet<Def>, BTreeSet<Def>), WriteError> {
        if needs.is_empty() && gone.is_empty() {
            return Ok((BTreeSet::new(), BTreeSet::new()));
        }
        let Some(common) = common else {
            if needs.is_empty() {
                return Ok((BTreeSet::new(), BTreeSet::new()));
            }
            return Err(WriteError::Unsupported("a styles part with no office:styles to put a line end's marker in"));
        };
        let (wrote, removed, text) = self.held_markers(HeldMarkers { common, held, needs, gone })?;
        self.queue_common_text(text);
        Ok((wrote, removed))
    }

    /// The markers the file holds, by name, once: a look for each of at most 45 times 99; the ones gone are taken out and the ones missing are written.
    fn held_markers(&mut self, args: HeldMarkers<'_>) -> Result<(BTreeSet<Def>, BTreeSet<Def>, String), WriteError> {
        let HeldMarkers { common, held, needs, gone } = args;
        let (mut wrote, mut removed): (BTreeSet<Def>, BTreeSet<Def>) = (BTreeSet::new(), BTreeSet::new());
        // The markers the file holds, by name, once: a look for each of at most 45 times 99.
        self.work.order_steps = self.work.order_steps.saturating_add(held.len() as u64);
        let mut by_name: HashMap<&str, Vec<&MarkerDef>> = HashMap::new();
        by_name.try_reserve(held.len()).map_err(|_| WriteError::Limit { what: "memory for the markers of a part", max: held.len() as u64 })?;
        for m in held {
            by_name.entry(m.name.as_str()).or_default().push(m);
        }
        for &key in gone.iter().filter(|k| !needs.contains(k)) {
            for m in by_name.get(key.name().as_str()).map_or(&[][..], Vec::as_slice) {
                self.splicer.remove(m.lead, m.end);
                removed.insert(key);
            }
        }
        let pfx = Pfx::of(&mut self.scopes, common.scope, self.work);
        let mut text = String::new();
        let mut steps = 0u64;
        for &def in needs {
            if by_name.contains_key(def.name().as_str()) {
                continue;
            }
            match def {
                Def::Marker(key) => {
                    let made = art(key, &mut steps).map_err(WriteError::Unsupported)?;
                    for _ in 0..4 {
                        self.work.charge_attribute(self.limits)?;
                    }
                    text.push_str(&element(key, &made, &pfx.draw, &pfx.svg, &pfx.declare));
                }
                Def::Dash(dash) => {
                    // Eight attributes at most: charged before the element is made.
                    for _ in 0..8 {
                        self.work.charge_attribute(self.limits)?;
                    }
                    let made = dash.element(&pfx.draw, &pfx.declare);
                    if made.is_empty() {
                        return Err(WriteError::Unsupported("a dash whose definition could not be made"));
                    }
                    text.push_str(&made);
                }
                // A tile's fill image names its picture by XLink, whose prefix is found where the element goes; the picture is the save's to add (`tiles.rs`).
                Def::Fx(super::super::super::styling::fx::Fx::Tile(tile)) => {
                    for _ in 0..6 {
                        self.work.charge_attribute(self.limits)?;
                    }
                    let (xlink, declare_xlink) = match self.scopes.prefix_for(common.scope, XLINK_URI, self.work) {
                        Some(p) => (p, String::new()),
                        None => {
                            let fresh = self.scopes.fresh_prefix("xlink", self.work);
                            let declare = format!(" xmlns:{fresh}=\"{XLINK_URI}\"");
                            (fresh, declare)
                        }
                    };
                    text.push_str(&tile.element(&pfx.draw, &xlink, &format!("{}{declare_xlink}", pfx.declare)));
                }
                Def::Fx(fx) => {
                    // Up to ten stops and a dozen attributes: charged before the element is made.
                    let attributes = match fx {
                        super::super::super::styling::fx::Fx::Gradient(g) => 12usize.saturating_add(usize::from(g.n).saturating_mul(3)),
                        super::super::super::styling::fx::Fx::Hatch(_) => 6,
                        super::super::super::styling::fx::Fx::Tile(_) => 6,
                    };
                    for _ in 0..attributes {
                        self.work.charge_attribute(self.limits)?;
                    }
                    let made = fx.element(&pfx.draw, &pfx.svg, &pfx.declare);
                    if made.is_empty() {
                        return Err(WriteError::Unsupported("a gradient or a hatch whose definition could not be made"));
                    }
                    text.push_str(&made);
                }
            }
            wrote.insert(def);
        }
        self.work.marker_art_steps = self.work.marker_art_steps.saturating_add(steps);
        Ok((wrote, removed, text))
    }

    /// Puts the text of the markers the save adds in `common_text`.
    fn queue_common_text(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        // Put in by `flush_common_styles`, with whatever else the save adds to `office:styles`.
        self.common_text.push_str(&text);
    }
}

/// The art of marker `key`, or the words of why there is none. `steps` counts the work.
pub(crate) fn art(key: Key, steps: &mut u64) -> Result<Art, &'static str> {
    if key.number == DIAMOND {
        let diamond = marker_art::filled_diamond();
        return Ok(Art { view_box: diamond.view_box, d: diamond.d, centred: false });
    }
    let built = marker_art::build(key.number, key.band, steps).ok_or(WORDS_ART)?;
    Ok(Art { view_box: built.view_box, d: built.d, centred: marker_art::is_centred(key.number) })
}

/// The size class a cell holds, when it is a whole number from 0 to 100 (`plan` refuses the ones the specification gives no base for).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the size class is checked whole from 0 to 100")]
pub(crate) fn class_of(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 0.0 && value.fract() == 0.0 && value <= 100.0).then(|| u32::from(value as u8))
}

/// The size class of an end whose size cell holds `size`: 2 where there is none (the root style's), else the cell's class, or the words of a refusal when the cell
/// holds a number no class is (a class the writer cannot name is never taken for 2).
pub(crate) fn class_of_cell(size: Option<f64>) -> Result<u32, &'static str> {
    match size {
        None => Ok(2),
        Some(value) => class_of(value).ok_or(WORDS_SIZE),
    }
}

/// Whether `weight_pt` is a weight an end is written for: a number from 0 to [`MOST_WEIGHT_PT`], both included (a NaN or an infinity is none).
fn weight_in_range(weight_pt: f64) -> bool {
    (0.0..=MOST_WEIGHT_PT).contains(&weight_pt)
}

/// The line's weight in points: the one the cell holds (in inches) when it is a length, else 0.75 pt (the root style's); the words of a refusal for a
/// weight past [`MOST_WEIGHT_PT`], which is a length and no weight an end is written for.
pub(crate) fn weight_pt(weight: Option<f64>) -> Result<f64, &'static str> {
    let Some(inches) = weight.filter(|w| w.is_finite() && *w >= 0.0) else { return Ok(0.75) };
    // A product that overflows is an infinity, which is out of range.
    let pt = inches * 72.0;
    if weight_in_range(pt) { Ok(pt) } else { Err(WORDS_WEIGHT) }
}

/// The band class of a mark at size class base `base` and line weight `weight_pt`: β = w / `S`, w the weight or 0.25 pt for a weight of 0, `S` the base
/// plus the weight (the base alone for a weight of 0), as round(100 β) kept between 1 and 99.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the band is rounded and clamped to 1 to 99")]
fn band_class(base: f64, weight_pt: f64) -> u32 {
    let w = if weight_pt > 0.0 { weight_pt } else { 0.25 };
    let beta = w / (base + weight_pt);
    // A share, and finite: the weight is in range (`plan` asks) and the base above 1.
    (100.0 * beta).round().clamp(1.0, 99.0) as u32
}

/// The number whose marker is drawn for the end `number`: the custom end (254) is drawn as number 4, the cell itself being tier 2 (the reader rebuilds 4
/// from the marker, so a save that wrote no cell would lose the custom end); every other number is its own. DiaCraft's filled diamond is [`DIAMOND`], which a caller that knows the
/// master by its name asks for ([`crate::write::styling::stylemap::StyleEdit::diamonds`]).
pub(crate) fn drawn_as(number: u32) -> u32 {
    if number == 254 { 4 } else { number }
}

/// The marker and the width of the end of `number` at size class `class` and line weight `weight_pt`: the spread times `S`, in points. The
/// words of a refusal for a number that is no line end, for a class the specification gives no base for, and for a weight that is no number from 0 to [`MOST_WEIGHT_PT`] (so
/// the width and the band class are always finite and the width at most eight whole digits). [`DIAMOND`] is the filled diamond: no band, and the width of [`diamond_width`].
pub(crate) fn plan(number: u32, class: u32, weight_pt: f64) -> Result<Plan, &'static str> {
    if number == DIAMOND {
        let base = usize::try_from(class).ok().and_then(|c| SIZE_BASES.get(c)).copied().ok_or(WORDS_SIZE)?;
        if !weight_in_range(weight_pt) {
            return Err(WORDS_WEIGHT);
        }
        return Ok(Plan { key: Key { number, band: 0 }, width: diamond_width(base, weight_pt) });
    }
    let spread = spread(number).ok_or(WORDS_NUMBER)?;
    let base = usize::try_from(class).ok().and_then(|c| SIZE_BASES.get(c)).copied().ok_or(WORDS_SIZE)?;
    if !weight_in_range(weight_pt) {
        return Err(WORDS_WEIGHT);
    }
    let band = if marker_art::has_band(number) { band_class(base, weight_pt) } else { 0 };
    Ok(Plan { key: Key { number, band }, width: spread * (base + weight_pt) })
}

/// A width in points as an attribute writes it: at most four places, no trailing zero, in `pt` (the unit the specification gives it in, which the reader tells a class
/// within 0.1 of).
pub(crate) fn points_text(pt: f64) -> String {
    let rounded = (pt * 10_000.0).round() / 10_000.0;
    format!("{rounded}pt")
}

/// The element of a marker as it is written in `office:styles`, under the prefixes `draw` and `svg` (the display name has spaces).
pub(crate) fn element(key: Key, art: &Art, draw: &str, svg: &str, declare: &str) -> String {
    format!(
        "<{draw}:marker{declare} {draw}:name=\"{name}\" {draw}:display-name=\"{display}\" {svg}:viewBox=\"{view}\" {svg}:d=\"{d}\"/>",
        name = key.name(),
        display = key.display_name(),
        view = art.view_box,
        d = art.d
    )
}

/// Reads back the markers a save names: each of `needs` is in `office:styles` of the part made, and each of `wrote`, the ones this save put there, once and
/// drawing the form it wrote (one the file already held is used as it is: its name is what makes it DiaCraft's); and none of `removed`, the ones the save took
/// out, is there.
pub(crate) fn check(
    part: &[u8],
    needs: &BTreeSet<Def>,
    wrote: &BTreeSet<Def>,
    removed: &BTreeSet<Def>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let scan = scan_part(part, PartKind::Styles, limits, work).map_err(|e| WriteError::SelfCheck(format!("the part made does not scan: {e}")))?;
    // The markers the part holds, by the key their name spells, in one pass (a pass for each of up to 45 times 100 keys is that many passes of a list a part may make
    // long).
    work.order_steps = work.order_steps.saturating_add(scan.markers.len() as u64);
    let mut names: HashMap<String, Def> = HashMap::new();
    for count in [needs.len(), removed.len()] {
        names.try_reserve(count).map_err(|_| failed("there is not the memory to read the markers back"))?;
    }
    for &key in needs.iter().chain(removed) {
        names.insert(key.name(), key);
    }
    let mut held: HashMap<Def, Vec<&MarkerDef>> = HashMap::new();
    held.try_reserve(names.len()).map_err(|_| failed("there is not the memory to read the markers back"))?;
    for m in &scan.markers {
        if let Some(key) = names.get(&m.name) {
            held.entry(*key).or_default().push(m);
        }
    }
    for key in removed.iter().filter(|k| !needs.contains(k)) {
        if held.contains_key(key) {
            return Err(failed("a marker of DiaCraft's name that no style names is still in office:styles"));
        }
    }
    let mut steps = 0u64;
    for &key in needs {
        let found: &[&MarkerDef] = held.get(&key).map_or(&[], Vec::as_slice);
        if found.is_empty() {
            return Err(failed("a marker a style names is not in office:styles"));
        }
        if !wrote.contains(&key) {
            continue;
        }
        // A gradient, a hatch or a dash is made from its name, which is what the check found by.
        let Def::Marker(key) = key else {
            if found.len() > 1 {
                return Err(failed("a definition of DiaCraft's name is in office:styles twice"));
            }
            continue;
        };
        let made = art(key, &mut steps).map_err(failed)?;
        match found {
            [one] if one.view_box.as_deref() == Some(made.view_box.as_str()) && one.d.as_deref() == Some(made.d.as_str()) => {}
            [_] => return Err(failed("a marker of DiaCraft's name does not draw the form that was written")),
            _ => return Err(failed("a marker of DiaCraft's name is in office:styles twice")),
        }
    }
    work.marker_art_steps = work.marker_art_steps.saturating_add(steps);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/styles/markers/tests.rs"]
mod tests;
