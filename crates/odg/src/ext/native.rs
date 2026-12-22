//! What the reader rebuilds from the native markup of a shape the writer writes, and so what of the shape is tier 2 ("One test
//! decides tier 2 everywhere").
//!
//! **The rebuild is predicted, then compared.** [`rebuilt`] builds the sheet the rules of give for what was written
//! natively: the place, the style cells, the outline, the four side-middle connection rows and the plain text. The delta of the model against that
//! sheet ([`diacraft_sheetxml::sheet_delta`]) is exactly the cells and sections the rebuild would not give, and the cells it would give that the
//! model lacks ([`tier2_with`]).
//!
//! **The check of the bytes made reads the file back and compares** ([`reads_back`]), so a rebuild predicted too kindly is a refused save and never a
//! silent loss.

mod rebuild;

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Cells, Document, FormulaSlot, Links, Resolver, Section, SectionKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Text,
    TextPart, Value,
};
use diacraft_sheetxml::sheet_delta;

use super::fingerprint::{Key, cell_fp};
use super::names::Gone;
use super::payload::Tier2;

/// The cells of a frame that a segment written as an outline carries whole: the reader makes the first six of the box of the polyline (a model that lacks one has it said gone), and the
/// others it does not make (a model that lacks one has nothing to say).
const SEGMENT_MADE: [&str; 6] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"];

/// How the shape's frame is written: a 2-D shape's by its centre and size, a segment's by its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Frame {
    /// The centre of the frame on the page (inches, y up), its size, and the turn (radians, counterclockwise: the model's `Angle`, which the file's `rotate` holds, or minus it
    /// beside one mirror, `read::turn_beside_mirrors`) and the mirrors (`draw:mirror-horizontal`, `draw:mirror-vertical`) the writer wrote: the reader gives them back as `Angle`,
    /// `FlipX` and `FlipY`.
    TwoD { cx: f64, cy: f64, w: f64, h: f64, angle: f64, flip: (bool, bool) },
    /// A line or a connector: the ends are the cells' own.
    OneD,
    /// **A segment written as the outline it draws**: a `draw:polyline` or `draw:path` on the page, which the reader gives back as a 2-D shape of the box of its outline. The
    /// segment's frame is none of that shape's: its ends, the pose they work out and the geometry in its own frame ride in DiaCraft's data over it (every frame cell the model holds, whatever
    /// the box says, and the geometry's sections), so that a read gives the same segment back. The box is never predicted: no frame cell is the reader's.
    Segment,
}

/// **What the display forms of a style do beside the cells written natively**: a visible shadow, a gradient or a hatch is written for the programs that draw it, and the cells that go
/// with it ride in DiaCraft's data, so the reader (which makes a stand-in for each from the markup) gives back more than the model's cells say, and gives some of the model's fingerprinted
/// cells another value than the model has. The writer says both, so that the rebuild it predicts is the reader's.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Display {
    /// The cells the reader makes from the markup written whatever the model holds (a visible shadow gives `ShapeShdwType` 1, a gradient `FillGradientDir`): rebuilt as a cell the model's own
    /// is carried against, so that a model that lacks one has it taken out again, in tier 2.
    pub adds: Vec<&'static str>,
    /// The sections the reader makes the same way (the stops of a gradient: `FillGradient`).
    pub adds_sections: Vec<&'static str>,
    /// The fingerprinted cells whose native output the markup says another value for than the model's cell does (a hatch's `FillPattern` reads back as the solid stand-in 1, its `FillForegnd` as
    /// the ground): the cell the reader makes, or none.
    pub native: Vec<(&'static str, Option<Cell>)>,
    /// The fingerprinted cells that are **not judged** (no fingerprint is made for them): a cell whose native output is no more than a value the style chain may give as well (a hatch's
    /// `FillPattern` reads as the solid 1, which LibreOffice's parent style `standard` gives too, and the reader then leaves no local cell: a plain save of the file would call the carried
    /// pattern stale and drop it).
    pub unjudged: Vec<&'static str>,
    /// The shadow the style says, as the reader will make it (`write::styling::shadow`): what the fingerprints of the shadow's items stand for.
    pub shadow: Option<Box<Sheet>>,
}

