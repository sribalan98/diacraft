//! Tier 3: which of a shape's tier-2 items another program's edits have made stale, and their removal ( `docs/diacraft-format.md` 7.5).
//!
//! The reader decodes what a shape's style carries ([`super::payload::decode`]), makes the fingerprints of the outputs the markup has now
//! ([`Natives`]), and [`judge`] compares each item's own (`diacraft:fp-<item>`, [`super::fingerprint`]) with them: **an item whose outputs changed is
//! stale and is dropped, so that the markup stands**. An item with no fingerprint stays.
//!
//! **A carried frame is judged by computing it again**: a carried size or line end that is not the markup's within [`FRAME_TOLERANCE`] is stale
//! ([`stale_pose`]), and the pin is the markup's edge plus the carried place ([`derive_pins`]). [`needs()`] says which natives to make.
mod held;
mod natives;
mod needs;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, SectionKey, Sheet, Value};

use super::fingerprint::{
    Fp, Key, OutlineKind, cell_fp, is_custom_end, is_fingerprinted_cell, is_shadow_cell, join_outline, name_fp, picture_fp, plain_of, shadow_fp,
    text_fp, vsdx_fp,
};
use super::names::Gone;
use super::payload::Tier2;
use held::Held;
pub(crate) use natives::Natives;
pub(crate) use needs::Needs;

/// The `Geometry` sections are the shape's outline; every other section has no native output.
const OUTLINE_SECTION: &str = "Geometry";

/// The sections that hold the rows a text's markers name.
const TEXT_ROWS: [&str; 3] = Tier2::TEXT_ROWS;

/// How far a cell's value may be from the markup's frame before the frame is taken to have changed: LibreOffice keeps lengths on a grid of 0.01 mm, which is
/// 0.0004 inch, and two roundings may add.
pub(crate) const FRAME_TOLERANCE: f64 = 0.0008;

/// The pin and its place in the frame, by axis, and the size of the frame along it: the cells that put the left edge (or the bottom edge) of an unturned shape at
/// `PinX - LocPinX` (`PinY - LocPinY`).
const PIN_CELLS: [(&str, &str, &str); 2] = [("PinX", "LocPinX", "Width"), ("PinY", "LocPinY", "Height")];

/// The size of a two-dimensional frame: each cell is compared with the markup's own by itself.
const SIZE_CELLS: [&str; 2] = ["Width", "Height"];

/// The ends of a line or a connector, which are its frame (`svg:x1` to `svg:y2`): each is compared with the markup's by itself. A line's `Width` is the distance of its
/// ends, which the markup says by the ends and no other attribute, so it is not compared (a model whose `Width` is not that distance is a model that disagrees with
/// itself: the markup has the ends).
const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// How far a carried turn may be from the markup's before it is taken to say another turn: LibreOffice writes an angle on a grid of 0.01 degree (0.5 radian came back
/// as 0.50004), which is 1.745e-4 radian.
pub(crate) const TURN_TOLERANCE: f64 = 1.75e-4;

/// The sections an instance inherits from its master and keeps its own copies of when the link goes stale: the shape data (`Property`, which a formula spells `Prop.`)
/// and the user rows. Each is the model's name of the section, as the VSDX reader names it (SECNAME: by the formula's word, `Prop`, no section was ever found and the
/// shape data was lost).
pub(crate) const INHERITED_SECTIONS: [&str; 2] = [crate::sections::PROPERTY, crate::sections::USER];

/// The kind of judgement a key is given.
enum Native {
    /// The fingerprint of the outputs now.
    Now(Fp),
    /// The outputs are gone (the element has no outline any more).
    Gone,
    /// This build does not judge the key.
    NotJudged,
}

/// What a carried segment draws, on the page (inches, y up): the end of each of its rows, and the box of its outline (its centre and its size, the control points of a curve in the box).
struct SegmentDraws {
    ends: Vec<(f64, f64)>,
    centre: (f64, f64),
    size: (f64, f64),
}

/// What a judgement found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Verdict {
    /// The keys whose items were stale and are taken out.
    pub stale: Vec<Key>,
    /// The fingerprints that were not 16 lowercase hexadecimal digits: read as none.
    pub unreadable: usize,
    /// The link to a master that went with the stale `Master` item: the `Master` and `MasterShape` it held.
    pub master_link: Option<(Option<u32>, Option<u32>)>,
}

// ------------------------------------------------------------------------------------------------------------------ writing

