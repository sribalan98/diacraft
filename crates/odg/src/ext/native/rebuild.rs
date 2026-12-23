//! The phases of the sheet the reader rebuilds from what was written natively: frame and kind, style cells, display forms, layer, text rows, connection rows and the User section.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Row, Section, SectionKey, Shape, Sheet};

use super::{
    Frame, Native, SEGMENT_MADE, constant_near, expected_pin, formula_is, markup_says_all, plain_number, put_display, put_route, to_nine_places,
    unlike, unlike_section, zero_rides,
};
use crate::ext::connects::EndGlue;
use crate::write::markup;

/// A cell of the frame's builder: the model's own where the reader gives it, and one unlike the model's where the reader gives another.
fn keep_cell(m: &Sheet, p: &mut Sheet, name: &str, ok: bool) {
    let name = CellName::new(name);
    match m.cells.get(&name) {
        Some(c) if ok => {
            p.cells.insert(name, c.clone());
        }
        // The reader rebuilds the cell and the model's is not what it gives: the reader's form is another cell, so that the model's is written.
        _ => {
            let label = name.as_str().to_owned();
            p.cells.insert(name, unlike(&label));
        }
    }
}

/// Frame and kind: the cells the reader gives the frame written, and the frame's cells the model lacks or holds another value for.
pub(super) fn put_frame(shape: &Shape, m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    match n.frame {
        Frame::TwoD { cx, cy, w, h, angle, flip } => {
            let pin = |name: &str| m.cells.get(name);
            // A pin whose saved place is not the middle its formula says: the place is carried with its size, by which the reader knows that the number stands (`tier3::old_middle`).
            let old_x = crate::ext::tier3::old_middle(m, "LocPinX", "Width", w).is_some();
            let old_y = crate::ext::tier3::old_middle(m, "LocPinY", "Height", h).is_some();
            keep_cell(m, p, "Width", !old_x && constant_near(pin("Width"), w));
            keep_cell(m, p, "Height", !old_y && constant_near(pin("Height"), h));
            // A place that is half the size is what the reader gives, unless the model's size is not the one the markup says (a 3-D scene turned, written in the box LibreOffice fits it into): the
            // cached half of the box is then not the model's.
            let off = |name: &str, said: f64| pin(name).and_then(|c| c.value.as_ref()?.number()).is_some_and(|v| !markup::lengths::same(v, said));
            keep_cell(m, p, "LocPinX", !old_x && !off("Width", w) && formula_is(pin("LocPinX"), "Width*0.5"));
            keep_cell(m, p, "LocPinY", !old_y && !off("Height", h) && formula_is(pin("LocPinY"), "Height*0.5"));
            // The pin is what the reader gives: the markup's edge plus the place the shape carries, by the map of the turn and the mirrors the markup has, when the
            // reader derives it (`tier3::derive_pins`, `tier3::derive_turned`), and the centre otherwise; a pin that is what the reader gives is not carried.
            let (px, py) = expected_pin(m, (cx, cy), (w, h), angle, flip);
            keep_cell(m, p, "PinX", constant_near(pin("PinX"), px));
            keep_cell(m, p, "PinY", constant_near(pin("PinY"), py));
            // `Angle`, `FlipX` and `FlipY` are written only when they are not 0: the constant 0 is the default the reader gives a cell
            // it leaves out. A shape the writer wrote turned (`draw:transform`) or mirrored has the cell the reader gives it: the turn, and 1. A cell that
            // is not the number written is the model's alone (a turn of more than a half turn is written as the turn it is, the other way round).
            let written = [("Angle", angle), ("FlipX", f64::from(u8::from(flip.0))), ("FlipY", f64::from(u8::from(flip.1)))];
            for (name, value) in written {
                if value != 0.0 {
                    keep_cell(m, p, name, constant_near(m.cells.get(name), value));
                    continue;
                }
                // Nothing written: a cell that is the constant 0 is the default the reader gives. Any other cell is not in the rebuild, so it is the model's alone and
                // is carried (the reader would have none), and so is a 0 that has to come back as a cell (`zero_rides`).
                if let Some(c) = m.cells.get(name)
                    && constant_near(Some(c), 0.0)
                    && !zero_rides(shape, c)
                {
                    p.cells.insert(CellName::new(name), c.clone());
                }
            }
        }
        Frame::OneD => {
            let pin = |name: &str| m.cells.get(name);
            // The reader gives an end on a point of a shape the formula of that point, and any other glued end none: another formula is the drawing's.
            let end = |name: &str, glued: Option<EndGlue>| glued.is_some_and(|glue| glue.gives_cell(pin(name))) || plain_number(pin(name));
            keep_cell(m, p, "BeginX", end("BeginX", n.glued[0]));
            keep_cell(m, p, "BeginY", end("BeginY", n.glued[0]));
            keep_cell(m, p, "EndX", end("EndX", n.glued[1]));
            keep_cell(m, p, "EndY", end("EndY", n.glued[1]));
            keep_cell(m, p, "Width", formula_is(pin("Width"), "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"));
            keep_cell(m, p, "Height", constant_near(pin("Height"), 0.0));
            keep_cell(m, p, "Angle", formula_is(pin("Angle"), "ATAN2(EndY-BeginY,EndX-BeginX)"));
            keep_cell(m, p, "PinX", formula_is(pin("PinX"), "(BeginX+EndX)/2"));
            keep_cell(m, p, "PinY", formula_is(pin("PinY"), "(BeginY+EndY)/2"));
            // The local pin is the reader's only with the value the reader gives it too, half the length and 0: a shape whose own `Width` or `Height` is another (a figure with a frame of its
            // own) holds another value under the same formula, which is carried.
            let at = |name: &str| pin(name).and_then(|c| c.value.as_ref()?.number());
            // (An end of no number is written at the 0 it counts for.)
            let to = |name: &str| crate::write::elements::own::frame_number(m, name);
            let length = to("BeginX").zip(to("BeginY")).zip(to("EndX").zip(to("EndY"))).map(|((bx, by), (ex, ey))| (ex - bx).hypot(ey - by));
            let holds = |name: &str, want: f64| at(name).is_some_and(|v| to_nine_places(v, want));
            keep_cell(m, p, "LocPinX", formula_is(pin("LocPinX"), "Width*0.5") && length.is_none_or(|l| holds("LocPinX", l * 0.5)));
            keep_cell(m, p, "LocPinY", formula_is(pin("LocPinY"), "Height*0.5") && holds("LocPinY", 0.0));
        }
        Frame::Segment => {
            // Every frame cell of the model is carried, and none is the reader's: a cell the reader makes of the polyline's box and the model lacks is said gone, and a cell the reader does not
            // make and the model lacks is nothing to say.
            for name in crate::write::elements::own::POSE_CELLS {
                if SEGMENT_MADE.contains(&name) || m.cells.contains_key(name) {
                    p.cells.insert(CellName::new(name), unlike(name));
                }
            }
        }
    }
}