/// What the writer wrote natively for a new shape.
#[derive(Clone, Debug)]
pub(crate) struct Native<'a> {
    pub frame: Frame,
    /// The style cells written natively, by name: each of them reads back with the value written.
    pub style: &'a [&'static str],
    /// The `Geometry` sections are written as the outline the reader reads back as the same rows.
    pub geometry: bool,
    /// How many `Geometry` sections the reader makes of the outline written when `geometry` is false: a section for each subpath (a placeholder rectangle is one). None of them is the
    /// model's own, which is carried (an outline written in sets and with arcs is several subpaths).
    pub outline_sections: usize,
    /// The shape is a picture frame: the reader gives it no `Geometry` section at all, so `geometry` is not asked and every
    /// `Geometry` section the model holds is tier 2.
    pub picture: bool,
    /// The `Connection` section is the four side middles the reader rebuilds (or none, where the reader adds none).
    pub connection: bool,
    /// The shape is a connector: the reader adds the `User` row `DiaCraftRoute` and the route kind, and rebuilds the glue formulas of its ends.
    pub connector: bool,
    /// The shape is a callout, a dimension line or a 3-D scene written as its own element: the reader gives it, with no picture to show, the `User` row `ODFObject` that names it
    /// So the row the model holds is the rebuild's, and a model that lacks it has the section carried.
    pub object: bool,
    /// For a connector, **the route kind the reader makes of the `draw:type` written** (`ShapeRouteStyle` and `ConLineRouteExt`): a cell of the model that is not that number is
    /// not reproduced, and is carried (the page's own route style a VSDX connector says as 0, a kind of the VSDX application's own). `None`: the cells are taken as the model holds them (the
    /// writer wrote the type from them).
    pub route: Option<(f64, f64)>,
    /// For a connector, whether each end is glued: the cells of a glued end and its trigger are rebuilt from the `Connect` row, whatever IDs the model had.
    pub glued: [bool; 2],
    /// The plain characters of the text, one paragraph after another between U+000A.
    pub text: &'a str,
    /// **The file says all of the text**: the paragraphs, runs, lists, headings and fields written natively are read back as the model's text and its `Paragraph`, `Character` and
    /// `Field` rows (each row confirmed by a held stamp, no carriage return, no tab stop marker, no field the file cannot hold). The text and those three sections are then reproduced, and tier 2
    /// carries none of them. False for a text that was written as plain characters, as it always was: the text and its rows are tier 2.
    pub text_native: bool,
    /// The fingerprint of the text's formatting as the markup written says it (`fingerprint::format_fp`): for a text written as plain characters it is the plain text's
    /// (`fingerprint::plain_format_fp`), and for the model writer's text it is what a read of the file made gives (`WriteWork::formats`). `None` when it is not known: the item is then judged by
    /// its characters alone.
    pub format: Option<super::fingerprint::Fp>,
    /// The bytes of the picture the frame written shows, which the shape's foreign data sits beside (`fingerprint::picture_fp`).
    pub picture_bytes: Option<&'a [u8]>,
    /// The kind of shape the reader gives the element written, which a shell carries the shape's kind against.
    pub expected: ShapeType,
    /// The `draw:name` written, which the reader gives both `Name` and `NameU`.
    pub name: Option<&'a str>,
    /// The row of the page's `Layer` section that the `draw:layer` written reads back as (the reader gives the shape that `LayerMember`); `None` when it reads back as
    /// none (a shape written on `layout`, or on one of LibreOffice's layers).
    pub layer: Option<u32>,
    /// The fingerprint of the outline written (`fingerprint::outline_fp`), for the tier-2 items that rest on it; `None` for a shape whose element has no
    /// outline to fingerprint (a line, a connector).
    pub outline: Option<super::fingerprint::Fp>,
    /// What the display forms written beside the cells do; `None` for a shape that has none.
    pub display: Option<&'a Display>,
    /// The title and the description written natively, as `svg:title` and `svg:desc`, each empty when none was written: the reader gives each back as a row of the
    /// `User` section in the form the files hold, **whatever the model's rows are** (its own, or the master's text an instance was written with). `None` for a shape whose element has none.
    pub alt: Option<(&'a str, &'a str)>,
}

/// Whether a cell holds no formula and a number within the writer's tolerance of `want`.
fn constant_near(cell: Option<&Cell>, want: f64) -> bool {
    let Some(cell) = cell else { return false };
    matches!(cell.formula, FormulaSlot::Absent)
        && cell.extra.is_none()
        && cell.raw.is_empty()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some_and(|n| crate::write::markup::lengths::same(n, want))
}

/// Whether a cell holds a number and no formula and nothing else of its own: what an end of a segment is (the reader reads each from its attribute).
fn plain_number(cell: Option<&Cell>) -> bool {
    cell.is_some_and(|c| {
        matches!(c.formula, FormulaSlot::Absent)
            && c.extra.is_none()
            && c.raw.is_empty()
            && c.value.as_ref().and_then(diacraft_doc::Value::number).is_some()
    })
}

/// Whether the style cell `name`, as the model holds it, is one the writer's attributes give back with the value the model has (the colour of a
/// fill or a line is written as `#rrggbb` in lower case, and a colour in capitals reads back in lower case, which is another text: it is tier 2).
pub(crate) fn style_reproduced(name: &str, cell: &Cell) -> bool {
    style_reproduced_by(name, cell, false)
}

/// [`style_reproduced`] for a shape an `.odg` reader made: **the reader makes every colour `#RRGGBB` in capitals**, whatever case the file wrote it in, so a colour
/// the model holds in capitals reads back as the model has it (and one in lower case does not).
pub(crate) fn style_reproduced_read(name: &str, cell: &Cell) -> bool {
    style_reproduced_by(name, cell, true)
}

