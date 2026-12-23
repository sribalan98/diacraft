//! A shape's text.
//!
//! * **Paragraphs and runs**: each distinct set of what a paragraph's chain resolves is one `Paragraph` row, and each distinct set of what a
//!   run's chain resolves one `Character` row, numbered from 0 in order of first use. A span's chain is flattened with the enclosing ones into one
//!   layer, so a span nested deep costs what one alone does. The `pp` and `cp` markers open each paragraph and run whose row differs from the one
//!   before, `cp` before `pp` where both open one place.
//! * **White space** collapses as LibreOffice reads it: a run of spaces alone at a paragraph's end is a space of the text, and a run that holds
//!   a tab, a line feed or a carriage return there goes. **Lists** make bulleted paragraphs; a numbered level gives no cell and is kept.
//!   **Fields** are `Field` rows with the shown text as the cached value; any other field reads as its shown text and is kept.
//! * Tab stops of a paragraph's own style are kept and not modelled: the shape's tab stops are its `Tabs` row 0 (`props.rs`).
pub(crate) mod last_break;
mod numbering;
mod row_of;
mod run;

use std::rc::Rc;

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, OdfListLevel, RawElement, Text, TextPart};

use super::shapes::Cx;
use crate::error::OdgError;
use crate::read::styling::props::Serves;
use crate::read::styling::styles::Resolved;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};
use numbering::Numbering;
use row_of::RowOf;
pub(crate) use run::MOST_SPACES;
use run::{Para, Piece, State, list, paragraph};

/// The text of a shape and the rows it needs.
#[derive(Default)]
pub(crate) struct TextOut<'t> {
    pub text: Option<Text>,
    /// The cells of each `Paragraph` row, by `IX`.
    pub paragraphs: Vec<Vec<(&'static str, Cell)>>,
    /// The cells of each `Character` row, by `IX`.
    pub characters: Vec<Vec<(&'static str, Cell)>>,
    /// The `Field` rows, by `IX`: each value cell.
    pub fields: Vec<Cell>,
    /// Whether the text holds the frame of an object: as a child of the text box or in a paragraph. The model keeps nothing of such a frame, so the caller marks the
    /// shape.
    pub holds_object: bool,
    /// What each paragraph of the file named, in the file's order: its style's name, where each span begins and ends, and a stamp of its characters. The
    /// text's `OdfText` is made of it once the rows are in the shape's sheet.
    pub odf: Vec<ParaOdf>,
    /// The children of the container that hold no paragraph of the text, in order, each with how many paragraphs stood before it. None for a text with no characters.
    pub others: Vec<(u32, &'t El)>,
}

/// What a `text:span` named, or another element of the paragraph's text, and where it lay in its paragraph's characters.
pub(crate) struct SpanOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    pub from: usize,
    pub to: usize,
    /// The `Character` row of the span's own text, when it has any.
    pub row: Option<u32>,
    /// Whether it is a `text:span` (its style is held with it), and not a hyperlink, a field or another element.
    pub span: bool,
    /// Its element, when it is not a `text:span` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// Where it was opened among the elements of its paragraph: of two runs over the same characters the one opened first is the outer.
    pub opened: usize,
}

/// What a paragraph named: see [`TextOut::odf`].
pub(crate) struct ParaOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    /// The `Paragraph` row.
    pub row: u32,
    /// The `Character` row of the paragraph's own text, the characters no span holds (they read through the paragraph's style, text properties included), when it has any.
    pub own_row: Option<u32>,
    /// A stamp of the paragraph's characters and where its spans lie, as read.
    pub characters: diacraft_doc::Stamp,
    pub spans: Vec<SpanOdf>,
    /// Its element, when it is not a `text:p` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// The lists it is in, each held by the paragraph that opens it.
    pub levels: Vec<OdfListLevel>,
}

/// Reads the text children of `container` (a shape, or a frame's `draw:text-box`): its `text:p`, `text:h` and `text:list`. Its other
/// children are given back, each with the paragraphs before it. The shape's text chain is `shape_layers`, and `size` its text's size.
pub(crate) fn read<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    container: &'t El,
    shape_layers: &[(Rc<Resolved>, Serves)],
    size: f64,
) -> Result<TextOut<'t>, OdgError> {
    let mut others: Vec<(u32, &'t El)> = Vec::new();
    let found = cx.set.found_so_far();
    let mut st = State {
        shape_layers,
        size,
        paragraphs: Numbering::default(),
        characters: Numbering::default(),
        fields: Vec::new(),
        paras: Vec::new(),
        base: None,
        holds_object: false,
        levels: Vec::new(),
    };
    for child in container.elements() {
        let mark = names.enter(child);
        st.holds_object |= super::shapes::frame_holds_object(names, child);
        let before = st.paras.len();
        match names.element(child) {
            (Ns::Text, "p" | "h") => {
                r.saw_element();
                paragraph(r, names, cx, child, &mut st, None)?;
            }
            (Ns::Text, "list") => {
                r.saw_element();
                list(r, names, cx, child, &mut st, None, 1)?;
            }
            _ => {}
        }
        names.leave(mark);
        if st.paras.len() == before {
            r.take_items(1)?;
            others.push((u32::try_from(before).unwrap_or(u32::MAX), child));
        }
    }
    let out = finish(r, st, others)?;
    if out.text.is_none() {
        // An empty text is held as the markup it is (`frame_shows::beside_text`), and what it names is held with it.
        cx.set.let_go(found);
    }
    Ok(out)
}