/// The style cells written natively: each reads back as written, and **one with a formula, or an inherited one (`F="Inh"`), as the constant it was worked out to** (its attribute says the value, so
/// what the cell holds beside it is carried).
pub(super) fn put_style_cells(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    for name in n.style {
        if let Some(c) = m.cells.get(*name) {
            let read = if matches!(c.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) {
                Cell { value: c.value.clone(), unit: c.unit.clone(), ..Cell::default() }
            } else {
                c.clone()
            };
            p.cells.insert(CellName::new(name), read);
        }
    }
}

/// The cells and sections the reader makes from the display forms written: where the model holds the cell as the reader gives it, it is the cell above; otherwise the reader's cell is
/// another than the model's, and the model's is carried against it (or taken out, when the model has none).
pub(super) fn put_display_forms(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    if let Some(display) = n.display {
        put_display(p, display);
        // A colour written natively that the reader gives back in another form (`fx::display_of`) is the reader's cell here, so that the model's is carried against it.
        for (name, read) in &display.native {
            if matches!(*name, "FillForegnd" | "LineColor" | "ShdwForegnd")
                && let Some(read) = read
                && p.cells.contains_key(*name)
            {
                p.cells.insert(CellName::new(name), read.clone());
            }
        }
    }
    if n.connector {
        // The route kind is the reader's, from the file's own `draw:type`. (The triggers of the ends are the model's alone: the reader makes none.)
        put_route(p, m, n.route);
    }
}