fn style_reproduced_by(name: &str, cell: &Cell, read: bool) -> bool {
    if !matches!(cell.formula, FormulaSlot::Absent) || cell.extra.is_some() || !cell.raw.is_empty() {
        return false;
    }
    let Some(value) = cell.value.as_ref() else { return false };
    match name {
        "FillForegnd" | "LineColor" | "FillBkgnd" | "ShdwForegnd" => {
            let t = value.text();
            let digit = |b: u8| b.is_ascii_digit() || if read { (b'A'..=b'F').contains(&b) } else { (b'a'..=b'f').contains(&b) };
            t.len() == 7 && t.starts_with('#') && t.bytes().skip(1).all(digit)
        }
        _ => true,
    }
}

/// Whether a cell holds exactly the formula `text` of its own.
fn formula_is(cell: Option<&Cell>, text: &str) -> bool {
    cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)) && c.formula.text() == Some(text) && c.extra.is_none() && c.raw.is_empty())
}

/// Whether the value a cell holds is the length `want` to the nine places a drawing's cached values keep: a cache rounded there, of a width rounded there, is within a billionth of an inch.
fn to_nine_places(held: f64, want: f64) -> bool {
    (held - want).abs() <= 1e-9
}

/// A cell that is only here to be unequal to any the model holds: what stands for a cell the reader rebuilds in a form the model does not have.
fn unlike(name: &str) -> Cell {
    let mut cell = Cell::new();
    cell.raw.push("DiaCraftRebuild", name);
    cell
}

/// A section that is only here to be unequal to any the model holds.
fn unlike_section(key: &SectionKey) -> Section {
    let mut s = Section::new(key.name.as_str(), key.ix);
    s.raw.push("DiaCraftRebuild", "1");
    s
}

/// Whether a turn or flip cell the model holds is one the reader would also be given by the markup the writer wrote (`written`), or one the style carries that says
/// another (a carried turn that is the markup's within LibreOffice's grid is no reason for the reader to leave the pin alone).
fn turn_agrees(m: &Sheet, angle: f64, flip: (bool, bool)) -> bool {
    [("Angle", angle), ("FlipX", f64::from(u8::from(flip.0))), ("FlipY", f64::from(u8::from(flip.1)))].into_iter().all(|(name, written)| {
        let Some(c) = m.cells.get(name) else { return true };
        // The cell is carried unless the rebuild gives it as it is (the number written, or the constant 0 where nothing is written).
        let rebuilt_as_is = constant_near(Some(c), written);
        rebuilt_as_is || super::tier3::turn_close(c.value.as_ref().and_then(diacraft_doc::Value::number), written)
    })
}

/// The pin the reader gives a two-dimensional shape the writer wrote with this frame (`centre`, `size`, the `angle` and `flip` of `draw:transform`), whose model is
/// `m`: **the markup's edge plus the place the shape carries**, by the map of the turn and the mirrors the markup has (`tier3::derive_pins` and `derive_turned`:
/// the writer predicts the reader with the same functions), when the model carries a pin's place that is not the default and no turn that is not the markup's; the
/// centre otherwise. A pin that is this is not carried.
pub(crate) fn expected_pin(m: &Sheet, centre: (f64, f64), size: (f64, f64), angle: f64, flip: (bool, bool)) -> (f64, f64) {
    let (w, h) = size;
    let place = |name: &str, size_name: &str, extent: f64| -> Option<f64> {
        let c = m.cells.get(name)?;
        if formula_is(Some(c), &format!("{size_name}*0.5")) {
            return None;
        }
        super::tier3::place_value(c, Some(extent), size_name)
    };
    let (lx, ly) = (place("LocPinX", "Width", w), place("LocPinY", "Height", h));
    if (lx.is_none() && ly.is_none()) || !turn_agrees(m, angle, flip) {
        return centre;
    }
    // The vector from the pin's place to the centre of the frame, in the shape's own axes, as the page sees it.
    let (ox, oy) = super::tier3::map_of(angle, flip)(w / 2.0 - lx.unwrap_or(w / 2.0), h / 2.0 - ly.unwrap_or(h / 2.0));
    (centre.0 - ox, centre.1 - oy)
}

/// The cells the reader gives a two-dimensional shape written with this frame, as numbers: the pin is the frame's centre, its place half the size, and the turn and the
/// flips the markup says (`None` for a line, whose frame is its ends).
fn frame_sheet(frame: Frame) -> Option<Sheet> {
    let Frame::TwoD { cx, cy, w, h, angle, flip } = frame else { return None };
    let mut sheet = Sheet::default();
    let mut put = |name: &str, v: f64| {
        if let Some(v) = diacraft_doc::Value::from_number(v) {
            sheet.cells.insert(CellName::new(name), Cell::constant(v));
        }
    };
    for (name, v) in [("PinX", cx), ("PinY", cy), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0), ("Width", w), ("Height", h)] {
        put(name, v);
    }
    for (name, v) in [("Angle", angle), ("FlipX", f64::from(u8::from(flip.0))), ("FlipY", f64::from(u8::from(flip.1)))] {
        if v != 0.0 {
            put(name, v);
        }
    }
    Some(sheet)
}

