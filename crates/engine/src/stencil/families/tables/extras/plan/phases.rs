//! The phases of a master's dress: its routed ends, then its look, sections and text.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, Sheet, Text, TextPart, Value};

use crate::draw::callout_fields::MARK_ROW;
use crate::stencil::maths::SameMaths;
use crate::stencil::meta::exact_length;
use crate::stencil::{Units, put, row};

use super::{
    Align, Frame, Plan, Setting, connection_section, control_section, drop_sections, formula, geometry_sections, measure, named, number, plain,
    string_cell, tie_section,
};

/// The routed connector's frame is the connector tool's; its master's ends span the vector a drop gives it.
pub(super) fn routed_ends(plan: &Plan, vector: Option<(f64, f64)>, sheet: &mut Sheet) {
    if let (Frame::Routed, Some((x, y))) = (plan.frame, vector) {
        put(&mut sheet.cells, "EndX", exact_length(x));
        put(&mut sheet.cells, "EndY", exact_length(y));
    }
}

/// The look's fill, line, arrows, glue and locks, then the sections, the text and the measuring field. A one-dimensional shape DiaCraft makes has No Fill
/// (a hollow line end stays see-through); a link is one. A link with a closed filled body is the exception.
pub(super) fn finish_dress(plan: &Plan, units: Units, vector: Option<(f64, f64)>, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let cells = &mut sheet.cells;
    let look = plan.look;
    let no_fill = vector.is_some() && !plan.filled_body;
    put(cells, "FillPattern", number(f64::from(if no_fill { 0 } else { look.fill_pattern })));
    if let Some(rgb) = look.fill {
        put(cells, "FillForegnd", Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex()))));
    }
    if let Some(rgb) = look.ink {
        put(cells, "LineColor", Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex()))));
    }
    if plan.frame != Frame::Routed {
        put(cells, "BeginArrow", number(f64::from(look.begin)));
        put(cells, "EndArrow", number(f64::from(look.end)));
    }
    if plan.glue != 0 {
        put(cells, "GlueType", number(f64::from(plan.glue)));
    }
    for lock in plan.locks {
        put(cells, lock, number(1.0));
    }
    if !plan.paths.is_empty() {
        sheet.sections.extend(geometry_sections(plan.paths).into_iter().map(Arc::new));
    }
    if !plan.handles.is_empty() {
        sheet.sections.push(Arc::new(control_section(plan.handles)));
    }
    if plan.tie {
        sheet.sections.push(Arc::new(tie_section()));
    }
    if !plan.user.is_empty() || !plan.settings.is_empty() || plan.tie {
        let mut section = Section::new("User", None);
        if plan.tie {
            section.rows.push(named("msvStructureType", vec![("Value", string_cell("Callout"))]));
            section.rows.push(named(MARK_ROW, vec![("Value", string_cell("1"))]));
        }
        for (name, setting) in plan.settings {
            let value = match setting {
                Setting::Number(n) => plain(*n),
                Setting::Bool(on) => Cell::constant(Value::from_text(if *on { "1" } else { "0" })).with_unit("BOOL"),
            };
            section.rows.push(named(name, vec![("Value", value)]));
        }
        for (name, text) in plan.user {
            section.rows.push(named(name, vec![("Value", formula(text))]));
        }
        sheet.sections.push(Arc::new(section));
    }
    if plan.frame != Frame::Routed {
        sheet.sections.push(Arc::new(connection_section(plan.points)));
    }
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.rows.push(row(0, None, vec![("HorzAlign", number(if plan.block.align == Align::Centre { 1.0 } else { 0.0 }))]));
    let mut character = Section::new("Character", None);
    character.rows.push(row(
        0,
        None,
        vec![("Size", Cell::constant(Value::from_text(&crate::stencil::number_text(plan.block.pt / 72.0))).with_unit("PT"))],
    ));
    drop_sections(shape, &["Paragraph", "Character"]);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.push(Arc::new(paragraph));
    sheet.sections.push(Arc::new(character));
    if !plan.block.words.is_empty() {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(plan.block.words))], ..Default::default() }));
    }
    if plan.measure {
        // The width of a measuring link is its length on drop: the vector's, in inches.
        measure(units, plan.vector.0.same_hypot(plan.vector.1) / 25.4, shape);
    }
}