/// The cells a style writes natively, and the display forms written beside the cells: what the fingerprints of the carried cells are made from.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Written<'a> {
    /// The style cells written natively, each read back as the value written.
    pub native: &'a [&'a str],
    /// The fingerprinted cells whose native output a display form says another value for (`native::Display::native`).
    pub display: &'a [(&'static str, Option<Cell>)],
    /// The cells that get no fingerprint, and are never judged stale (`native::Display::unjudged`).
    pub unjudged: &'a [&'static str],
    /// The shadow the style written says, as the reader will make it (`native::Display::shadow`): what the items of the shadow's cells are stamped by, carried or removed.
    pub shadow: Option<&'a Sheet>,
}

/// What a save does to the native output the fingerprints of the outline stand for (the path, the modifiers, the geometry element's other parts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutlineNow {
    /// The save does not write the outline: the file's own is the output.
    File,
    /// The save writes the path of a custom shape's `draw:enhanced-path` and nothing else of the outline: this is the fingerprint of the path part it wrote; the
    /// other parts are the file's.
    Path(Fp),
    /// The save writes the outline in a way whose output is not known here (the modifiers, a path, a polygon's points).
    Unknown,
    /// The save writes the whole outline of a polyline or a path from the model, and this is its fingerprint (a segment the file holds as a polyline).
    Whole(Fp),
}

fn native_of(key: &Key, natives: &Natives) -> Native {
    match key {
        Key::Text => natives.text.map_or(Native::NotJudged, Native::Now),
        Key::Format => natives.format.map_or(Native::NotJudged, Native::Now),
        Key::Vsdx => natives.name.map_or(Native::NotJudged, |name| Native::Now(vsdx_fp(name, natives.outline.map(|o| o.whole)))),
        Key::Foreign => natives.foreign.map_or(Native::NotJudged, Native::Now),
        Key::Name => natives.name.map_or(Native::NotJudged, Native::Now),
        Key::Master => outline_native(natives),
        Key::Section(k) if k.name.as_str() == OUTLINE_SECTION => outline_native(natives),
        Key::Section(_) => Native::NotJudged,
        Key::Cell(name) if is_fingerprinted_cell(name) || is_shadow_cell(name) => {
            natives.cells.get(name).copied().map_or(Native::NotJudged, Native::Now)
        }
        Key::Cell(_) => Native::NotJudged,
    }
}

/// The outline now: its fingerprint, or gone when the element has none (`natives` is made for the keys [`needs`] names, which asks for the outline when a key rests
/// on it).
fn outline_native(natives: &Natives) -> Native {
    match natives.outline {
        Some(parts) => Native::Now(parts.whole),
        None => Native::Gone,
    }
}

/// The natives a tier 2 needs: those of every item it holds that rests on a native output, whether its fingerprint is there or not (the fingerprints present are judged
/// by them, and the natives themselves are kept for the writer, which stamps the fingerprints that are missing from them: `restamp`). A key this build does not judge
/// asks for nothing.
pub(crate) fn needs(t: &Tier2) -> Needs {
    let mut n = Needs::default();
    for key in Held::of(t).keys() {
        match &key {
            Key::Text => n.text = true,
            Key::Format => n.format = true,
            Key::Vsdx => {
                n.name = true;
                n.outline = true;
            }
            Key::Foreign => n.foreign = true,
            Key::Name => n.name = true,
            Key::Master => n.outline = true,
            Key::Section(k) if k.name.as_str() == OUTLINE_SECTION => n.outline = true,
            Key::Section(_) => {}
            Key::Cell(name) if is_fingerprinted_cell(name) || is_shadow_cell(name) => n.cells.push(name.clone()),
            Key::Cell(_) => {}
        }
    }
    n
}

fn number(cell: Option<&Cell>) -> Option<f64> {
    cell.and_then(|c| c.value.as_ref()).and_then(Value::number).filter(|n| n.is_finite())
}

/// Whether a carried turn (`Angle`, `FlipX` or `FlipY`: its value) is the markup's within [`TURN_TOLERANCE`]. A value that is no number is not.
pub(crate) fn turn_close(carried: Option<f64>, markup: f64) -> bool {
    carried.is_some_and(|v| (v - markup).abs() <= TURN_TOLERANCE)
}

/// Whether the markup turns or flips the shape: its pin is then derived by the map of the turn ([`derive_turned`]), not by the edge alone.
fn markup_turned(native: &Sheet) -> bool {
    ["Angle", "FlipX", "FlipY"].iter().any(|n| native.cells.get(*n).is_some_and(|c| number(Some(c)).is_none_or(|v| v != 0.0)))
}