/// Whether the reader would take out, or give another value to, a pin cell the tier 2 of a new shape carries: the pin is carried when it is not what the frame and the
/// place of the pin give (`expected_pin`), and **the reader keeps a carried pin only where it puts the frame's edge where the markup has it** (`tier3::derive_pins`).
/// A model whose cells agree has no such pin; a model whose cells do not (a width set, and the place of the pin, which is half of it, not calculated again) has one,
/// and the file would read back with the frame's centre as the pin, which is not the model's. The writer refuses it in words, and not after the check of the bytes.
pub(crate) fn carried_pin_the_reader_drops(n: &Native<'_>, t: &Tier2) -> bool {
    if !t.cells.contains_key("PinX") && !t.cells.contains_key("PinY") {
        return false;
    }
    let Some(native) = frame_sheet(n.frame) else { return false };
    let mut read = t.clone();
    super::tier3::derive_pins(&mut read, &native);
    ["PinX", "PinY"].iter().any(|name| t.cells.get(*name).is_some_and(|carried| read.cells.get(*name) != Some(carried)))
}

/// Puts into the rebuilt sheet the cells and sections the reader makes from the display forms written.
fn put_display(p: &mut Sheet, display: &Display) {
    for name in &display.adds {
        if !p.cells.contains_key(*name) {
            p.cells.insert(CellName::new(name), unlike(name));
        }
    }
    for name in &display.adds_sections {
        p.sections.push(Arc::new(unlike_section(&SectionKey::new(name, None))));
    }
}

/// Whether the markup can say all that a section holds: no attribute and no element that no field reads, on it or on a row of it. The reader makes a
/// section again from the markup, which holds none, so a section that holds any is not reproduced and rides whole in tier 2.
fn markup_says_all(section: &Section) -> bool {
    section.raw.is_empty() && section.passthrough.is_empty() && section.rows.iter().all(|row| row.raw.is_empty() && row.passthrough.is_empty())
}

/// Whether the turn or flip `cell` of `shape` is the constant 0 and has to come back as a cell, where the reader makes none of a frame that is not
/// turned or flipped: a guide holds its `Angle` as a cell, and the unknown elements of a VSDX file count the cells before them; an instance holds a 0 over its master,
/// whose turn or flip it would take without the cell.
pub(crate) fn zero_rides(shape: &Shape, cell: &Cell) -> bool {
    (shape.kind == ShapeType::Guide || shape.master.is_some() || shape.master_shape.is_some()) && constant_near(Some(cell), 0.0)
}

/// Puts into the rebuilt sheet the outline the reader makes of the one written: the model's sections where it reads them back, and a section that is not the model's
/// where it does not. A picture frame has none: nothing is rebuilt.
fn put_outline(p: &mut Sheet, m: &Sheet, n: &Native<'_>) {
    let geometry_key = |ix: u32| SectionKey::new("Geometry", Some(ix));
    if n.picture {
    } else if n.geometry {
        for s in m.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
            if !markup_says_all(s) {
                p.sections.push(Arc::new(unlike_section(&SectionKey::new("Geometry", s.ix))));
                continue;
            }
            // A segment's outline reads back as rows through its points and no flag of the section's own: one that holds a flag
            // (`NoFill` 1, as `connector.add` writes) is not what the reader gives, and is carried.
            if matches!(n.frame, Frame::OneD) && !s.cells.is_empty() {
                let mut rows = Section::clone(s);
                rows.cells = diacraft_doc::Cells::new();
                p.sections.push(Arc::new(rows));
            } else {
                p.sections.push(Arc::clone(s));
            }
        }
    } else {
        // The reader rebuilds a section for each subpath of the outline that was written in place of the rows (a placeholder rectangle is one), and none is the model's.
        for ix in 0..n.outline_sections.max(1) {
            let Ok(ix) = u32::try_from(ix) else { break };
            p.sections.push(Arc::new(unlike_section(&geometry_key(ix))));
        }
    }
}

/// The sheet the reader rebuilds from what was written natively: each cell and section the rebuild reproduces is the model's own, and the reader's
/// form stands in place of each it does not. A formula is reproduced by the same text, and a constant by a number within the writer's tolerance of
/// the one written, whatever its unit (`PinX` comes back as the frame's centre, within a rounding). A cell the rebuild leaves out is reproduced when
/// the model holds it as the constant 0 where 0 is its default (`Angle`, `FlipX`, `FlipY`). A cell that no native markup says (a user cell, a layer,
/// a master's data, a section the writer does not write) is tier 2.
pub(crate) fn rebuilt(shape: &Shape, n: &Native<'_>) -> Sheet {
    let m: &Sheet = &shape.sheet;
    let mut p = Sheet { links: m.links, ..Sheet::default() };
    rebuild::put_frame(shape, m, n, &mut p);
    rebuild::put_style_cells(m, n, &mut p);
    rebuild::put_display_forms(m, n, &mut p);
    rebuild::put_layer(n, &mut p);
    put_outline(&mut p, m, n);
    rebuild::put_text_rows(m, n, &mut p);
    rebuild::put_connection_rows(m, n, &mut p);
    rebuild::put_user_section(m, n, &mut p);
    p
}

