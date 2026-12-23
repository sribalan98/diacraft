//! The pictograms of the Business Process stencils whose name stands below the picture: Compliance Shapes, IT Service Management Shapes and Work Flow Diagram Shapes.
//!
//! **Drawn on the workflow family's pen** (`family_workflow::pen`), so that a picture is made into members the one way the catalogue knows: each member covers the whole box
//! and paints one look, and a theme recolours it. A department of Work Flow Diagram Shapes **is the same picture as the Department stencil's** (WFD M18: "so that a department looks the same in
//! both"): it is drawn by that stencil's own [`Art`]. The Compliance and IT Service Management pictures and the few Work Flow Diagram subjects the Department stencil has no picture for are drawn
//! here, from each master's look words (M18), with the pen's plain shapes.
//!
//! * Our rule, on M4, M6 and M8: a picture is a group with no figure of its own (its box is a path with no line and no fill, which a connector glued to the whole shape reaches),
//!   its members, and on top a member that holds the name (`IsTextEditTarget` 0 on the group: typing goes to that member, and an `.odg` save takes words on a member). The name's block is the
//!   spec's (a share of the box, below it); its pin is the group's one hidden handle (`SETATREF`), so the handle moves the name.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::finish::{controls_section, digits, hide_data, length_of, moves_text};
use super::spec::{Block, Extra};
use crate::stencil::family_workflow::build::picture_members;
use crate::stencil::family_workflow::pen::{At, Ink, Pen};
use crate::stencil::family_workflow::pictures::{Art, draw};
use crate::stencil::{MASTER_SHAPE_ID, flagged_section, length, number_text, plain, put, row};

/// The line weight of a picture's members, in points (the specs' 0.75 pt for Compliance, 0.24 pt elsewhere; our pictures read better at one weight).
const LINE_PT: f64 = 0.75;

/// What a picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Picture {
    /// A picture of the workflow family's.
    Art(Art),
    /// One drawn here.
    Own(Own),
}

/// The pictures drawn here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Own {
    Risk,
    Control,
    Assertion,
    Input,
    Output,
    Reviewer,
    Role,
    Incident,
    ServiceRequest,
    RequestForChange,
    ConfigurationDatabase,
    MailRoom,
}

fn person(p: &mut Pen, x: f64, y: f64, s: f64, ink: Ink) {
    p.dome(ink, x - 0.32 * s, y, 0.64 * s, 0.5 * s, 0.22 * s);
    p.circle(Ink::Paper, (x, y + 0.68 * s), 0.17 * s);
}

fn tray(p: &mut Pen) {
    p.poly(Ink::Sky, &[(12.0, 10.0), (88.0, 10.0), (88.0, 42.0), (74.0, 42.0), (66.0, 28.0), (34.0, 28.0), (26.0, 42.0), (12.0, 42.0)]);
}

fn card(p: &mut Pen) {
    p.round(Ink::Paper, 14.0, 6.0, 72.0, 88.0, 6.0);
    p.bar(Ink::Teal, 14.0, 78.0, 72.0, 10.0);
}