/// Whether the style carries a turn or a flip that says another than the markup's. The pin is not worked out then (the carried cell is a turn of its own, and nothing
/// says which of the two is the shape's); a carried turn that is the markup's (the cell holds a formula, say `30 deg`, that the markup's number comes to) is no reason.
fn carried_turn_disagrees(t: &Tier2, native: &Sheet) -> bool {
    ["Angle", "FlipX", "FlipY"].iter().any(|n| {
        let Some(carried) = t.cells.get(*n) else { return false };
        !turn_close(number(Some(carried)), number(native.cells.get(*n)).unwrap_or(0.0))
    })
}

/// The map gives a vector of a shape's own frame as the page sees it: the flips first (across the shape's own axes), then the turn counterclockwise.
pub(crate) fn map_of(angle: f64, flip: (bool, bool)) -> impl Fn(f64, f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    move |u: f64, v: f64| {
        let (u, v) = (if flip.0 { -u } else { u }, if flip.1 { -v } else { v });
        (cos * u - sin * v, sin * u + cos * v)
    }
}

/// The carried frame cells that the markup's frame says are stale: a size (or, for a line, an end) that is not the markup's. `native` is the sheet the markup gave,
/// with the frame cells as the reader rebuilds them. A line's frame is its ends and its `Width` is not compared (see [`END_CELLS`]).
pub(crate) fn stale_pose(t: &Tier2, native: &Sheet) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    let one_d = native.cells.contains_key("BeginX");
    // A segment written as the outline it draws carries its whole frame over the box of a polyline, which the size cells would be compared with: it is judged as a whole ([`segment_stale`]).
    if !one_d && carries_segment(t) {
        return out;
    }
    // **A 3-D scene DiaCraft turned** is written in the box LibreOffice fits it into, not in its frame (`write::elements::shapes::objects::scene_turn`): the frame rides in the style beside the turn, which the markup does
    // not say, and is not the box's. (A scene another program moved or resized keeps the frame DiaCraft's data holds, a known limit.)
    if !one_d && crate::read::is_scene(native) && carried_turn_disagrees(t, native) {
        return out;
    }
    for name in if one_d { END_CELLS.as_slice() } else { SIZE_CELLS.as_slice() } {
        let name = *name;
        if let (Some(carried), Some(now)) = (number(t.cells.get(name)), number(native.cells.get(name)))
            && (carried - now).abs() > FRAME_TOLERANCE
        {
            out.push(name);
        }
    }
    out
}

/// Whether a tier 2 carries the frame of a segment: the four cells of its ends. On the element of a line or a connector the reader makes them itself; on any other element, and in what this
/// build writes only a polyline or a path of a one-dimensional shape, it is a segment written as the outline it draws (`write::splice::shapes::poly`, [`super::native::Frame::Segment`]).
pub(crate) fn carries_segment(t: &Tier2) -> bool {
    END_CELLS.iter().all(|name| t.cells.contains_key(*name))
}

/// What the cells of a carried segment and the one `Geometry` section it carries draw, by the map the writer placed the polyline by (`write::splice::shapes::poly::segs_of`). `None` for a carried frame or
/// geometry that draws nothing the writer says: no section or more than one, a cell that holds no number, a row the writer does not say.
fn segment_draws(t: &Tier2) -> Option<SegmentDraws> {
    let mut sheet = Sheet::default();
    for name in crate::write::elements::own::POSE_CELLS {
        if let Some(cell) = t.cells.get(name) {
            sheet.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
        }
    }
    let mut found = t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION);
    let section = found.next()?;
    if found.next().is_some() {
        return None;
    }
    sheet.sections.push(Arc::clone(section));
    let route = crate::write::splice::shapes::poly::segs_of(&sheet, &crate::read::Affine::IDENTITY, &mut 0)?;
    let [x0, y0, x1, y1] = crate::write::splice::shapes::poly::extent(&route)?;
    let ends = crate::write::splice::shapes::poly::ends_of(&route);
    Some(SegmentDraws { ends, centre: ((x0 + x1) / 2.0, (y0 + y1) / 2.0), size: (x1 - x0, y1 - y0) })
}

/// The end of each row of the outline the markup's polyline has, on the page (inches, y up): the rows the reader made of its points, which are shares of its box, taken through the box. `None`
/// for a markup that has not one section of numbers, or no box.
fn markup_ends(native: &Sheet) -> Option<Vec<(f64, f64)>> {
    let n = |name: &str| number(native.cells.get(name));
    let (w, h) = (n("Width")?, n("Height")?);
    let (left, bottom) = (n("PinX")? - n("LocPinX")?, n("PinY")? - n("LocPinY")?);
    let mut found = native.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION);
    let section = found.next()?;
    if found.next().is_some() {
        return None;
    }
    section.rows.iter().map(|row| Some((left + number(row.cells.get("X"))? * w, bottom + number(row.cells.get("Y"))? * h))).collect()
}