/// The route kind cells of a connector the reader rebuilds from the `draw:type` written (`route`, the numbers the type gives them, `None` when the cells are taken as the
/// model holds them): a cell of the model that is another number is carried against the reader's. The reader gives a connector both cells, so a cell the model lacks is carried as gone: a
/// model may hold one of the two, or neither, as a drawn line that is glued does.
fn put_route(p: &mut Sheet, m: &Sheet, route: Option<(f64, f64)>) {
    let kinds = [("ShapeRouteStyle", route.map(|r| r.0)), ("ConLineRouteExt", route.map(|r| r.1))];
    for (name, written) in kinds {
        match (m.cells.get(name), written) {
            (Some(c), _) => {
                let reproduced = written.is_none_or(|w| constant_near(Some(c), w));
                p.cells.insert(CellName::new(name), if reproduced { c.clone() } else { unlike(name) });
            }
            (None, Some(w)) => {
                if let Some(value) = diacraft_doc::Value::from_number(w) {
                    p.cells.insert(CellName::new(name), Cell::constant(value));
                }
            }
            (None, None) => {}
        }
    }
}

/// The plain text the reader rebuilds from the characters written: one run of characters, and no text at all for none.
fn rebuilt_text(plain: &str) -> Option<Text> {
    (!plain.is_empty()).then(|| Text { parts: vec![TextPart::Chars(Arc::from(plain))], ..Default::default() })
}

/// A shape's tier 2: what of it the rebuild from `n` does not give. `referenced`: another shape's formula or glue names this shape, so that it keeps its `ID`. `markers` are the
/// deleted-member markers of a shape written as one element because its members are all markers: its shell holds them.
pub(crate) fn tier2_with(shape: &Shape, n: &Native<'_>, referenced: bool, markers: &[crate::delmarkers::Marker]) -> Tier2 {
    let p = rebuilt(shape, n);
    let delta = sheet_delta(&shape.sheet, &p);
    let mut t = Tier2::default();
    // `FillGradientEnabled` is 0 by default, and the reader gives the cell as 0 to a solid fill: a model that holds none, or the constant 0, is reproduced
    // (the same value, resolved).
    let default_zero = |name: &str, cell: Option<&Cell>| name == "FillGradientEnabled" && cell.is_none_or(|c| constant_near(Some(c), 0.0));
    for (name, cell) in delta.cells.changed {
        if !default_zero(name.as_str(), Some(cell)) {
            t.cells.insert(name.clone(), cell.clone());
        }
    }
    let mut gone: Vec<Gone> =
        delta.cells.removed.iter().filter(|name| !default_zero(name.as_str(), None)).map(|name| Gone::Cell(name.as_str().to_owned())).collect();
    // A placeholder cell the reader would rebuild and the model lacks is "gone"; one the model has is carried (above).
    for section in delta.sections {
        t.sections.push(Arc::new(section.section.clone()));
    }
    gone.extend(delta.removed_sections.into_iter().map(Gone::Section));
    // The text: the characters written, as one run.
    let wanted = rebuilt_text(n.text);
    match (&shape.text, &wanted) {
        // The file says the whole text: the reader gives back the paragraphs the model has.
        (Some(_), Some(_)) if n.text_native => {}
        (Some(have), Some(want)) if **have == *want => {}
        (None, None) => {}
        (Some(have), _) => t.text = Some((**have).clone()),
        (None, Some(_)) => gone.push(Gone::Text),
    }
    // The names: the reader gives `Name` and `NameU` the `draw:name` written.
    let written = n.name.map(Arc::<str>::from);
    if shape.name != written {
        match &shape.name {
            Some(v) => t.name = Some(v.to_string()),
            None => gone.push(Gone::Name),
        }
    }
    if shape.name_u != written {
        match &shape.name_u {
            Some(v) => t.name_u = Some(v.to_string()),
            None => gone.push(Gone::NameU),
        }
    }
    t.master = shape.master;
    t.master_shape = shape.master_shape;
    // A guide has no element of its own in ODF: the writer writes it as a shape, and the extension says what it is.
    t.kind = (shape.kind == ShapeType::Guide).then_some(ShapeType::Guide);
    // The VSDX data no ODF attribute says, and the foreign data beyond the picture: shells of the shape and of its foreign data.
    t.vsdx = super::shell::shape_shell_with(shape, &n.expected, markers).map(Arc::new);
    let reads = n.picture_bytes.map(|bytes| crate::package::picturetype::held_kind(bytes).map(|kind| kind.foreign));
    t.foreign = shape.foreign.as_deref().and_then(|f| super::shell::foreign_shell(f, reads));
    gone.sort_by_cached_key(Gone::token);
    gone.dedup();
    t.gone = gone;
    if !t.holds_nothing_but_id() || referenced {
        t.id = Some(shape.id);
    }
    // Tier 3: the fingerprint of the native outputs each item rests on, as written.
    let cells = super::tier3::Written {
        native: n.style,
        display: n.display.map_or(&[][..], |d| &d.native[..]),
        unjudged: n.display.map_or(&[][..], |d| &d.unjudged[..]),
        shadow: n.display.and_then(|d| d.shadow.as_deref()),
    };
    super::tier3::stamp_new(&mut t, n.text, n.format, n.name, n.outline, n.picture_bytes, cells);
    t
}

