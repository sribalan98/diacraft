//! What stands beside the paragraphs of a shape's text in the element that holds it, as the model path writes it back: the attributes of a frame's `draw:text-box`, and the children among the
//! paragraphs (`docs/diacraft-format.md` 3.15).

use std::collections::VecDeque;
use std::sync::Arc;

use diacraft_doc::{Kept, RawElement, RawNode, Shape, TextPart};

use crate::write::elements::picture_words;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{DRAW_URI, ScanPage, TEXT_URI};
use crate::write::model;

use super::{Editor, KeptMarkup, Kind, MOST_KEPT_PER_SHAPE, NewShape, WORDS_KEPT_BIG, WriteError, local_of, refuse};

/// The name the attributes of a text box are written under to be made: the prefix `xml` needs no declaration, so what the markup made declares is what the attributes need.
const BOX_NAME: &str = "xml:text-box";

/// What a new shape writes beside the paragraphs of its text, made with its kept markup ([`Editor::kept_markup`]).
#[derive(Debug, Default)]
pub(in crate::write) struct BesideText {
    /// The attributes of the `draw:text-box` of a frame, as text, after the declarations they need.
    attrs: String,
    /// The children that stood among the paragraphs, as text, each with the number of paragraphs of the file's text that stood before it.
    among: VecDeque<(u32, String)>,
    /// The `draw:text-box` of a frame whose text has no characters, kept whole: it is written in place of one with an empty paragraph.
    whole: Option<String>,
}

impl BesideText {
    /// Takes the next child that stood before the paragraph `at` of the file's text, `None` when the one next in order stood after it. With no paragraph (after the last), any that is left.
    pub(in crate::write) fn next_before(&mut self, at: Option<usize>) -> Option<String> {
        let (after, _) = self.among.front()?;
        if at.is_some_and(|at| *after as usize > at) {
            return None;
        }
        self.among.pop_front().map(|(_, text)| text)
    }

    /// Whether no child is left to write.
    pub(super) fn is_written(&self) -> bool {
        self.among.is_empty()
    }