/// Whether the polyline of a carried segment is not the one the writer wrote: **the markup says the frame of an outline by its box and its points**, and the box and the points of the outline
/// the carried cells draw are worked out again (the same way a line's frame is) and compared with the box and the points the markup has now, to the grid of the file. A polyline another
/// program moved, resized, turned or edited is not the segment's; one it only saved is (it writes the points on its own grid and a view box one unit wider: the points differ by a unit of
/// 0.01 mm, which the tolerance of the file's grid is). A carried frame that draws nothing is stale as well: it is no frame to rely on.
fn segment_stale(t: &Tier2, native: &Sheet) -> bool {
    if markup_turned(native) {
        return true;
    }
    let Some(draws) = segment_draws(t) else { return true };
    let n = |name: &str| number(native.cells.get(name));
    let (Some(nw), Some(nh), Some(px), Some(py), Some(lx), Some(ly)) = (n("Width"), n("Height"), n("PinX"), n("PinY"), n("LocPinX"), n("LocPinY"))
    else {
        return true;
    };
    let close = |a: f64, b: f64| (a - b).abs() <= FRAME_TOLERANCE;
    if !(close(nw, draws.size.0) && close(nh, draws.size.1) && close(px - lx + nw / 2.0, draws.centre.0) && close(py - ly + nh / 2.0, draws.centre.1))
    {
        return true;
    }
    match markup_ends(native) {
        Some(markup) => markup.len() != draws.ends.len() || markup.iter().zip(&draws.ends).any(|(a, b)| !(close(a.0, b.0) && close(a.1, b.1))),
        None => true,
    }
}

/// The keys of every item a segment's polyline stands for: the frame cells (the carried ones and those said gone), the `Geometry` sections, which go stale together, since the geometry is in
/// the frame's own axes, and the link to the master whose line it is.
fn segment_keys(t: &Tier2) -> Vec<Key> {
    let mut keys: Vec<Key> = crate::write::elements::own::POSE_CELLS.iter().map(|name| Key::Cell((*name).to_owned())).collect();
    if t.master.is_some() || t.master_shape.is_some() {
        keys.push(Key::Master);
    }
    let carried = t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION).map(|s| s.ix);
    let gone = t.gone.iter().filter_map(|g| match g {
        Gone::Section(k) if k.name.as_str() == OUTLINE_SECTION => Some(k.ix),
        _ => None,
    });
    let mut seen: HashSet<Option<u32>> = HashSet::new();
    for ix in carried.chain(gone) {
        if seen.insert(ix) {
            keys.push(Key::Section(SectionKey::new(OUTLINE_SECTION, ix)));
        }
    }
    keys
}

/// What a pin's place is worth in the markup's frame: the formula `Width*k` (or `Height*k`, or the plain size) worked out with the markup's size, since the value the
/// style cached was worked out with the size the shape had when it was written; any other formula, or a constant, is the value it holds. The writer predicts the reader
/// with this very function.
pub(crate) fn place_value(cell: &Cell, size: Option<f64>, size_name: &str) -> Option<f64> {
    if let (Some(text), Some(size)) = (cell.formula.text(), size) {
        let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if text == size_name {
            return Some(size);
        }
        if let Some(k) = text.strip_prefix(size_name).and_then(|r| r.strip_prefix('*')).and_then(|k| k.parse::<f64>().ok()).filter(|k| k.is_finite())
        {
            return Some(k * size);
        }
    }
    number(Some(cell))
}