/// **What DiaCraft's data says of the style cells the engine holds as inherited**. The engine's copy of a new connector holds each cell of the line's look that its master
/// or the root style gives it as an inherited cell (`F="Inh"`) with the value it shows, so that the writer writes the attribute that draws the line ([`tier2_with`] takes it as reproduced). The model's
/// shape holds none of them: one that shows what the shape reads with no cell of its own is said to be **gone**, so that the file read again inherits it, and one that shows another value (the
/// cached value of a master's formula that reads the shape's data) is carried whole. Each is stamped with the fingerprint of what the markup gives, so that a value another program changes stands.
/// One that is carried and not judged (a display form) stays as it is. `shape` is at `at` in `doc`. Returns the steps it took.
pub(crate) fn restore_inherited(t: &mut Tier2, doc: &Document, at: &ShapeRef, shape: &Shape) -> usize {
    let held: Vec<(&CellName, &Cell)> = shape
        .sheet
        .cells
        .iter()
        .filter(|(name, cell)| cell.formula == FormulaSlot::Inherit && super::fingerprint::is_fingerprinted_cell(name.as_str()))
        .collect();
    let steps = shape.sheet.cells.len().saturating_add(held.len());
    if held.is_empty() {
        return steps;
    }
    let res = Resolver::new(doc);
    let master = res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape));
    let links = shape.sheet.links;
    for (name, cell) in held {
        let Some(shown) = &cell.value else { continue };
        let key = Key::Cell(name.as_str().to_owned()).attr();
        if !t.cells.contains_key(name) {
            // Written natively: the reader gives the constant back.
            t.fps.insert(key, cell_fp(name.as_str(), Some(&Cell::constant(shown.clone()))).text());
        } else if !t.fps.contains_key(&key) {
            continue;
        }
        if master.is_some_and(|master| shows_the_inherited(&res, doc, (master, links), name.as_str(), shown)) {
            t.cells.remove(name);
            t.gone.push(Gone::Cell(name.as_str().to_owned()));
        } else {
            t.cells.insert(name.clone(), cell.clone());
        }
    }
    t.gone.sort_by_cached_key(Gone::token);
    t.gone.dedup();
    if !t.holds_nothing_but_id() {
        t.id = Some(shape.id);
    }
    steps
}
/// Whether `shown` is what a shape reads for the style cell `name` with no cell of its own: its master shape's cell, or else the cell of the style its own link of the cell's family names (`links`;
/// the root style where it names none), or else the cell's default (a line end's size is 2, medium; every other is 0). A value the theme gives (`Themed`) is what the engine shows from the theme.
/// A colour held as an index of the palette is the colour of the index.
#[expect(clippy::cast_possible_truncation, reason = "a palette index is checked from 0 to 1e9 before the cast")]
fn shows_the_inherited(res: &Resolver<'_>, doc: &Document, (master, links): (&Shape, Links), name: &str, shown: &Value) -> bool {
    let held = match master.sheet.cells.get(name) {
        Some(cell) => match &cell.value {
            Some(value) => Some(value),
            None => return false,
        },
        None => {
            let link = if name.starts_with("Fill") { links.fill } else { links.line };
            let found = res.resolve(&SheetRef::Style(link.unwrap_or(0)), &CellAddr::direct(name));
            let held = found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref());
            if held.is_some_and(Value::is_themed) {
                return true;
            }
            held
        }
    };
    let Some(held) = held else {
        let default = if matches!(name, "BeginArrowSize" | "EndArrowSize") { 2.0 } else { 0.0 };
        return shown.number().is_some_and(|n| crate::write::markup::lengths::same(n, default));
    };
    match (held.number(), shown.number()) {
        (Some(a), Some(b)) => crate::write::markup::lengths::same(a, b),
        (Some(index), None) => {
            // As the readers of the drawing take an index: one that is no entry of the palette is entry 0.
            let index = if (0.0..1.0e9).contains(&index) { index.round() as i64 } else { 0 };
            let colour = doc.color(index).or_else(|| doc.color(0));
            colour.is_some_and(|c| shown.text().eq_ignore_ascii_case(&format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)))
        }
        _ => held.text().eq_ignore_ascii_case(shown.text()),
    }
}