/// The layer: what the reader makes of the `draw:layer` written (a row of the page's layers, as text), which the model's `LayerMember` is when it says the same.
pub(super) fn put_layer(n: &Native<'_>, p: &mut Sheet) {
    if let Some(row) = n.layer {
        let reads = Cell::constant(diacraft_doc::Value::from_text(&row.to_string()));
        p.cells.insert(CellName::new("LayerMember"), reads);
    }
}

/// A text the file says whole: its rows are what the reader gives back (modulo the `IX`es it numbers anew). A size of 0 is written as the least the file takes, which the
/// reader gives back: the `Character` rows ride in tier 2, with the 0.
pub(super) fn put_text_rows(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    if n.text_native {
        for s in m.sections.iter().filter(|s| matches!(s.name.as_str(), "Paragraph" | "Character" | "Field")) {
            if crate::write::paragraphs::runs::zero_size_in(s) {
                p.sections.push(Arc::new(unlike_section(&SectionKey::new(s.name.as_str(), s.ix))));
            } else {
                p.sections.push(Arc::clone(s));
            }
        }
    }
}

/// The reader gives every shape it reads the four standard rows, a line and a connector included: a model that holds no `Connection` section has it
/// gone, whatever its frame (a segment with none came back with four, and the check after the save named them).
pub(super) fn put_connection_rows(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    let connection_key = SectionKey::new("Connection", None);
    match m.sections.iter().find(|s| s.name.as_str() == "Connection") {
        Some(s) if n.connection && markup_says_all(s) => p.sections.push(Arc::clone(s)),
        _ => p.sections.push(Arc::new(unlike_section(&connection_key))),
    }
}

/// The `User` section the reader rebuilds: a connector's `DiaCraftRoute` row (the model's own, which marks a route the router may route again), then the title and the description
/// written natively, each as the row the files hold. A connector that lacks the marker is tier 2; so is a section that holds any other row, a row of another form, and a
/// section with cells of its own: the delta against the section rebuilt carries it whole, and a model that holds none of the rows the reader makes has them taken away (`Gone`).
pub(super) fn put_user_section(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    let user_key = SectionKey::new("User", None);
    let model_user = m.sections.iter().find(|s| s.name.as_str() == "User");
    let marker: Option<Vec<Arc<Row>>> = if n.connector || n.object {
        let name = if n.connector { "DiaCraftRoute" } else { "ODFObject" };
        model_user.map(|s| s.rows.iter().filter(|r| r.name.as_deref() == Some(name)).cloned().collect()).filter(|rows: &Vec<_>| !rows.is_empty())
    } else {
        Some(Vec::new())
    };
    let alt_rows: Vec<Arc<Row>> = n
        .alt
        .into_iter()
        .flat_map(|(title, description)| [(diacraft_doc::alt_text::TITLE_ROW, title), (diacraft_doc::alt_text::DESCRIPTION_ROW, description)])
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| Arc::new(diacraft_doc::alt_text::standard_row(name, text)))
        .collect();
    match marker {
        Some(rows) if rows.is_empty() && alt_rows.is_empty() => {}
        Some(rows) => {
            let mut section = Section::new("User", None);
            section.rows = rows.into_iter().chain(alt_rows).collect();
            p.sections.push(Arc::new(section));
        }
        None => p.sections.push(Arc::new(unlike_section(&user_key))),
    }
}