/// The pin's position of an unturned, unflipped two-dimensional shape that carries its pin's place: **the markup's edge plus the place the shape carries**. The markup
/// says the edge (`PinX - LocPinX` as the reader rebuilt them) and the cells say where the pin is in the shape: a move or a resize in LibreOffice changes the edge and
/// leaves the place, and the pin follows. A pin the style carries that does not put the edge where the markup has it (by the values it was written with) is stale and is
/// taken out first, then the pin is derived. A turned or flipped shape is derived by [`derive_turned`]; a line, a cell the model lacks, and a shape that carries neither
/// the pin nor its place are not touched. The (at most two) cells it inserts are covered by the charge of `judge_tier2` for the cells a style carries.
pub(crate) fn derive_pins(t: &mut Tier2, native: &Sheet) {
    // A line is its ends, and a segment written as an outline carries its whole frame: its pin is the model's, whatever the box of the polyline says.
    if native.cells.contains_key("BeginX") || carries_segment(t) {
        return;
    }
    if carried_turn_disagrees(t, native) {
        return;
    }
    if markup_turned(native) {
        derive_turned(t, native);
        return;
    }
    for (pin, place, size_name) in PIN_CELLS {
        if !t.cells.contains_key(pin) && !t.cells.contains_key(place) {
            continue;
        }
        // A cell the model lacks (said gone) is no number to put the edge by: the axis is not touched.
        if t.gone.iter().any(|g| matches!(g, Gone::Cell(name) if name == pin || name == place)) {
            continue;
        }
        let (Some(np), Some(nl)) = (number(native.cells.get(pin)), number(native.cells.get(place))) else { continue };
        let edge = np - nl;
        let size = number(native.cells.get(size_name));
        if let Some(carried_pin) = number(t.cells.get(pin)) {
            // The pin was written with the place it had then; the place is worth what the markup's size makes of it now (a width widened in another program, a place
            // `Width*0.25`: the cached value is of the old width).
            let place_now = t.cells.get(place).and_then(|c| place_value(c, size, size_name)).unwrap_or(nl);
            if (carried_pin - place_now - edge).abs() > FRAME_TOLERANCE {
                t.cells.remove(pin);
            }
        }
        if t.cells.contains_key(pin) {
            continue;
        }
        let derived = t.cells.get(place).and_then(|carried| place_value(carried, size, size_name)).map(|l| edge + l);
        if let Some(value) = derived.filter(|d| d.is_finite()).and_then(Value::from_number) {
            let mut cell = Cell::constant(value);
            cell.unit = native.cells.get(pin).and_then(|c| c.unit.clone());
            t.cells.insert(diacraft_doc::CellName::new(pin), cell);
        }
    }
}

/// [`derive_pins`] for a shape the markup turns or flips: the pin is the frame's centre less the map of the pin's place (the writer's: subtract the pin's place
/// in the frame, flip, turn counterclockwise, add the pin), so the pin the carried place gives is `centre - M (w/2 - LocPinX, h/2 - LocPinY)`, where `M` is the turn and the
/// flips the markup has. Both axes move together under a turn, so a carried place of either makes both pins derived. A turn or a flip the style carries that says another
/// than the markup's is not worked out ([`carried_turn_disagrees`]: the caller), and a markup without the whole frame is not touched. The cells it inserts are at most
/// two, which the charge of `judge_tier2` for the frame cells covers.
fn derive_turned(t: &mut Tier2, native: &Sheet) {
    let carried = |name: &str| t.cells.contains_key(name);
    if !(carried("PinX") || carried("PinY") || carried("LocPinX") || carried("LocPinY")) {
        return;
    }
    if t.gone.iter().any(|g| matches!(g, Gone::Cell(name) if ["PinX", "PinY", "LocPinX", "LocPinY"].contains(&name.as_str()))) {
        return;
    }
    let n = |name: &str| number(native.cells.get(name));
    let (Some(npx), Some(npy), Some(nlx), Some(nly), Some(w), Some(h)) = (n("PinX"), n("PinY"), n("LocPinX"), n("LocPinY"), n("Width"), n("Height"))
    else {
        return;
    };
    let apply = map_of(n("Angle").unwrap_or(0.0), (n("FlipX") == Some(1.0), n("FlipY") == Some(1.0)));
    let place = |name: &str, native_value: f64, size_name: &str, size: f64| {
        t.cells.get(name).and_then(|c| place_value(c, Some(size), size_name)).unwrap_or(native_value)
    };
    let (lx, ly) = (place("LocPinX", nlx, "Width", w), place("LocPinY", nly, "Height", h));
    let (cx, cy) = (npx + apply(w / 2.0 - nlx, h / 2.0 - nly).0, npy + apply(w / 2.0 - nlx, h / 2.0 - nly).1);
    let (ox, oy) = apply(w / 2.0 - lx, h / 2.0 - ly);
    let derived = [("PinX", cx - ox), ("PinY", cy - oy)];
    let places = carried("LocPinX") || carried("LocPinY");
    for (name, value) in derived {
        if let Some(held) = number(t.cells.get(name))
            && (held - value).abs() > FRAME_TOLERANCE
        {
            t.cells.remove(name);
        }
        if !places || t.cells.contains_key(name) {
            continue;
        }
        if let Some(value) = Some(value).filter(|v| v.is_finite()).and_then(Value::from_number) {
            let mut cell = Cell::constant(value);
            cell.unit = native.cells.get(name).and_then(|c| c.unit.clone());
            t.cells.insert(diacraft_doc::CellName::new(name), cell);
        }
    }
}