/// The end cells `t` carries for a line or a connector, **with their values as the page has the ends** (`page`: the begin's place and the end's, in inches, y up), or `None` when no carried
/// end cell holds another value there (a shape outside a group, whose frame is the page).
///
/// **Why.** The model holds the ends of a member of a group in the group's frame, and the file holds them in the page's (a `draw:g` has no frame of its own). The reader judges a carried end
/// against the markup's, which is the page's, and takes the group's corner off the end cells of each member once it has measured the group (`read::elements::shapes`), the carried ones
/// among them. An end held in the group's frame was taken for one that another program had moved, and the file's own end stood in its place: a glue formula carried on it (`_WALKGLUE`)
/// was lost. The carried ends are written in the page's frame, so that the reader keeps them and puts them in the group's like the markup's. The copy is for the attributes
/// only: the check of the file made compares what it reads with the model's cells, `t` as it is.
pub(crate) fn with_ends_on_page(t: &Tier2, page: &[(f64, f64); 2]) -> Option<Tier2> {
    let mut out: Option<Tier2> = None;
    for (name, on_page) in [("BeginX", page[0].0), ("BeginY", page[0].1), ("EndX", page[1].0), ("EndY", page[1].1)] {
        let Some(held) = t.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) else { continue };
        if held == on_page {
            continue;
        }
        let Some(value) = diacraft_doc::Value::from_number(on_page) else { continue };
        if let Some(cell) = out.get_or_insert_with(|| t.clone()).cells.get_mut(name) {
            cell.value = Some(value);
        }
    }
    out
}

/// **A turn or a flip that DiaCraft's data carries for a member of a turned or flipped group, as the page shows it** (the reader takes it back into the group's frame
/// with what the markup gives, as it takes a carried end): the value of a carried `Angle` is `a + gx gy theta` and of a carried flip is the group's flip taken
/// off or put on, for the page pose `parent` of the frame the shape is in. Cells that hold no number stay; nothing changes for a frame that is not turned or flipped.
pub(crate) fn turn_cells_on_page(cells: &mut Cells, parent: crate::write::elements::own::PageTurn) {
    if parent == crate::write::elements::own::PageTurn::NONE {
        return;
    }
    let handed = parent.flips.0 * parent.flips.1;
    let number = |cells: &Cells, name: &str| cells.get(name).and_then(|c| c.value.as_ref()?.number());
    let put = |cells: &mut Cells, name: &str, value: f64| {
        if let Some(value) = Value::from_number(value)
            && let Some(cell) = cells.get_mut(name)
        {
            cell.value = Some(value);
        }
    };
    if let Some(v) = number(cells, "Angle") {
        put(cells, "Angle", parent.angle + handed * v);
    }
    for (name, flip) in [("FlipX", parent.flips.0), ("FlipY", parent.flips.1)] {
        if flip == -1.0
            && let Some(v) = number(cells, name)
        {
            put(cells, name, if v == 1.0 { 0.0 } else { 1.0 });
        }
    }
}