    /// The paragraphs `xml`, each a `text:p` written as plain characters (so a tag in it is a paragraph's own), with the children that are left at their places among them.
    pub(super) fn put_among(&mut self, xml: &str, text: &str) -> String {
        let (empty, close) = (format!("<{text}:p/>"), format!("</{text}:p>"));
        let mut out = String::with_capacity(xml.len());
        let (mut rest, mut at) = (xml, 0usize);
        while !rest.is_empty() {
            while let Some(child) = self.next_before(Some(at)) {
                out.push_str(&child);
            }
            let end = if rest.starts_with(&empty) { empty.len() } else { rest.find(&close).map_or(rest.len(), |from| from + close.len()) };
            let (paragraph, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
            out.push_str(paragraph);
            (rest, at) = (after, at.saturating_add(1));
        }
        while let Some(child) = self.next_before(None) {
            out.push_str(&child);
        }
        out
    }

    /// The `draw:text-box` of a frame round `paragraphs`, and whether they are the ones written: a box kept whole holds its own.
    pub(in crate::write) fn text_box(&mut self, draw: &str, paragraphs: &str) -> (String, bool) {
        match self.whole.take() {
            Some(whole) => (whole, false),
            None => (format!("<{draw}:text-box{}>{paragraphs}</{draw}:text-box>", self.attrs), true),
        }
    }
}

impl Editor<'_, '_> {
    /// The text of a new shape from the model (the model path only: a save into a file writes a new shape's text as plain characters and carries the rest), for a shape that has text
    /// in its element: a 2-D shape, a line, a connector or a picture.
    pub(super) fn rich_text_of(
        &mut self,
        n: &NewShape,
        kind: Kind,
        page: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
        fitted: bool,
    ) -> Result<Option<model::text_model::Rich>, WriteError> {
        let written = matches!(kind, Kind::Custom | Kind::Line | Kind::Connector | Kind::Plain | Kind::Poly) || in_a_picture(n, kind);
        if !self.work.model_path || !written {
            return Ok(None);
        }
        // (A hidden text is written as none, with what stands beside it: `Self::paragraphs_text`.)
        let beside = self.hides_text(n).then(|| std::mem::take(&mut self.kept.beside));
        let rich = self.rich_text(&n.shape, page, pfx, page_at, fitted.then_some(&n.at));
        self.kept.beside = beside.unwrap_or_else(|| std::mem::take(&mut self.kept.beside));
        rich
    }
}

/// Whether the new shape `n` is a picture whose `draw:image` takes its text.
fn in_a_picture(n: &NewShape, kind: Kind) -> bool {
    kind == Kind::Picture && picture_words::in_image(&n.shape)
}

/// What the text of `shape` keeps of the element that held it.
pub(super) fn kept_of(shape: &Shape) -> Option<&Kept> {
    Some(&shape.text.as_deref()?.ext.get()?.odf.kept)
}

/// Whether the text of `shape` holds anything the writer writes in a paragraph: characters, a field or a mark. The shape's element then holds that text, and not the empty one it was read with.
pub(super) fn holds_words(shape: &Shape) -> bool {
    shape.text.as_deref().is_some_and(|text| {
        text.parts.iter().any(|part| match part {
            TextPart::Chars(chars) => !chars.is_empty(),
            TextPart::Fld { .. } | TextPart::OdfRaw(_) => true,
            _ => false,
        })
    })
}

/// What the text of the new shape `n` keeps beside its paragraphs, put in `out`: **the attributes of its text box** on the box of a frame, and **the children among its paragraphs** as text, for the
/// writer of the paragraphs to put at their places. A shape written as a custom shape has no text box, and takes no child the standard gives it none of: both are carried in DiaCraft's data
/// (`super::place_in_custom`). What a shape of another kind keeps, and markup of a namespace that is not known, is counted for the note.
pub(super) fn put(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    let Some(kept) = kept_of(&n.shape).filter(|kept| !kept.raw.is_empty() || !kept.kept.is_empty()) else { return Ok(()) };
    ed.work.charge_steps(kept.raw.len().saturating_add(kept.kept.len()).saturating_add(1))?;
    if matches!(kind, Kind::Group | Kind::Picture | Kind::Object) && !in_a_picture(n, kind) {
        out.left_attrs = out.left_attrs.saturating_add(kept.raw.len());
        out.left_elements = out.left_elements.saturating_add(kept.kept.len());
        return Ok(());
    }
    if model::head_total(BOX_NAME, kept.raw.iter(), MOST_KEPT_PER_SHAPE).is_none()
        || !model::bounded(kept.kept.iter().map(|placed| &placed.node), MOST_KEPT_PER_SHAPE)
    {
        return refuse(WORDS_KEPT_BIG);
    }
    if !kept.raw.is_empty() {
        let name = if kind == Kind::Custom { format!("{}:text-box", pfx.draw) } else { BOX_NAME.to_owned() };
        let text_box = RawElement { name: Arc::from(name), attrs: kept.raw.clone(), children: Vec::new() };
        put_box(ed, &text_box, (kind, frame), (page, pfx), out)?;
    }
    for placed in kept.kept.iter() {
        put_child(ed, (&placed.node, placed.after), kind, (page, pfx), out)?;
    }
    Ok(())
}

/// The attributes of the text box `el`, which holds nothing else.
fn put_box(
    ed: &mut Editor<'_, '_>,
    el: &RawElement,
    (kind, frame): (Kind, bool),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    match ed.kept_element_declaring(el, page, pfx)? {
        Some((text, uri, declared)) if kind == Kind::Custom => {
            super::place_in_custom(kind, out, (el, 0), (&text, uri.as_deref(), &declared));
        }
        Some((text, _, _)) if frame && kind != Kind::Picture => {
            let attrs = text.strip_prefix('<').and_then(|t| t.strip_prefix(BOX_NAME)).and_then(|t| t.strip_suffix("/>"));
            out.beside.attrs = attrs.ok_or(WriteError::Mismatch("the attributes of a text box that were not written as made"))?.to_owned();
        }
        _ => out.left_attrs = out.left_attrs.saturating_add(el.attrs.len()),
    }
    Ok(())
}

/// One child among the paragraphs, after as many as `after` says.
fn put_child(
    ed: &mut Editor<'_, '_>,
    (node, after): (&RawNode, u32),
    kind: Kind,
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    let el = match node {
        RawNode::Element(el) => el,
        RawNode::Text(text) if text.trim().is_empty() => return Ok(()),
        _ => {
            out.left_elements = out.left_elements.saturating_add(1);
            return Ok(());
        }
    };
    let Some((text, uri, declared)) = ed.kept_element_declaring(el, page, pfx)? else {
        out.left_elements = out.left_elements.saturating_add(1);
        return Ok(());
    };
    // (A word of the standard's a custom shape takes is one of its paragraphs' neighbours here, and not of its own words before them.)
    if super::custom_takes_words(uri.as_deref(), local_of(&el.name))
        || !super::place_in_custom(kind, out, (el, after), (&text, uri.as_deref(), &declared))
    {
        out.beside.among.push_back((after, text));
    }
    Ok(())
}

/// **What the shape kept of a text with no characters**, `el`, the namespace of its name `uri` and its markup `text`: gives whether it is taken care of here.
///
/// The `draw:text-box` of a frame is kept whole: it is the frame's box again while the text has no characters. **Once the shape holds words, they stand in place of the empty text**: the attributes
/// of the box and its children that are no paragraphs stay round and beside them, and an empty paragraph is written no more, which would be read as a paragraph more of the text. One that held an
/// element (a bookmark) is counted for the note.
pub(super) fn put_empty_text(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    (el, uri, text): (&RawElement, Option<&str>, &str),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<bool, WriteError> {
    let words = holds_words(&n.shape);
    let local = local_of(&el.name);
    if uri == Some(DRAW_URI) && local == "text-box" && frame && kind == Kind::Plain && out.beside.whole.is_none() {
        if !words {
            out.beside.whole = Some(text.to_owned());
            return Ok(true);
        }
        if !el.attrs.is_empty() {
            ed.work.charge_copy(model::element_total(el, MOST_KEPT_PER_SHAPE).unwrap_or(MOST_KEPT_PER_SHAPE), ed.limits)?;
            let text_box = RawElement { name: Arc::from(BOX_NAME), attrs: el.attrs.clone(), children: Vec::new() };
            put_box(ed, &text_box, (kind, frame), (page, pfx), out)?;
        }
        ed.work.charge_steps(el.children.len())?;
        // The children before the box's first paragraph stay before the words, and any other after them.
        let mut after = 0u32;
        for child in &el.children {
            if let RawNode::Element(inner) = child
                && is_paragraph(ed.name_uri(inner, page, pfx).as_deref(), local_of(&inner.name))
            {
                after = u32::MAX;
                leave_empty(inner, out);
                continue;
            }
            put_child(ed, (child, after), kind, (page, pfx), out)?;
        }
        return Ok(true);
    }
    if words && is_paragraph(uri, local) && !holds_characters(el) {
        leave_empty(el, out);
        return Ok(true);
    }
    Ok(false)
}

/// Whether anything in `el` is a character a reader shows: the words of an object that a stand-in is written for are kept as elements too, and stay. (The walk goes over what the markup was made of,
/// which was charged and bounded, with a stack of its own.)
fn holds_characters(el: &RawElement) -> bool {
    let mut stack: Vec<&RawElement> = vec![el];
    while let Some(here) = stack.pop() {
        for child in &here.children {
            match child {
                RawNode::Element(inner) => stack.push(inner),
                RawNode::Text(text) if !text.trim().is_empty() => return true,
                _ => {}
            }
        }
    }
    false
}

/// Whether an element is one an empty text of the file was made of.
fn is_paragraph(uri: Option<&str>, local: &str) -> bool {
    uri == Some(TEXT_URI) && matches!(local, "p" | "h" | "list")
}

/// Counts an empty paragraph that words stand in place of, when it held an element.
fn leave_empty(el: &RawElement, out: &mut KeptMarkup) {
    let holds = el.children.iter().any(|child| matches!(child, RawNode::Element(_)));
    out.left_elements = out.left_elements.saturating_add(usize::from(holds));
}