/// Judges the fingerprints of `t` against `natives`, and the frame cells it carries against `sheet`, the sheet the markup gave, and takes out the items of every stale
/// key (see the module documentation). A frame cell that is stale is reported as the key of the cell.
pub(crate) fn judge(t: &mut Tier2, natives: &Natives, sheet: &Sheet) -> Verdict {
    let mut verdict = Verdict::default();
    {
        let held = Held::of(t);
        for (local, raw) in &t.fps {
            let Some(key) = Key::parse(local) else { continue };
            let Some(written) = Fp::parse(raw) else {
                verdict.unreadable += 1;
                continue;
            };
            if !held.holds(&key) {
                continue;
            }
            let stale = match native_of(&key, natives) {
                Native::Now(now) => now != written,
                Native::Gone => true,
                Native::NotJudged => false,
            };
            if stale {
                verdict.stale.push(key);
            }
        }
    }
    // The characters and their formatting are one item: one stale key says so (the formatting's goes when the characters' does).
    if verdict.stale.contains(&Key::Text) {
        verdict.stale.retain(|k| *k != Key::Format);
    }
    verdict.stale.extend(stale_pose(t, sheet).into_iter().map(|name| Key::Cell(name.to_owned())));
    // **A segment written as an outline is judged by what it draws, and is stale as a whole**: the box and the points of the polyline are compared with those the carried cells
    // draw ([`segment_stale`]), and no fingerprint of the outline's text judges it (another program that only saves the file writes the points and the view box in its own form). Its geometry is
    // in the frame's own axes, so a polyline that is not the segment's takes the frame, the geometry, the link to the master and the glue out together, and the polyline the markup says stands.
    if !sheet.cells.contains_key("BeginX") && carries_segment(t) {
        if segment_stale(t, sheet) {
            for key in segment_keys(t) {
                if !verdict.stale.contains(&key) {
                    verdict.stale.push(key);
                }
            }
            t.connects.clear();
        } else {
            verdict.stale.retain(|k| !matches!(k, Key::Master | Key::Vsdx) && !matches!(k, Key::Section(s) if s.name.as_str() == OUTLINE_SECTION));
        }
    }
    if verdict.stale.is_empty() {
        derive_pins(t, sheet);
        return verdict;
    }
    if verdict.stale.contains(&Key::Master) {
        verdict.master_link = Some((t.master, t.master_shape));
    }
    take_out(t, &verdict.stale);
    derive_pins(t, sheet);
    verdict
}

/// Takes out every item the keys name, with the removals that name them and the fingerprints themselves: one pass over each list.
fn take_out(t: &mut Tier2, keys: &[Key]) {
    let mut text = false;
    let mut name = false;
    let (mut vsdx, mut foreign) = (false, false);
    let mut master = false;
    let mut sections: HashSet<(&str, Option<u32>)> = HashSet::new();
    let mut cells: HashSet<&str> = HashSet::new();
    for key in keys {
        match key {
            Key::Text | Key::Format => text = true,
            Key::Name => name = true,
            Key::Master => master = true,
            Key::Vsdx => vsdx = true,
            Key::Foreign => foreign = true,
            Key::Section(k) => {
                sections.insert((k.name.as_str(), k.ix));
            }
            Key::Cell(n) => {
                cells.insert(n.as_str());
            }
        }
    }
    if text {
        t.text = None;
    }
    if name {
        t.name = None;
        t.name_u = None;
    }
    if master {
        t.master = None;
        t.master_shape = None;
    }
    if vsdx {
        t.vsdx = None;
    }
    if foreign {
        t.foreign = None;
    }
    // **A text that is stale takes its rows with it**: the rows a text's markers name (`Character`, `Paragraph`, `Field`) are the model's numbering of what the text said, and put over the
    // sections the markup gave they would name other formatting than the markup's own text does.
    let text_row = |name: &str| text && TEXT_ROWS.contains(&name);
    t.sections.retain(|s| !sections.contains(&(s.name.as_str(), s.ix)) && !text_row(s.name.as_str()));
    t.cells.retain(|n, _| !cells.contains(n.as_str()));
    // (The record of an extrusion made from inherited values is named as a cell that no sheet holds, `read::elements::extrude`.)
    if cells.contains(super::names::INHERITED_EXTRUSION) {
        t.inherited_extrusion = None;
    }
    t.gone.retain(|g| match g {
        Gone::Text => !text,
        Gone::Name | Gone::NameU => !name,
        Gone::Section(k) => !sections.contains(&(k.name.as_str(), k.ix)) && !text_row(k.name.as_str()),
        Gone::Cell(n) => !cells.contains(n.as_str()),
    });
    let mut attrs: HashSet<String> = keys.iter().map(Key::attr).collect();
    // The two fingerprints of the carried text go with it, whichever of them was stale.
    if text {
        attrs.insert(Key::Text.attr());
        attrs.insert(Key::Format.attr());
    }
    t.fps.retain(|local, _| !attrs.contains(local));
}