/// The `ID`s of the sheets that the formulas of a shape's cells name (`Sheet.5!Width`, `Sheet.5`), in order and once each, leaving out the cells named in
/// `skip` (the cells the reader rebuilds from the file's own glue, whatever `ID`s the model had).
pub(crate) fn named_sheets(sheet: &Sheet, skip: &[&str]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut scan = |text: Option<&str>| {
        if let Some(text) = text {
            collect_sheet_ids(text, &mut out);
        }
    };
    for (name, cell) in &sheet.cells {
        if !skip.contains(&name.as_str()) {
            scan(cell.formula.text());
        }
    }
    for section in &sheet.sections {
        for cell in section.cells.values() {
            scan(cell.formula.text());
        }
        for row in section.rows.iter() {
            for cell in row.cells.values() {
                scan(cell.formula.text());
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Every number that follows `Sheet.` in `text`, in any case.
fn collect_sheet_ids(text: &str, out: &mut Vec<u32>) {
    let lower = text.to_ascii_lowercase();
    for (at, word) in lower.match_indices("sheet.") {
        let digits: String = lower.get(at + word.len()..).unwrap_or_default().chars().take_while(char::is_ascii_digit).collect();
        if let Ok(id) = digits.parse::<u32>() {
            out.push(id);
        }
    }
}

/// The `ID`s of the sheets the formula of one cell names.
pub(crate) fn formula_sheets(cell: &Cell) -> Vec<u32> {
    let mut out = Vec::new();
    if let Some(text) = cell.formula.text() {
        collect_sheet_ids(text, &mut out);
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ the check of the file made

/// Whether two cells are the same for what a save promises: the same formula text, and where there is none the same value (the same text, or the same
/// number within a rounding), the same error, attributes and content; the unit is not compared, for it says only how a value shows.
fn cell_reads_back(a: &Cell, b: &Cell) -> bool {
    if a.formula.text() != b.formula.text() || a.error != b.error || a.extra != b.extra || a.raw != b.raw {
        return false;
    }
    if a.formula.text().is_some() {
        return true;
    }
    match (&a.value, &b.value) {
        (Some(x), Some(y)) => {
            x.text() == y.text() || x.number().zip(y.number()).is_some_and(|(m, n)| (m - n).abs() <= 1e-9 * (1.0 + m.abs().max(n.abs())))
        }
        (None, None) => true,
        _ => false,
    }
}

fn cells_read_back(a: &Cells, b: &Cells, steps: &mut u64) -> bool {
    let default_zero = |name: &CellName, c: Option<&Cell>| name.as_str() == "FillGradientEnabled" && c.is_none_or(|c| constant_near(Some(c), 0.0));
    let names: std::collections::BTreeSet<&CellName> = a.keys().chain(b.keys()).collect();
    names.into_iter().all(|name| {
        *steps = steps.saturating_add(1);
        match (a.get(name), b.get(name)) {
            (Some(x), Some(y)) => cell_reads_back(x, y),
            (x, y) => default_zero(name, x.or(y)),
        }
    })
}

/// The parts of a text with the runs of characters that follow each other made one, and the empty ones left out (one pass, with one string for a run).
fn runs_joined(text: &Text) -> Vec<TextPart> {
    let mut out: Vec<TextPart> = Vec::new();
    let mut run = String::new();
    for part in &text.parts {
        match part {
            TextPart::Chars(c) => run.push_str(c),
            // What the text holds whole of the file's markup (a mark, a drawing object in a paragraph) is no part of a tier-2 text (`model_tags.rs`): the writer leaves it out, and a save that
            // leaves it out is no text read back otherwise (a copy of a text frame that holds a picture in its paragraph is saved as it was before the frame was held).
            TextPart::OdfRaw(_) => {}
            other => {
                if !run.is_empty() {
                    out.push(TextPart::Chars(Arc::from(std::mem::take(&mut run))));
                }
                out.push(other.clone());
            }
        }
    }
    if !run.is_empty() {
        out.push(TextPart::Chars(Arc::from(run)));
    }
    out
}

/// Whether the shape `read`, as the file made reads, holds what tier 2 `t` carried and none of what it said is gone: its names and links to a master, its text, its
/// cells, and its sections with their rows and cells, each as it was written; and no cell, section, text or name that `gone` names. Only what tier 2 carries is
/// compared: what is written natively has the checks of its own, and a read adds cells and sections of its own (the layer, the rows of the text) that the model
/// of a shape never read does not have. A row type of `""` is none. `Err` says what differs, in words.
///
/// The work is linear in what tier 2 carries and in the sections of the shape read: its sections are indexed by their keys once, and each section carried is a look
/// in the index (a search of the shape's sections for each was a pass over them for each), every turn counted in `steps`.
pub(crate) fn reads_back(t: &Tier2, read: &Shape, steps: &mut u64) -> Result<(), &'static str> {
    if let Some(want) = &t.name
        && read.name.as_deref() != Some(want.as_str())
    {
        return Err("the name");
    }
    if let Some(want) = &t.name_u
        && read.name_u.as_deref() != Some(want.as_str())
    {
        return Err("the name");
    }
    if t.master != read.master || t.master_shape != read.master_shape {
        return Err("the links to a master");
    }
    if let Some(want) = &t.kind
        && read.kind != *want
    {
        return Err("the kind of the shape");
    }
    if let Some(want) = &t.text
        && read.text.as_deref().is_none_or(|text| text.parts != want.parts)
    {
        // Two runs of characters that follow each other are one run of the file's text, and an empty run is none: the text is the same text when its runs are.
        *steps = steps.saturating_add(want.parts.len() as u64);
        if read.text.as_deref().map(runs_joined) != Some(runs_joined(want)) {
            return Err("the text");
        }
    }
    let sheet = &*read.sheet;
    for (name, cell) in &t.cells {
        *steps = steps.saturating_add(1);
        match sheet.cells.get(name) {
            Some(back) if cell_reads_back(cell, back) => {}
            _ => return Err("a cell"),
        }
    }
    let mut by_key: std::collections::BTreeMap<(&str, Option<u32>), &Arc<Section>> = std::collections::BTreeMap::new();
    *steps = steps.saturating_add(sheet.sections.len() as u64);
    for s in &sheet.sections {
        by_key.entry((s.name.as_str(), s.ix)).or_insert(s);
    }
    for section in &t.sections {
        *steps = steps.saturating_add(1);
        let Some(back) = by_key.get(&(section.name.as_str(), section.ix)) else { return Err("a section that is not in the file") };
        if !cells_read_back(&section.cells, &back.cells, steps) || section.rows.len() != back.rows.len() {
            return Err("a section");
        }
        for (x, y) in section.rows.iter().zip(back.rows.iter()) {
            *steps = steps.saturating_add(1);
            let kind = |r: &diacraft_doc::Row| r.row_type.as_deref().filter(|t| !t.is_empty()).map(str::to_owned);
            if x.name != y.name
                || x.ix != y.ix
                || kind(x) != kind(y)
                || x.local_name != y.local_name
                || x.del != y.del
                || !cells_read_back(&x.cells, &y.cells, steps)
            {
                return Err("a row of a section");
            }
        }
    }
    for gone in &t.gone {
        *steps = steps.saturating_add(1);
        let held = match gone {
            Gone::Cell(name) => sheet.cells.contains_key(name.as_str()),
            Gone::Section(key) => by_key.contains_key(&(key.name.as_str(), key.ix)),
            Gone::Name => read.name.is_some(),
            Gone::NameU => read.name_u.is_some(),
            Gone::Text => read.text.is_some(),
        };
        if held {
            return Err("something said to be gone");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/native/tests.rs"]
mod tests;
