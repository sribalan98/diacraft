//! The text elements of a paragraph: space, tab, line break, span, field, mark, drawing object and link.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{RawElement, RawNode};

use super::beside::READ_HERE;
use super::{
    ContentIn, ElementIn, MOST_SPACES, MOST_SPAN_DEPTH, Piece, Run, Space, SpanOdf, content, field_value, has_other_attrs, own_cells, run_row, shell,
    shells::whole, span_layers, style_attr,
};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::{element_cost, frame_holds_object, raw_element_in};
use crate::read::styling::styles::Family;
use crate::read::values::names::{Attr, Attrs, Names, Ns};
use crate::read::values::units;
use crate::read::{cost, kept};

/// How much of a paragraph had been read before an element round characters.
struct Before {
    pieces: usize,
    spans: usize,
    fields: usize,
    /// The elements of no character and the marks.
    ends: [usize; 2],
}

/// `text:s`: `count` spaces, charged before the string is made.
pub(super) fn space(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, attrs: &Attrs<'_>) -> Result<(), OdgError> {
    let count = attrs.peek(Ns::Text, "c").and_then(units::integer).unwrap_or(1).clamp(1, MOST_SPACES);
    let count = usize::try_from(count).unwrap_or(1);
    r.text_units(count);
    r.take_text(count)?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    let from = input.run.count;
    input.run.literal(ix, &" ".repeat(count));
    hold_white_space(r, input, from)
}

/// `text:tab`: a tab character.
pub(super) fn tab(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.take_text(1)?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    let from = input.run.count;
    input.run.literal(ix, "\t");
    hold_white_space(r, input, from)
}

/// `text:line-break`: U+2028.
pub(super) fn line_break(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.take_text('\u{2028}'.len_utf8())?;
    let ix = run_row(r, &mut *input.cx, &mut *input.st, input.run_cells, &mut *input.row)?;
    let from = input.run.count;
    input.run.literal(ix, "\u{2028}");
    hold_white_space(r, input, from)
}

/// Holds the element of white space (`text:s`, `text:tab` or `text:line-break`) over its characters, which begin at `from`, when it says more than the characters do: an attribute but the count of a
/// `text:s`, or a child.
fn hold_white_space(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, from: usize) -> Result<(), OdgError> {
    let said = |a: &Attr<'_>| a.ns == Ns::Text && a.local == "c";
    if input.child.elements().next().is_none() && input.names.attrs(input.child).iter().all(said) {
        return Ok(());
    }
    r.keep("text_element");
    r.take_items(cost::TEXT_RUN)?;
    let element = Some(whole(r, &*input.names, input.child)?);
    let opened = input.run.opened;
    input.run.opened = opened.saturating_add(1);
    input.run.spans.push(SpanOdf { style: None, name: None, from, to: input.run.count, row: None, span: false, element, opened });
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
    let element = Some(if input.child.elements().next().is_some() {
        // The other children a field holds stand among its characters: with them, the element is held as it is.
        whole(r, &*input.names, input.child)?
    } else {
        shell(r, &*input.names, input.child, None)?
    });
    input.run.spans.push(SpanOdf { style: None, name: None, from, to: input.run.count, row: None, span: false, element, opened });
    if from == input.run.count {
        input.run.ends.empty(from);
    }
    Ok(())
}

/// A mark that is held whole where it stands, a zero-width part of the text.
pub(super) fn mark(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    r.keep("text_mark");
    // The mark is held whole where it stands, a zero-width part of the text (`TextPart::OdfRaw`), charged before it is made.
    r.take_items(element_cost(input.child).saturating_add(1))?;
    input.run.ends.mark(input.run.count);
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
    input.run.ends.mark(input.run.count);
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
    let before =
        Before { pieces: input.run.pieces.len(), spans: input.run.spans.len(), fields: input.st.fields.len(), ends: input.run.ends.so_far() };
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
    let element = Some(wrapper(r, input, from, &before)?);
    if from == input.run.count {
        input.run.ends.empty(from);
    }
    input.run.spans.push(SpanOdf { style: None, name: None, from, to: input.run.count, row: None, span: false, element, opened });
    Ok(())
}

/// The element of one read round the characters from `from`. Characters do not say whether a zero-width thing at its first or its last place stood inside it, so the element holds how many did
/// ([`super::ends::Ends::counts`]). One with no character that holds such a thing has no width itself: it is held whole, and what was read inside it goes from the paragraph.
fn wrapper(r: &mut Reader, input: &mut ElementIn<'_, '_, '_, '_>, from: usize, before: &Before) -> Result<Arc<RawElement>, OdgError> {
    let to = input.run.count;
    // (A field with no text has a row of the sheet, which the element held whole would leave with nothing that names it.)
    if from == to && input.run.ends.so_far() != before.ends && input.st.fields.len() == before.fields {
        input.run.pieces.truncate(before.pieces);
        input.run.spans.truncate(before.spans);
        input.run.ends.cut_back(before.ends, before.spans);
        r.take_items(element_cost(input.child))?;
        let mut made = raw_element_in(r, &*input.names, input.child)?;
        // It shows no character: what text it holds itself is white space that collapses to nothing.
        made.children.retain(|node| !matches!(node, RawNode::Text(_)));
        return Ok(Arc::new(made));
    }
    let mut made = shell(r, &*input.names, input.child, None)?;
    if from < to {
        if let Some(counts) = input.run.ends.counts(before.ends, from, to) {
            r.take_items(READ_HERE.saturating_mul(counts.len()))?;
            Arc::make_mut(&mut made).children = counts;
        }
        // The span made of this element is the next one pushed.
        if input.run.trailing.is_some() {
            input.run.ends.may_end_sooner(input.run.spans.len(), before.ends, from);
        }
    }
    Ok(made)
}

/// **The spans end where the characters do**, once the white space at the paragraph's end has gone: a span, or a hyperlink, that closes after it would end one character past
/// the text. The writer finds the file's paragraph by the stamp of its characters and where its runs lie, and passes by one whose runs end past the characters, so a paragraph
/// whose last run ends in a space would be written with none of its hyperlinks. An element that now ends sooner says what stands at the last place it has.
pub(super) fn end_with_the_characters(r: &mut Reader, run: &mut Run) -> Result<(), OdgError> {
    let end = run.count;
    for late in run.ends.take_late() {
        let Some(span) = run.spans.get_mut(late.span).filter(|span| span.to > end && late.from < end) else { continue };
        let counts = run.ends.counts_until(late.before, late.upto, late.from, end).unwrap_or_default();
        r.take_items(READ_HERE.saturating_mul(counts.len()))?;
        if let Some(element) = span.element.as_mut() {
            Arc::make_mut(element).children = counts;
        }
    }
    for span in &mut run.spans {
        span.from = span.from.min(end);
        span.to = span.to.min(end);
    }
    Ok(())
}

/// Whether an element a paragraph holds whole has the frame of an object among its descendants: looked for down its tree, each element in its own namespace scope, no deeper than
/// [`MOST_SPAN_DEPTH`] below the paragraph's spans (the tree's own depth cap is the bound, and this keeps the recursion to it). The tree is the reader's, charged when it was held.
fn holds_object_inside<'t>(names: &mut Names<'t>, el: &'t El, depth: usize) -> bool {
    if depth >= MOST_SPAN_DEPTH {
        return false;
    }
    el.elements().any(|child| {
        let mark = names.enter(child);
        let found = frame_holds_object(names, child) || holds_object_inside(names, child, depth + 1);
        names.leave(mark);
        found
    })
}