/// Whether `el` is a text child of a shape (what [`read`] reads).
pub(crate) fn is_text<'t>(names: &Names<'t>, el: &'t El) -> bool {
    matches!(names.element(el), (Ns::Text, "p" | "h" | "list"))
}

/// The text and rows of everything read.
fn finish<'t>(r: &mut Reader, st: State<'_>, others: Vec<(u32, &'t El)>) -> Result<TextOut<'t>, OdgError> {
    let State { paragraphs, characters, fields, paras, holds_object, .. } = st;
    // A paragraph that holds nothing but marks is as empty as one that holds nothing: the marks are not held when the text is empty. (A drawing object a paragraph holds alone is no
    // exception: the shape keeps the empty text's paragraph whole, the object in it, as its own markup, `frame_shows::beside_text`.)
    if no_text(&paras) {
        return Ok(TextOut { holds_object, ..TextOut::default() });
    }
    // Each run of characters becomes one part, its buffer let go: the pieces are moved in and dropped as they go, so the text is held at most twice while it is put
    // together.
    let (parts, odf) = build_parts(&paragraphs, &characters, paras);
    // Each part its place in the list and, for a run of characters, its string ([`super::text::cost::TEXT_PART`]); the characters were charged as they were read.
    charge(r, &parts)?;
    Ok(TextOut {
        text: Some(Text { parts, ..Default::default() }),
        paragraphs: paragraphs.rows,
        characters: characters.rows,
        fields,
        holds_object,
        odf,
        others,
    })
}

/// Whether every paragraph holds nothing but marks, and there is at most one: the text is empty.
fn no_text(paras: &[Para]) -> bool {
    paras.iter().all(|p| p.pieces.iter().all(|piece| matches!(piece, Piece::Raw(_)))) && paras.len() <= 1
}

/// The text's parts from its paragraphs, and what each paragraph named, in the file's order.
fn build_parts(paragraphs: &Numbering, characters: &Numbering, paras: Vec<Para>) -> (Vec<TextPart>, Vec<ParaOdf>) {
    let first_empty = |n: &Numbering| n.rows.first().is_none_or(Vec::is_empty);
    let mut prev_pp: Option<u32> = first_empty(paragraphs).then_some(0);
    let mut prev_cp: Option<u32> = first_empty(characters).then_some(0);
    let mut chars = String::new();
    let mut parts: Vec<TextPart> = Vec::new();
    let flush = |chars: &mut String, parts: &mut Vec<TextPart>| {
        if !chars.is_empty() {
            parts.push(TextPart::Chars(std::sync::Arc::from(std::mem::take(chars))));
        }
    };
    let mut odf: Vec<ParaOdf> = Vec::with_capacity(paras.len());
    for (i, para) in paras.into_iter().enumerate() {
        odf.push(para.odf);
        if i > 0 {
            chars.push('\n');
        }
        let first_row = para.pieces.iter().find_map(|p| match p {
            Piece::Chars { row, .. } | Piece::Field { row, .. } => Some(*row),
            Piece::Raw(_) => None,
        });
        let opens_cp = first_row.filter(|row| prev_cp != Some(*row));
        let opens_pp = (prev_pp != Some(para.row)).then_some(para.row);
        if opens_cp.is_some() || opens_pp.is_some() {
            flush(&mut chars, &mut parts);
        }
        if let Some(row) = opens_cp {
            parts.push(TextPart::Cp(row));
            prev_cp = Some(row);
        }
        if let Some(row) = opens_pp {
            parts.push(TextPart::Pp(row));
            prev_pp = Some(row);
        }
        for piece in para.pieces {
            // A zero-width mark: the run in force is not changed, and the characters before it are a part of their own.
            if let Piece::Raw(node) = piece {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::OdfRaw(Box::new(node)));
                continue;
            }
            let row = match &piece {
                Piece::Chars { row, .. } | Piece::Field { row, .. } => *row,
                Piece::Raw(_) => continue,
            };
            if prev_cp != Some(row) {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::Cp(row));
                prev_cp = Some(row);
            }
            match piece {
                Piece::Chars { text, .. } if chars.is_empty() => chars = text,
                Piece::Chars { text, .. } => chars.push_str(&text),
                Piece::Field { ix, shown, .. } => {
                    flush(&mut chars, &mut parts);
                    parts.push(TextPart::Fld { ix, text: std::sync::Arc::from(shown) });
                }
                Piece::Raw(_) => {}
            }
        }
    }
    flush(&mut chars, &mut parts);
    (parts, odf)
}

/// Charges each part of the text ([`cost::TEXT_PART`]) before it is put in the model.
fn charge(r: &mut Reader, parts: &[TextPart]) -> Result<(), OdgError> {
    r.take_items(parts.len().saturating_mul(cost::TEXT_PART))
}