/// Draws one of our own pictures on the pen's canvas of 100 by 100.
fn own(picture: Own, p: &mut Pen) {
    match picture {
        Own::Risk => {
            p.poly(Ink::Gold, &[(50.0, 92.0), (96.0, 8.0), (4.0, 8.0)]);
            p.flat(Ink::Line, &[(45.0, 66.0), (55.0, 66.0), (52.5, 34.0), (47.5, 34.0)]);
            p.dot(Ink::Line, (50.0, 22.0), 5.0);
        }
        Own::Control => {
            p.poly(Ink::Teal, &[(50.0, 96.0), (90.0, 82.0), (86.0, 40.0), (50.0, 4.0), (14.0, 40.0), (10.0, 82.0)]);
            p.stroke(Ink::Paper, Some(2.5), &[(30.0, 52.0), (45.0, 36.0), (72.0, 68.0)]);
        }
        Own::Assertion => {
            p.poly(Ink::Paper, &[(16.0, 4.0), (84.0, 4.0), (84.0, 76.0), (66.0, 96.0), (16.0, 96.0)]);
            p.strokes(Ink::Slate, Some(0.5), &[&[(28.0, 80.0), (60.0, 80.0)], &[(28.0, 68.0), (70.0, 68.0)]]);
            p.stroke(Ink::Leaf, Some(3.0), &[(30.0, 34.0), (44.0, 20.0), (72.0, 50.0)]);
        }
        Own::Input => {
            tray(p);
            p.poly(Ink::Teal, &[(4.0, 64.0), (34.0, 64.0), (34.0, 76.0), (54.0, 56.0), (34.0, 36.0), (34.0, 48.0), (4.0, 48.0)]);
        }
        Own::Output => {
            tray(p);
            p.poly(Ink::Rust, &[(46.0, 64.0), (76.0, 64.0), (76.0, 76.0), (96.0, 56.0), (76.0, 36.0), (76.0, 48.0), (46.0, 48.0)]);
        }
        Own::Reviewer => {
            person(p, 40.0, 4.0, 90.0, Ink::Slate);
            p.ring(Ink::Line, Some(2.0), (74.0, 44.0), 13.0, 13.0);
            p.stroke(Ink::Line, Some(3.0), &[(83.0, 35.0), (96.0, 20.0)]);
        }
        Own::Role => {
            p.ellipse(Ink::Sky, (50.0, 50.0), 46.0, 46.0);
            person(p, 50.0, 12.0, 72.0, Ink::Teal);
        }
        Own::Incident => {
            card(p);
            p.poly(Ink::Gold, &[(56.0, 70.0), (34.0, 40.0), (50.0, 40.0), (40.0, 14.0), (68.0, 48.0), (52.0, 48.0)]);
        }
        Own::ServiceRequest => {
            card(p);
            p.poly(Ink::Sky, &[(26.0, 66.0), (74.0, 66.0), (74.0, 34.0), (46.0, 34.0), (34.0, 22.0), (36.0, 34.0), (26.0, 34.0)]);
        }
        Own::RequestForChange => {
            card(p);
            p.curve(Ink::Rust, Some(2.5), (28.0, 46.0), (50.0, 68.0), (72.0, 50.0));
            p.flat(Ink::Rust, &[(66.0, 56.0), (78.0, 56.0), (74.0, 44.0)]);
            p.curve(Ink::Leaf, Some(2.5), (72.0, 30.0), (50.0, 12.0), (28.0, 28.0));
            p.flat(Ink::Leaf, &[(34.0, 22.0), (22.0, 22.0), (26.0, 34.0)]);
        }
        Own::ConfigurationDatabase => {
            p.drum(Ink::Teal, 14.0, 14.0, 72.0, 70.0, 10.0);
            p.ellipse(Ink::Sky, (50.0, 84.0), 36.0, 10.0);
            p.stroke(Ink::Paper, Some(1.5), &[(34.0, 40.0), (50.0, 60.0), (66.0, 40.0), (34.0, 40.0)]);
            for at in [(34.0, 40.0), (50.0, 60.0), (66.0, 40.0)] {
                p.dot(Ink::Paper, at, 5.0);
            }
        }
        Own::MailRoom => {
            p.rect(Ink::Paper, 8.0, 8.0, 84.0, 84.0);
            for (column, row) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)] {
                let (x, y): At = (12.0 + 27.0 * f64::from(column), 12.0 + 40.0 * f64::from(row));
                p.rect(Ink::Sky, x, y, 22.0, 34.0);
            }
            for (x, y) in [(15.0, 20.0), (66.0, 20.0), (42.0, 60.0)] {
                p.rect(Ink::Gold, x, y, 16.0, 11.0);
            }
        }
    }
}

/// The parts of a picture and its canvas.
fn drawn(picture: Picture) -> (Vec<crate::stencil::family_workflow::pen::Part>, (f64, f64)) {
    let mut p = Pen::new();
    match picture {
        Picture::Art(art) => draw(art, &mut p),
        Picture::Own(mine) => own(mine, &mut p),
    }
    let canvas = p.size();
    (p.into_parts(), canvas)
}

/// The `Geometry` section of the group's own box: no line and no fill.
fn frame_section() -> Section {
    let mut section = flagged_section(0, false);
    put(&mut section.cells, "NoLine", plain(1.0));
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    for (n, (fx, fy)) in corners.iter().enumerate() {
        let side = |of: &str, share: f64| if share == 0.0 { length(0.0) } else { length_of(of) };
        let kind = if n == 0 { "MoveTo" } else { "LineTo" };
        let ix = u32::try_from(n).unwrap_or(0).saturating_add(1);
        section.append_row(row(ix, Some(kind), vec![("X", side("Width", *fx)), ("Y", side("Height", *fy))]));
    }
    section
}