/// Puts into the tier 2 of a **new shape** the fingerprint of the native outputs each of its items rests on, as the writer wrote them: the plain characters of the
/// text, the `draw:name`, the outline (the fingerprint of the geometry element written, when the element has one), and each fingerprinted cell as the reader
/// will rebuild it from the markup, which is absent, or number 4 for the custom line end the writer draws as number 4's marker.
pub(crate) fn stamp_new(
    t: &mut Tier2,
    text: &str,
    format: Option<Fp>,
    name: Option<&str>,
    outline: Option<Fp>,
    picture: Option<&[u8]>,
    cells: Written<'_>,
) {
    let (written, display, unjudged) = (cells.native, cells.display, cells.unjudged);
    let keys = Held::of(t).keys();
    for key in keys {
        let fp = match &key {
            Key::Text => Some(text_fp(text)),
            Key::Format => format,
            Key::Vsdx => Some(vsdx_fp(name_fp(name), outline)),
            Key::Foreign => Some(picture_fp(picture)),
            Key::Name => Some(name_fp(name)),
            Key::Master | Key::Section(_) => outline,
            Key::Cell(cell) if unjudged.contains(&cell.as_str()) => None,
            Key::Cell(cell) if is_shadow_cell(cell) => cells.shadow.map(|markup| shadow_fp(cell, markup)),
            Key::Cell(cell) => t.cells.get(cell.as_str()).map(|c| {
                // The custom end is drawn as number 4's marker, which the reader rebuilds as the cell 4; a cell with a formula whose value the style says (`written`) is rebuilt as
                // that value; any other carried cell is written as no attribute.
                // A display form written beside the cell (a hatch for `FillPattern`) is read back as the cell it says, which is the native output the fingerprint stands for.
                let native = if is_custom_end(cell, c) {
                    Value::from_number(4.0).map(Cell::constant)
                } else if super::fingerprint::is_custom_line_pattern(cell, c) {
                    // A line pattern of a master is written as a solid stroke, which the reader rebuilds as 1.
                    Value::from_number(1.0).map(Cell::constant)
                } else if let Some((_, shown)) = display.iter().find(|(name, _)| *name == cell.as_str()) {
                    shown.clone()
                } else if written.contains(&cell.as_str()) {
                    c.value.clone().map(Cell::constant)
                } else {
                    None
                };
                cell_fp(cell, native.as_ref())
            }),
        };
        if let Some(fp) = fp {
            t.fps.insert(key.attr(), fp.text());
        }
    }
}

/// Puts the model's own copies of the inherited sections into the tier 2 a style will carry, whole (each over the section of its key): the link to the master was stale
/// and is not written, and **the copies the reader made of what the master gave the shape are in no markup**, so that without this the data would be gone after the
/// save that took the link out.
pub(crate) fn keep_inherited(t: &mut Tier2, model: &diacraft_doc::Shape) {
    for name in INHERITED_SECTIONS {
        let Some(own) = model.sheet.sections.iter().find(|s| s.name.as_str() == name) else { continue };
        match t.sections.iter().position(|s| s.name.as_str() == name && s.ix.is_none()) {
            Some(at) => t.sections[at] = Arc::clone(own),
            None => t.sections.push(Arc::clone(own)),
        }
        t.gone.retain(|g| !matches!(g, Gone::Section(k) if k.name.as_str() == name && k.ix.is_none()));
    }
}

/// Takes the items tier 3 found stale when the file was read out of what a style carries, with their fingerprints, so that an edit of the shape does not write
/// them again as current items (`PageShapes::stale`).
pub(crate) fn drop_stale(t: &mut Tier2, stale: &[Key]) {
    if !stale.is_empty() {
        take_out(t, stale);
    }
}

