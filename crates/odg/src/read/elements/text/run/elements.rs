//! The text elements of a paragraph: space, tab, line break, span, field, mark, drawing object and link.

use diacraft_container::xml::Node;
use diacraft_doc::RawNode;

use super::{
    ContentIn, ElementIn, MOST_SPACES, MOST_SPAN_DEPTH, Piece, Space, SpanOdf, content, field_value, has_other_attrs, holds_object_inside, own_cells,
    run_row, shell, span_layers, style_attr,
};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::{element_cost, raw_element_in};
use crate::read::styling::styles::Family;
use crate::read::values::names::{Attrs, Ns};
use crate::read::values::units;
use crate::read::{cost, kept};

/// `text:s`: `count` spaces, charged before the string is made.
pub(super) fn space(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, attrs: &Attrs<'_>) -> Result<(), OdgError> {
    let count = attrs.peek(Ns::Text, "c").and_then(units::integer).unwrap_or(1).clamp(1, MOST_SPACES);
    let count = usize::try_from(count).unwrap_or(1);
    r.text_units(count);
    r.take_text(count)?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    input.run.literal(ix, &" ".repeat(count));
    Ok(())
}

/// `text:tab`: a tab character.
pub(super) fn tab(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.take_text(1)?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    input.run.literal(ix, "\t");
    Ok(())
}

/// `text:line-break`: U+2028.
pub(super) fn line_break(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.take_text('\u{2028}'.len_utf8())?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    input.run.literal(ix, "\u{2028}");
    Ok(())
}

/// `text:span`: its own style's cells, its layers and its content, with its element when it has another attribute.
pub(super) fn span(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, attrs: &Attrs<'_>) -> Result<(), OdgError> {
    if input.depth >= MOST_SPAN_DEPTH {
        r.keep("text_element");
        return Ok(());
    }
    let style = attrs.peek(Ns::Text, "style-name").and_then(|name| input.cx.set.find(r, Family::Text, name, input.cx.file));
    let name = kept::held::named(r, input.cx.shared, attrs, Ns::Text, "style-name")?;
    // The span's own conversion counts what its style keeps without a cell, once.
    let size = input.st.size;
    own_cells(r, &mut *input.cx, style, input.run_cells, size)?;
    let inner = span_layers(r, &mut *input.cx, style, input.run_cells)?;
    let from = input.run.count;
    let opened = input.run.opened;
    input.run.opened = input.run.opened.saturating_add(1);
    let span_row = content(
        r,
        ContentIn {
            names: &mut *input.names,
            cx: &mut *input.cx,
            el: input.child,
            st: &mut *input.st,
            layers: &inner,
            run: &mut *input.run,
            depth: input.depth + 1,
        },
    )?;
    r.take_items(cost::TEXT_RUN)?;
    // A span that has an attribute besides its style name holds its element too.
    let skip = style_attr(&*input.names, input.child);
    let element = if has_other_attrs(input.child, skip) { Some(shell(r, &*input.names, input.child, skip)?) } else { None };
    input.run.spans.push(SpanOdf { style, name, from, to: input.run.count, row: span_row, span: true, element, opened });
    Ok(())
}

/// A field's element (`text:page-number`, `page-count`, `file-name`, `date` or `time`): its shown text, its formula and its cached value, with its element.
pub(super) fn field(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, attrs: &Attrs<'_>, kind: &str) -> Result<(), OdgError> {
    let fixed = attrs.peek(Ns::Text, "fixed").and_then(units::boolean).unwrap_or(false);
    // The shown text is held twice, in the text and as the field's cached value: charged from its nodes' lengths before it is made.
    let length: usize = input.child.children.iter().map(|n| if let Node::Text(t) | Node::CData(t) = n { t.len() } else { 0 }).sum();
    r.take_text(length.saturating_mul(2))?;
    let shown = input.child.text();
    let formula = match kind {
        "page-number" => Some("PAGENUMBER()"),
        "page-count" => Some("PAGECOUNT()"),
        "file-name" => Some("FILENAME()"),
        _ if !fixed => Some("NOW()"),
        _ => None,
    };
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    let from = input.run.count;
    let opened = input.run.opened;
    input.run.opened = input.run.opened.saturating_add(1);
    match formula {
        Some(formula) => {
            r.take_cells(1)?;
            r.take_items(cost::ROW)?;
            if attrs.peek(Ns::Style, "data-style-name").is_some() {
                r.keep("field_format");
            }
            let field = u32::try_from(input.st.fields.len()).unwrap_or(u32::MAX);
            input.st.fields.push(field_value(r, attrs, kind, formula, &shown)?);
            input.run.count = input.run.count.saturating_add(shown.chars().count());
            input.run.pieces.push(Piece::Field { ix: field, shown, row: ix });
            input.run.space = Space::Normal;
            input.run.trailing = None;
        }
        None => {
            r.keep("field");
            input.run.literal(ix, &shown);
        }
    }
    // The field's element, over the characters it shows.
    r.take_items(cost::TEXT_RUN)?;
    let element = Some(shell(r, &*input.names, input.child, None)?);
    input.run.spans.push(SpanOdf { style: None, name: None, from, to: input.run.count, row: None, span: false, element, opened });
    Ok(())
}

/// A mark that is held whole where it stands, a zero-width part of the text.
pub(super) fn mark(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.keep("text_mark");
    // The mark is held whole where it stands, a zero-width part of the text (`TextPart::OdfRaw`), charged before it is made.
    r.take_items(element_cost(input.child).saturating_add(1))?;
    input.run.pieces.push(Piece::Raw(RawNode::Element(raw_element_in(r, &*input.names, input.child)?)));
    Ok(())
}

/// A drawing object in a paragraph: held whole where it stands, and whether the text holds the frame of an object.
pub(super) fn drawing_object(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // **A drawing object in a paragraph**: a frame anchored as a character (a picture, a text box, an object), a shape, a group or a hyperlink round one. It is an
    // object the text holds at a place, and none of its characters (its own paragraphs, a picture's text) are the paragraph's: it is held whole where it stands, a zero-width part of the text
    // as a mark is (`TextPart::OdfRaw`), charged before it is made. Read as a run of the characters it holds, it would come apart on a save from the model: the frame would be written with nothing in
    // it and its picture and its paragraph after it, inside the paragraph.
    r.keep("text_object");
    r.take_items(element_cost(input.child).saturating_add(1))?;
    input.run.pieces.push(Piece::Raw(RawNode::Element(raw_element_in(r, &*input.names, input.child)?)));
    // A frame of an object anywhere in it (a text box in the frame, holding one) marks the text, as the walk into it did.
    input.st.holds_object |= holds_object_inside(&mut *input.names, input.child, input.depth);
    Ok(())
}

/// A hyperlink (`text:a`), another field or an element of another vocabulary: its text is read, the element is kept.
pub(super) fn link(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.keep("text_element");
    let from = input.run.count;
    let opened = input.run.opened;
    input.run.opened = input.run.opened.saturating_add(1);
    if input.depth < MOST_SPAN_DEPTH {
        content(
            r,
            ContentIn {
                names: &mut *input.names,
                cx: &mut *input.cx,
                el: input.child,
                st: &mut *input.st,
                layers: input.run_cells,
                run: &mut *input.run,
                depth: input.depth + 1,
            },
        )?;
    }
    // Its element, over the characters it shows, with the elements inside it as runs of their own.
    r.take_items(cost::TEXT_RUN)?;
    let element = Some(shell(r, &*input.names, input.child, None)?);
    input.run.spans.push(SpanOdf { style: None, name: None, from, to: input.run.count, row: None, span: false, element, opened });
    Ok(())
}