/// The member that holds the name: the group's whole box, painting nothing, with the text's format and block.
fn words_member(id: u32, extra: &Extra, handle_row: Option<&str>, width_in: f64) -> Shape {
    let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (name, text) in [("PinX", "Sheet.5!Width*0.5"), ("PinY", "Sheet.5!Height*0.5"), ("Width", "Sheet.5!Width"), ("Height", "Sheet.5!Height")] {
        put(cells, name, length_of(&format!("GUARD({text})")));
    }
    put(cells, "LocPinX", length_of("Width*0.5"));
    put(cells, "LocPinY", length_of("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    put(cells, "FillPattern", plain(0.0));
    put(cells, "LinePattern", plain(0.0));
    if extra.text_angle != 0.0 {
        put(cells, "TxtAngle", Cell::with_formula(&format!("{} deg", digits(extra.text_angle)), None).with_unit("DEG"));
    }
    put(cells, "VerticalAlign", plain(f64::from(extra.align.1)));
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(cells, name, Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT"));
    }
    // A name the spec gives no block of its own (or one narrower than half an inch, the reference's empty name) stands at the handle below the picture, as wide and as tall as its words
    // (the workflow family's pictograms do the same); the least size follows the drop scale.
    let fitted = match extra.block {
        Block::Outline => true,
        Block::Share { w, .. } => w * width_in < 0.5,
        Block::Line { .. } => false,
    };
    if let (true, Some(row)) = (fitted, handle_row) {
        let least = "0*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)";
        for (name, text) in [
            ("TxtPinX", format!("SETATREF(Sheet.5!Controls.{row})")),
            ("TxtPinY", format!("SETATREF(Sheet.5!Controls.{row}.Y)")),
            ("TxtWidth", format!("MAX({least},TEXTWIDTH(TheText))")),
            ("TxtHeight", format!("MAX({least},TEXTHEIGHT(TheText,TxtWidth))")),
            ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
            ("TxtLocPinY", "TxtHeight".to_owned()),
        ] {
            put(cells, name, length_of(&text));
        }
    } else if let Block::Share { w, h, x, y, loc } = extra.block {
        let (pin_x, pin_y) = match handle_row {
            Some(row) => (format!("SETATREF(Sheet.5!Controls.{row})"), format!("SETATREF(Sheet.5!Controls.{row}.Y)")),
            None => (format!("Width*{}", digits(x)), format!("Height*{}", digits(y))),
        };
        for (name, text) in [
            ("TxtPinX", pin_x),
            ("TxtPinY", pin_y),
            ("TxtWidth", format!("Width*{}", digits(w))),
            ("TxtHeight", format!("Height*{}", digits(h))),
            ("TxtLocPinX", format!("TxtWidth*{}", digits(loc.0))),
            ("TxtLocPinY", format!("TxtHeight*{}", digits(loc.1))),
        ] {
            put(cells, name, length_of(&text));
        }
    }
    let mut characters = Section::new("Character", None);
    characters.append_row(row(0, None, vec![("Size", length(extra.text_pt / 72.0))]));
    sheet.insert_section(usize::MAX, Arc::new(characters));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(extra.align.0)))]));
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
    sheet.insert_section(0, Arc::new(frame_section()));
    let text = (!extra.words.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(extra.words))], ..Text::default() }));
    let name: Arc<str> = Arc::from("Text");
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// The member that holds the words of a part of the House of Quality: the same as a picture's name, with no handle.
pub(super) fn text_member(id: u32, extra: &Extra) -> Shape {
    words_member(id, extra, None, 0.0)
}

/// The master's shape as a picture: its members, the name's member on top, the group's box and the handle that moves the name.
pub(super) fn finish(picture: Picture, extra: &Extra, (w, h): (f64, f64), shape: &mut Shape) {
    let size_mm = (w * 25.4, h * 25.4);
    let (parts, canvas) = drawn(picture);
    let mut members = picture_members(&parts, canvas, size_mm, LINE_PT);
    let place = u32::try_from(members.len()).unwrap_or(0);
    let words_id = MASTER_SHAPE_ID.saturating_add(1).saturating_add(place);
    let handle_row = extra.handles.iter().find(|h| moves_text(h)).map(|h| h.row);
    members.push(Arc::new(words_member(words_id, extra, handle_row, w)));
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(&mut sheet.cells, "IsTextEditTarget", plain(0.0));
    if !extra.handles.is_empty() {
        sheet.insert_section(usize::MAX, Arc::new(controls_section(extra.handles, (w, h))));
    }
    sheet.insert_section(0, Arc::new(frame_section()));
    // The picture's words are the member's: the group holds no text and no format of its own.
    sheet.remove_sections(|s| matches!(s.name.as_str(), "Character" | "Paragraph"));
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members), text: None, ..shape.clone() };
    hide_data(extra.hidden_data, shape);
}