/// Makes the fingerprints a tier 2 carries follow an edit of the shape, and **stamps the ones it lacks**: `t` is what the style will carry after the edit, `was` what
/// it carried (decoded from the file), `natives` the native outputs of the file's markup that its items rest on, as the file had them when it was read (`None` when the
/// read did not make them), and `outline` what the save does to the outline.
///
/// A fingerprint says what the native output was when the item was written, so that an edit of the output in another program is told. **A fingerprint is therefore
/// taken out only where the save rewrites its output**, and is the output's own wherever the save leaves it as the file has it, whether the item changed or not (a
/// name given in DiaCraft is carried, `draw:name` is not rewritten, so the fingerprint is the file's own `draw:name`'s: a rename in another program then differs). Per
/// item: the **text** is made again from the characters the save writes (the model's) where the item changed, and is the file's own where it did not; the **name** is
/// the file's own `draw:name` (no save of a shape of a file rewrites it); the **link to a master** and the **`Geometry` sections** are the file's outline where the save
/// does not write it, the outline made again from the path the save wrote and the file's other parts where it writes a custom shape's path, and are taken out where it
/// writes the outline in another way; a **cell** is the file's own where the item did not change, and is taken out where it did (the save may rewrite the attribute,
/// and what it writes is not known here). An item the file's natives do not say (no natives, or an output the element has not) keeps the fingerprint it had if it did not
/// change, and has none otherwise: it is then not judged, as before tier 3, and never taken for stale on a guess. A fingerprint whose item is gone goes with it.
pub(crate) fn restamp(t: &mut Tier2, was: &Tier2, natives: Option<&Natives>, outline: OutlineNow) {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    {
        let (now, before) = (Held::of(t), Held::of(was));
        // A fingerprint this build does not know is a newer build's: kept as it is.
        for (local, raw) in &t.fps {
            if Key::parse(local).is_none() {
                out.insert(local.clone(), raw.clone());
            }
        }
        for key in now.keys() {
            let unchanged = before.holds(&key) && !now.changed_from(&before, &key);
            // The fingerprint the tier 2 holds, when it is one.
            let kept = t.fps.get(&key.attr()).filter(|raw| Fp::parse(raw).is_some()).cloned();
            let fp: Option<String> = match &key {
                Key::Text if unchanged => natives.and_then(|n| n.text).map(Fp::text).or(kept),
                Key::Text => Some(text_fp(&t.text.as_ref().map(plain_of).unwrap_or_default()).text()),
                // The formatting of a text the save writes is not known here (the retext keeps the file's own styles): taken out, and the characters judge the item.
                Key::Format if unchanged => natives.and_then(|n| n.format).map(Fp::text).or(kept),
                Key::Format => None,
                // The VSDX data sits beside the name and the outline: the file's own where the save leaves the outline as it is; where the save writes it, it is not known here.
                Key::Vsdx => match outline {
                    OutlineNow::File => natives
                        .and_then(|n| n.name.map(|name| vsdx_fp(name, n.outline.map(|o| o.whole))))
                        .map(Fp::text)
                        .or(if unchanged { kept } else { None }),
                    OutlineNow::Whole(whole) => natives.and_then(|n| n.name).map(|name| vsdx_fp(name, Some(whole)).text()),
                    _ => None,
                },
                Key::Foreign => natives.and_then(|n| n.foreign).map(Fp::text).or(if unchanged { kept } else { None }),
                Key::Name => natives.and_then(|n| n.name).map(Fp::text).or(if unchanged { kept } else { None }),
                Key::Master | Key::Section(_) => {
                    let file = natives.and_then(|n| n.outline);
                    match outline {
                        OutlineNow::File => file.map(|o| o.whole.text()).or(if unchanged { kept } else { None }),
                        OutlineNow::Path(path) => file
                            .filter(|o| o.kind == OutlineKind::Custom)
                            .map(|o| join_outline(OutlineKind::Custom, path, o.modifiers, o.rest).text()),
                        OutlineNow::Unknown => None,
                        OutlineNow::Whole(whole) => Some(whole.text()),
                    }
                }
                Key::Cell(name) if unchanged => natives.and_then(|n| n.cells.get(name)).map(|fp| fp.text()).or(kept),
                Key::Cell(_) => None,
            };
            if let Some(fp) = fp {
                out.insert(key.attr(), fp);
            }
        }
        // The fingerprints of an extrusion's cells are no natives of the reader's: the one a cell that did not change has is kept, and the writer of an extrusion makes them anew.
        for (cell, _) in crate::extrusion::JUDGED {
            let key = Key::Cell(cell.to_owned());
            if before.holds(&key) && now.holds(&key) && !now.changed_from(&before, &key) {
                let attr = key.attr();
                if let Some(raw) = t.fps.get(&attr).filter(|raw| Fp::parse(raw).is_some()) {
                    out.insert(attr, raw.clone());
                }
            }
        }
    }
    t.fps = out;
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/tier3/tests.rs"]
mod tests;
