//! A shape's text written from the model: every paragraph, run, list, heading
//! and field a new shape holds is written as the markup an `.odg` has for it, and where the file can say all of the text, DiaCraft's extension
//! carries none of it.
//!
//! Paragraphs are `text:p` or `text:h`, runs `text:span` of an automatic text style, white space as R24 has it (`Spaces`). Held names, values, lists
//! and elements are written as they were while the stamps of the characters ([`characters_stamp`]) and of their row hold, and from the cells (a new
//! name) when not. `PAGENUMBER()`, `PAGECOUNT()`, `FILENAME()` and `NOW()` are their `text:` fields; any other field is its shown text
//! ([`SaveNote::FieldAsText`]). What the file cannot say (a carriage return, a tab stop marker, a cell no attribute holds, a formula, a row no held
//! stamp confirms) makes [`Rich::native`] false, and the text is carried. Each paragraph, run, list level and field is charged before it is made; a
//! list is at most [`MAX_LIST_LEVELS`] deep.

mod held_style;
mod list_style;
mod named_style;
mod paragraph;
mod paragraph_content;
mod remainder;
mod rich_text;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_sort::SharedSort as _;

use diacraft_doc::{
    Document, HeldStyleValue, MAX_LIST_LEVELS, OdfListLevel, OdfParagraph, OdfRun, OdfText, RawAttrs, RawElement, Row, Shape, Sheet, TextGroup,
};

use super::super::elements::frame::Editor;
use super::super::markup::emit::Pfx;
use super::super::markup::lengths::length_text;
use super::super::markup::scan::{Fam, ScanPage, Scopes, TEXT_URI};
use super::super::paragraphs::runs::Props;
use super::super::styling::stylemap::{Op, Val};
use super::super::styling::styles::Written;
use super::super::{SaveNote, WriteError, WriteWork};
use super::runs_model::{ModelPara, ModelRows, characters_stamp, model_paragraphs};
use crate::read::values::names::Ns;
use crate::read::values::units::date_time;

/// How many held paragraphs after the last matched one a paragraph of the model is looked for among: a paragraph typed or taken out between two the file had moves the match by one.
const LOOKAHEAD: usize = 4;

/// The words of a refusal of a list nested deeper than the files DiaCraft reads.
const WORDS_LIST_DEPTH: &str = "a list nested deeper than the files DiaCraft reads allow (each level of a list is two levels of the part's markup)";

/// The words of a refusal of a text with more list levels than the model holds at most.
const WORDS_LIST_LEVELS: &str = "a paragraph in more lists than a drawing holds (256)";

/// The levels of markup a list level takes (the list and its item).
const MARKUP_PER_LEVEL: usize = 2;

/// The most entries the font table of a document holds (`diacraft_doc::MAX_STYLES` is the nearest cap the model checks; a table past it is read as far as it goes).
const MOST_FACES: usize = 1 << 17;

/// The most runs a held paragraph may have to be matched with a paragraph of the model (a paragraph past it is written from the cells, and its elements are said).
const MOST_HELD_RUNS: usize = 1 << 20;

/// The start of a date that is a time of day alone: the day the serial 0 is.
const SERIAL_ZERO_DAY: &str = "1899-12-30T";

/// What the model path wrote of one shape's text.
#[derive(Debug)]
pub(crate) struct Rich {
    /// The paragraphs and lists, as markup, to go in the shape's element.
    pub xml: String,
    /// What each paragraph reads as, by its place among the shape's paragraphs: what the check of the bytes made looks for. A paragraph that holds an element the check does not map (a link) is not in it.
    pub read: Vec<(usize, String)>,
    /// The plain characters the file reads as, the paragraphs joined by U+000A.
    pub plain: String,
    /// The file says all of the text: DiaCraft's extension carries none of it, and none of its rows.
    pub native: bool,
}

/// The document's colour and font tables, indexed once for a save: a colour's `#rrggbb` by its index, a face's name by the number its table gives it. The rows of every shape's text are
/// read through them, so a lookup is one probe and no scan of the document's lists (the security scan's third finding).
#[derive(Debug, Default)]
pub(crate) struct Tables {
    palette: HashMap<i64, String>,
    fonts: HashMap<i64, String>,
}

/// How the lists round a paragraph are written.
struct Want {
    list: Option<Tags>,
    item: Option<Tags>,
}

/// The start and end tags of an element.
#[derive(Clone)]
struct Tags {
    open: String,
    close: String,
}

/// One level of the lists open.
struct Level {
    close_list: String,
    /// The end tag of the item open at this level.
    close_item: Option<String>,
}

/// An element round a stretch of a paragraph's characters, opened where the stretch starts and closed where it ends.
struct Cover {
    from: usize,
    to: usize,
    tags: Tags,
    /// The content of the element is plain text the reader takes as it stands (a field's).
    raw: bool,
    /// The element is one the file held (a link, a span with an attribute), and not a run the model's own rows say: when it crosses another it is not written.
    held: bool,
}

/// A field element of a paragraph: where its characters are and its tags.
struct FieldAt {
    at: usize,
    len: usize,
    bytes: (usize, usize),
    tags: Tags,
}

/// What a model paragraph has of the held paragraph it is the file's, when it is.
struct Held<'h> {
    para: &'h OdfParagraph,
    /// The stamp of the row of the model's paragraph is the one the file's was: the held names, lists and values rest on the row.
    row_holds: bool,
}

/// One paragraph's markup, with whether the check of the bytes made can read it back.
struct Written1 {
    xml: String,
    checked: bool,
}

/// What the paragraphs of a text found, together: whether the file can say all of it, the rows used, and the fields written as text.
struct Facts {
    native: bool,
    used_para: HashSet<u32>,
    used_char: HashSet<u32>,
    used_field: HashSet<u32>,
    as_text: usize,
    /// The held elements left out because they cross another element of their paragraph (a file's own markup nests, the model's runs need not).
    crossing: usize,
}

/// An attribute of a kept style's properties element that is in a namespace of its own (a producer's extension, such as `loext:` or `officeooo:`) or in none: it is written as the file had it,
/// on the properties element it was read from, with the declaration of its prefix on that element. `prefix` is the one the file wrote it with (`""` for no namespace).
#[derive(Clone, Debug)]
struct Foreign {
    prefix: String,
    uri: String,
    local: String,
    value: String,
}

/// What a kept text or paragraph style holds of its properties elements that no cell reads ([`Editor::text_remainder`]): the attributes of the element the style is written with, the ones
/// of a paragraph style's text properties (an element of their own), each in the namespaces the writer writes with a prefix of its own and in the namespaces it does not.
#[derive(Debug, Default)]
struct Remainder {
    same: Vec<(Ns, String, String)>,
    other: Vec<(Ns, String, String)>,
    same_foreign: Vec<Foreign>,
    other_foreign: Vec<Foreign>,
}

/// What the writer of one paragraph is given.
struct Ctx<'a, 'p> {
    para: &'a ModelPara<'p>,
    held: Option<&'a Held<'a>>,
    pp: Option<&'a Arc<Props>>,
    pp_row: Option<&'a Row>,
    page: &'a ScanPage,
    pfx: &'a Pfx,
    text_prefix: &'a str,
    /// How many lists the paragraph is in, as they are written.
    list_depth: usize,
}

/// The element a field of the model is written as, and whether the file says the whole row.
#[derive(Debug, PartialEq, Eq)]
struct FieldKind {
    /// The local name of the element: `page-number`, `page-count`, `file-name`, `date` or `time`.
    local: &'static str,
    /// The element reads back as the whole row: only its `Value`, from the text it shows or from its date attribute. DiaCraft's extension carries rows with more, such as a `Type` or a `Format`.
    whole: bool,
}

/// The runs of a paragraph the file held, by the characters each covers.
type RunsByRange<'a> = HashMap<(usize, usize), &'a OdfRun>;

impl Remainder {
    /// Whether the style holds nothing no cell reads that can be written.
    fn is_empty(&self) -> bool {
        self.same.is_empty() && self.other.is_empty() && self.same_foreign.is_empty() && self.other_foreign.is_empty()
    }
}

impl Editor<'_, '_> {
    /// The text of `shape` written from the model, or `None` for a shape with no text (an empty one, as the file holds none: the plain path writes its one empty paragraph). `page_at` is the page's
    /// place in the model, for the notes.
    pub(crate) fn rich_text(
        &mut self,
        shape: &Shape,
        page: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
        fitted: Option<&diacraft_doc::ShapeRef>,
    ) -> Result<Option<Rich>, WriteError> {
        if shape.text.is_none() {
            return Ok(None);
        }
        self.build_tables()?;
        let tables = self.texts.tables.take().unwrap_or_default();
        let result = self.rich_text_with(shape, page, pfx, page_at, &tables, fitted);
        self.texts.tables = Some(tables);
        result
    }

    /// The colour and font tables of the document, indexed once for the save.
    fn build_tables(&mut self) -> Result<(), WriteError> {
        if self.texts.tables.is_some() {
            return Ok(());
        }
        let doc = self.doc;
        self.work.charge_steps(doc.colors.len().saturating_add(doc.fonts.len()).saturating_add(24))?;
        let mut tables = Tables::default();
        let hex = |index: i64| doc.color(index).map(|c| format!("#{}", c.hex().to_ascii_lowercase()));
        for index in 0..24i64 {
            if let Some(colour) = hex(index) {
                tables.palette.insert(index, colour);
            }
        }
        // The table's own entries (at most 4,096): the first of an index is the one the model finds.
        for entry in doc.colors.iter() {
            let index = i64::from(entry.ix);
            if !tables.palette.contains_key(&index)
                && let Some(colour) = hex(index)
            {
                tables.palette.insert(index, colour);
            }
        }
        for face in doc.fonts.iter().take(MOST_FACES) {
            if let Some(id) = face.raw.get("ID").and_then(|t| t.parse::<i64>().ok()) {
                tables.fonts.entry(id).or_insert_with(|| face.name_u.to_string());
            }
        }
        self.texts.tables = Some(tables);
        Ok(())
    }

    /// What row 0 of the sheet's `Character` (or, for `paragraph`, `Paragraph`) section comes to, as a run's style says it: `None` for a row the sheet lacks or one with no
    /// cell a file can say. Its rows are charged as the row is made.
    pub(in crate::write) fn first_row_props(&mut self, sheet: &Sheet, paragraph: bool) -> Result<Option<Arc<Props>>, WriteError> {
        self.build_tables()?;
        let tables = self.texts.tables.take().unwrap_or_default();
        let palette = |index: i64| tables.palette.get(&index).cloned();
        let fonts = |place: i64| tables.fonts.get(&place).cloned();
        let mut steps = 0u64;
        let props = ModelRows::of(sheet, paragraph, &palette, &fonts, &mut steps).props(0).map(|(props, _)| props);
        self.texts.tables = Some(tables);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(props)
    }

    fn rich_text_with(
        &mut self,
        shape: &Shape,
        page: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
        tables: &Tables,
        fitted: Option<&diacraft_doc::ShapeRef>,
    ) -> Result<Option<Rich>, WriteError> {
        let Some(text) = shape.text.as_ref() else { return Ok(None) };
        let palette = |index: i64| tables.palette.get(&index).cloned();
        let fonts = |place: i64| tables.fonts.get(&place).cloned();
        let mut steps = 0u64;
        let model = model_paragraphs(text, &mut steps).map_err(WriteError::Unsupported)?;
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        if rich_text::has_only_empty_paragraph(&model) {
            return Ok(None);
        }
        let sheet: &Sheet = &shape.sheet;
        let mut steps = 0u64;
        let mut para_rows = ModelRows::of(sheet, true, &palette, &fonts, &mut steps);
        let mut char_rows = ModelRows::of(sheet, false, &palette, &fonts, &mut steps);
        if let Some(shape_ref) = fitted {
            let at = diacraft_doc::SheetRef::Shape(shape_ref.clone());
            for para in &model.paras {
                self.work.charge_steps(para.stretches.len())?;
                for run in &para.stretches {
                    char_rows
                        .supply_run_size(run.row, || inherited_run_size(&self.resolver, &at, run.row))
                        .map_err(|_| WriteError::Limit { what: "cells in a fitted text run", max: diacraft_doc::MAX_CELLS_PER_CONTAINER as u64 })?;
                }
            }
        }
        let field_rows = rich_text::field_rows(sheet, &mut steps, self.work)?;
        let held: Option<&OdfText> = text.ext.get().map(|e| &e.odf);
        let (matched, mut facts) = rich_text::matched_paragraphs(&model, held, &mut para_rows, self.work)?;
        self.texts.unbound = 0;
        let mut out = String::new();
        let mut read: Vec<(usize, String)> = Vec::new();
        let mut plain = String::new();
        let mut stack: Vec<Level> = Vec::new();
        self.write_paragraphs(rich_text::ParagraphWalk {
            model: &model,
            matched: &matched,
            para_rows: &mut para_rows,
            char_rows: &mut char_rows,
            field_rows: &field_rows,
            page,
            pfx,
            facts: &mut facts,
            out: &mut out,
            read: &mut read,
            plain: &mut plain,
            stack: &mut stack,
        })?;
        self.close_open_lists(&mut out, &mut stack, &pfx.text)?;
        rich_text::all_rows_used(&mut facts, &para_rows, &char_rows, &field_rows);
        if facts.as_text > 0 {
            self.notes.push(SaveNote::FieldAsText { page: page_at, shape: shape.id, fields: facts.as_text });
        }
        if facts.crossing > 0 {
            self.notes.push(SaveNote::TextElementsNotWritten { page: page_at, shape: shape.id, elements: facts.crossing });
        }
        if self.texts.unbound > 0 {
            self.notes.push(SaveNote::TextMarkupUnbound { page: page_at, shape: shape.id, elements: std::mem::take(&mut self.texts.unbound) });
        }
        Ok(Some(Rich { xml: out, read, plain, native: facts.native }))
    }

    /// The deepest nesting of held elements a paragraph may have: the depth the parts the reader reads are held to, less the root, the body, the drawing, the page, the shape and the paragraph
    /// (and the two levels each list round it takes), and two more for the run, field or mark inside the deepest.
    fn cover_limit(&self, list_depth: usize) -> usize {
        self.limits.container.xml.max_depth.saturating_sub(7 + 2 * list_depth + 2)
    }

    /// The deepest list the part may hold: the markup each level takes, from the depth the parts the reader reads are held to.
    fn list_limit(&self) -> usize {
        let depth = self.limits.container.xml.max_depth;
        // The root, the body, the drawing, the page, the shape, and a paragraph and a run inside the last item.
        (depth.saturating_sub(8) / MARKUP_PER_LEVEL).min(MAX_LIST_LEVELS)
    }
}

impl Editor<'_, '_> {
    /// One paragraph's element, with its style and its content.
    fn paragraph(
        &mut self,
        cx: &Ctx<'_, '_>,
        char_rows: &mut ModelRows<'_>,
        field_rows: &HashMap<u32, &Row>,
        facts: &mut Facts,
    ) -> Result<Written1, WriteError> {
        let pfx = cx.pfx;
        let (open, close) = self.paragraph_tags(cx, char_rows)?;
        let held_runs: &[OdfRun] = cx.held.map_or(&[], |h| h.para.runs.as_slice());
        let mut parts = self.held_run_parts(cx, held_runs)?;
        self.held_elements(cx, pfx, held_runs, &mut parts)?;
        self.span_parts(cx, char_rows, &mut parts)?;
        self.script_spans(cx, pfx, char_rows, facts, &mut parts)?;
        self.file_spans(cx, pfx, char_rows, &mut parts)?;
        self.fields_and_marks(cx, pfx, field_rows, facts, &mut parts)?;
        self.work.charge_steps(parts.covers.len())?;
        let content = self.paragraph_content(cx.para, parts.covers, parts.marks, parts.fields, cx.text_prefix)?;
        let xml = if content.is_empty() { format!("{open}{close}") } else { format!("{open}{content}{close}") };
        Ok(Written1 { xml, checked: parts.checked })
    }

    /// The stretches of a paragraph's text, each cut where the spans of the file that tile it end: a stretch (from, to, row) that **no span of the file covers exactly** and that **spans of the file
    /// cover from end to end, one after the other, each with the stamp of the stretch's row** (they are all of the row's formatting as read) is the file's spans again, one stretch each, so that
    /// each is confirmed and written under its own style name, as it was. A stretch that is covered exactly, or that the file's spans do not tile, or whose spans' stamps are not all the row's, is
    /// left as it is. **The cost** is a step for each stretch, and for each span the walk takes: a stretch's walk goes forward from its start and each place it stops at is a span that begins
    /// there, so the walks of the paragraph's stretches take each span of the file once at the most.
    fn split_at_held_runs(
        &mut self,
        stretches: Vec<(usize, usize, u32)>,
        (span_by, elem_by): (&RunsByRange<'_>, &RunsByRange<'_>),
        char_rows: &mut ModelRows<'_>,
    ) -> Result<Vec<(usize, usize, u32)>, WriteError> {
        // (A paragraph whose stretches the file's spans cover exactly, one each, is the common one, and is passed over here: the walk is one look at each stretch, which the paragraph's own steps
        // have charged.)
        if span_by.is_empty() || stretches.iter().all(|(start, end, _)| span_by.contains_key(&(*start, *end))) {
            return Ok(stretches);
        }
        self.work.charge_steps(stretches.len().saturating_add(span_by.len()))?;
        // The ends of the file's spans, by where each begins.
        let mut ends: HashMap<usize, Vec<usize>> = HashMap::new();
        for &(from, to) in span_by.keys().filter(|(from, to)| from < to) {
            ends.entry(from).or_default().push(to);
        }
        let mut out: Vec<(usize, usize, u32)> = Vec::with_capacity(stretches.len());
        for (start, end, row) in stretches {
            if span_by.contains_key(&(start, end)) {
                out.push((start, end, row));
                continue;
            }
            let stamp = char_rows.stamp(row);
            let mut pieces: Vec<(usize, usize, u32)> = Vec::new();
            let mut at = start;
            let tiled = loop {
                if at >= end {
                    break at == end;
                }
                // The longest span of the file that begins here and ends within the stretch, with the row's stamp.
                let next = ends.get(&at).and_then(|tos| tos.iter().copied().filter(|to| *to > at && *to <= end).max());
                let Some(to) = next else { break false };
                if !span_by.get(&(at, to)).is_some_and(|run| stands_for_row(run, stamp, elem_by.contains_key(&(at, to)))) {
                    break false;
                }
                pieces.push((at, to, row));
                at = to;
            };
            if tiled && pieces.len() > 1 {
                self.work.charge_steps(pieces.len())?;
                out.extend(pieces);
            } else {
                out.push((start, end, row));
            }
        }
        Ok(out)
    }

    /// The start and end tags of the span named `name`: the element the file's span was when it held an attribute of its own, else a `text:span` with the name.
    fn span_tags(&mut self, name: &str, held: Option<&OdfRun>, cx: &Ctx<'_, '_>, pfx: &Pfx) -> Result<Tags, WriteError> {
        let shelled = match held.and_then(|r| r.element.as_ref()) {
            // A span that holds an attribute of its own besides its style.
            Some(shell) => {
                self.shell_tags(shell, Some((format!("{}:style-name", prefix_of(&shell.name, cx.text_prefix)), name.to_owned())), cx.page, pfx)?
            }
            None => None,
        };
        match shelled {
            Some(tags) => Ok(tags),
            None => {
                self.work.charge_attribute(self.limits)?;
                Ok(Tags { open: format!("<{}:span{}>", pfx.text, pfx.attr(Ns::Text, "style-name", name)), close: format!("</{}:span>", pfx.text) })
            }
        }
    }

    /// The spans of the file's paragraph that [`Editor::paragraph`]'s stretches did not write, each written over the characters it had when **every stretch of the model under it is on the row the span
    /// was read with** (`run.style.stamp`; the characters and the places of the spans are the file's, the paragraph having been found by their stamp): the cells under it are as read, so the style it
    /// named is the one that says them, and its kept attributes are what no cell reads. A span the stretches of the model wrote is passed over, and so is one of no style name, no character or
    /// one that stands past the paragraph. **Each stretch the walk of a span goes over is a step, charged before it**, found by a search for where the span starts, so that the spans of a paragraph
    /// cost its stretches and its spans, and a span nested in others costs what it overlaps.
    fn held_spans(
        &mut self,
        cx: &Ctx<'_, '_>,
        pfx: &Pfx,
        (span_by, elem_by, seen): (&RunsByRange<'_>, &RunsByRange<'_>, &HashSet<(usize, usize)>),
        stretches: &[(usize, usize, u32)],
        char_rows: &mut ModelRows<'_>,
        covers: &mut Vec<Cover>,
    ) -> Result<(), WriteError> {
        if span_by.len() == seen.len() {
            return Ok(());
        }
        // The held spans in the order they begin, outer first, so that the writing is the same on every machine (the map's order is not).
        let mut wanted: Vec<(&(usize, usize), &&OdfRun)> = span_by.iter().filter(|(range, _)| !seen.contains(range)).collect();
        self.work.charge_steps(wanted.len().saturating_mul(2))?;
        wanted.shared_sort_by(|a, b| a.0.0.cmp(&b.0.0).then(b.0.1.cmp(&a.0.1)));
        for (&(from, to), run) in wanted {
            let Some(stamp) = run.style.stamp else { continue };
            let Some(name) = run.style.name.as_deref() else { continue };
            if from >= to || to > cx.para.count {
                continue;
            }
            // The stretches the span overlaps, charged before they are walked.
            let over = overlapping(stretches, from, to);
            self.work.charge_steps(over.len().saturating_add(1))?;
            let rows: Vec<u32> = stretches.get(over).unwrap_or_default().iter().map(|&(_, _, row)| row).collect();
            if rows.is_empty()
                || !rows.iter().all(|row| {
                    char_rows.stamp(*row) == stamp || (elem_by.contains_key(&(from, to)) && stands_for_row(run, char_rows.stamp(*row), true))
                })
            {
                continue;
            }
            let Some(&row) = rows.first() else { continue };
            let nothing = Arc::new(Props::nothing());
            let props = char_rows.props(row).map_or(nothing, |(props, _)| props);
            let Some(name) = self.run_style_name(&props, char_rows.row(row), Some(run), true)?.or_else(|| {
                // A span of a common style says nothing a cell reads: the name is the style.
                self.commons.contains(name).then(|| name.to_owned())
            }) else {
                continue;
            };
            let tags = self.span_tags(&name, Some(run), cx, pfx)?;
            covers.push(Cover { from, to, tags, raw: false, held: true });
        }
        Ok(())
    }

    /// The start and end tags of a `text:p` with a style.
    fn plain_paragraph_tags(&mut self, style: Option<&str>, pfx: &Pfx) -> Result<(String, String), WriteError> {
        let mut open = format!("<{}:p", pfx.text);
        if let Some(style) = style {
            self.work.charge_attribute(self.limits)?;
            open.push_str(&pfx.attr(Ns::Text, "style-name", style));
        }
        open.push('>');
        Ok((open, format!("</{}:p>", pfx.text)))
    }

    /// The name of the automatic (or common) paragraph style a paragraph names.
    fn paragraph_style_name(&mut self, cx: &Ctx<'_, '_>) -> Result<Option<String>, WriteError> {
        // The file's own paragraph, with its row as it was: the name it had (none is a name too), and the values it held.
        if let Some(h) = cx.held.filter(|h| h.row_holds) {
            return match h.para.style.name.as_deref() {
                None => Ok(None),
                Some(name) if self.commons.contains(name) => Ok(Some(name.to_owned())),
                // A paragraph whose row holds no cell still has a style that says what no cell reads.
                Some(name) => match cx.pp {
                    Some(props) => self.held_style(Fam::Paragraph, name, props, cx.pp_row, &h.para.style.held),
                    None => self.held_style(Fam::Paragraph, name, &Props::nothing(), None, &h.para.style.held),
                },
            };
        }
        match cx.pp {
            Some(props) if props.writes() => self.style_for(Fam::Paragraph, props),
            _ => Ok(None),
        }
    }

    /// The name of the automatic text style a run names: the file's own when the run is the file's span and its row is as it was, else one made from the row.
    fn run_style_name(
        &mut self,
        props: &Arc<Props>,
        row: Option<&Row>,
        held_run: Option<&OdfRun>,
        confirmed: bool,
    ) -> Result<Option<String>, WriteError> {
        if confirmed && let Some(run) = held_run {
            return match run.style.name.as_deref() {
                None => Ok(None),
                Some(name) if self.commons.contains(name) => Ok(Some(name.to_owned())),
                Some(name) => self.held_style(Fam::Text, name, props, row, &run.style.held),
            };
        }
        self.style_for(Fam::Text, props)
    }

    /// An automatic style made under the name the file gave it, with the values the file held for it that the row still says, **once for each name** (the same name asked for with another content is a
    /// new style under a new name: two paragraphs of one file's style that the model has come to give different rows are two styles, each with the text properties the file stated, and so are two runs
    /// of one file's style that the file's rows say through other cells). The same name asked for with the same attributes is one style, **whether or not the paragraph's text is on the row the style's
    /// text properties were read with**, and whatever the cells say the faces of that text are while the part declares the faces the style names. **The other content is no style when it
    /// says nothing** ([`Editor::held_variant`]: the shape's graphic style gives what the file's style stated, and no cell or held value is left to write), whichever of the paragraphs asks first.
    ///
    /// **What the file stated is written as it stated it**: a held value of the group `Size` or `Style` of a run's style, while its stamp holds, is the whole statement of the group (its
    /// attributes none included), so the attributes the cells write for the group are not written; the text properties a paragraph style stated are written as they were (an element of their own
    /// after the paragraph properties), and **a style whose cells and held values write nothing still says what no cell reads**, the attributes its kept remainder holds: it is no style only when
    /// that holds nothing either.
    fn held_style(
        &mut self,
        family: Fam,
        name: &str,
        props: &Props,
        row: Option<&Row>,
        held: &[HeldStyleValue],
    ) -> Result<Option<String>, WriteError> {
        let key = (family, name.to_owned());
        let empty = Row::default();
        let row = row.unwrap_or(&empty);
        let paragraph = family == Fam::Paragraph;
        let values = held_style::held_values(family, row, held);
        let mut whole = held_style::whole_groups(&values);
        held_style::whole_run_languages(family, &mut whole);
        let mut ops = self.style_ops_without(props, &whole)?;
        held_style::drop_unstated_underline(&mut ops, row);
        let faces = self.style_faces(&values)?;
        let base = self.style_base(paragraph, &ops, &values)?;
        if let Some((made_base, made_faces)) = self.texts.held_made.get(&key) {
            // A paragraph with no text of its own on that row has nothing the faces would draw, so it takes the style as it was made, whatever faces the style was made with.
            if *made_base == base && (*made_faces == faces || self.texts.own_faces.is_empty()) {
                return Ok(Some(name.to_owned()));
            }
            // **Another content is a style of its own that still says what the file's style said**. A paragraph's text properties are its own
            // text's, and the paragraph names the style with no span for that text (the row it holds is the one the style's text properties were read with), so a style of its own that lost them would
            // draw the text in the default style's face and size. A run's style is the file's too: the row is the file's (the run is confirmed), so what a style of its cells alone would lose, the sizes and
            // weights of the Asian and complex scripts the file's style stated, is no less the run's.
            return self.held_variant(family, name, &format!("{base}#{faces}"), &ops, &values);
        }
        let content = format!("{base}#{faces}");
        if self.texts.held_none.get(&key).is_some_and(|said| *said == content) {
            return Ok(None);
        }
        let remainder = self.held_style_remainder(family, name, &ops, &values)?;
        if remainder.as_ref().is_some_and(Remainder::is_empty) {
            self.texts.held_none.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
            self.texts.held_none.insert(key, content);
            return Ok(None);
        }
        if !self.make_named_style(family, name, name, &ops, &values, remainder)? {
            // Nothing the writer can spell was left to say: no style, as for the style that says nothing above.
            self.texts.held_none.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
            self.texts.held_none.insert(key, content);
            return Ok(None);
        }
        self.work.text_names_written.insert((family == Fam::Text, name.to_owned()));
        self.texts.held_made.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.held_made.insert(key, (base, faces));
        Ok(Some(name.to_owned()))
    }

    /// The kept styles of the two families by name, and the namespaces the root of the part and the container of its automatic styles bound as read: found once for the save, charged by what
    /// they walk (the security scan's finding: each style looked for scanned every kept style).
    fn index_text_styles(&mut self, odf: &diacraft_doc::OdfDoc) -> Result<(), WriteError> {
        use super::super::markup::kept::{Bindings, declare_into};
        if !self.book.as_ref().is_some_and(|b| b.text_remainders.is_none()) {
            return Ok(());
        }
        let held_roots: Vec<&diacraft_doc::RawAttrs> = ["content.xml", "content.xml/office:automatic-styles"]
            .iter()
            .filter_map(|key| odf.roots.iter().find(|(n, _)| &**n == *key).map(|(_, a)| a))
            .collect();
        self.work.charge_steps(odf.styles.len().saturating_add(held_roots.iter().map(|a| a.len()).sum::<usize>()).saturating_add(1))?;
        let mut index: HashMap<(bool, String), usize> = HashMap::new();
        for (at, kept) in odf.styles.iter().enumerate() {
            let text = match &*kept.family {
                "auto:text" => true,
                "auto:paragraph" => false,
                _ => continue,
            };
            index.entry((text, kept.name.to_string())).or_insert(at);
        }
        let mut bound = Bindings::new();
        for attrs in held_roots {
            declare_into(&mut bound, attrs.iter());
        }
        if let Some(book) = self.book.as_mut() {
            book.text_remainders = Some((index, bound));
        }
        Ok(())
    }

    /// The attributes the file's automatic style `name` of `family` kept that no cell reads (the model's kept style of `auto:paragraph` or `auto:text`) that neither `ops` nor `extra` writes: those
    /// of the element the style is written with, and, for a paragraph style, those of its text properties (written as an element of their own after). **Each is written where it was**: one in the
    /// namespaces a properties element is written with (`fo`, `style`) under the writer's own prefix, one in another namespace (a producer's extension) or in none as the file had it, with the
    /// declaration of its prefix, which the properties element, the style, the container of the automatic styles or the root declared. **What cannot be written is counted for the
    /// note** (a name that is no qualified name, a value with a character XML does not allow, a prefix nothing binds, a prefix the writer has for another namespace, or one the element binds twice).
    /// Each attribute is a step.
    fn text_remainder(&mut self, family: Fam, name: &str, ops: &[Op], extra: &[(Ns, String, String)]) -> Result<Remainder, WriteError> {
        let doc = self.doc;
        let Some(odf) = doc.ext.get().map(|d| &d.odf) else { return Ok(Remainder::default()) };
        self.index_text_styles(odf)?;
        let Some((index, root)) = self.book.as_ref().and_then(|b| b.text_remainders.as_ref()) else { return Ok(Remainder::default()) };
        let Some(kept) = index.get(&(family == Fam::Text, name.to_owned())).and_then(|at| odf.styles.get(*at)) else {
            return Ok(Remainder::default());
        };
        let el = &kept.element;
        remainder::charge_remainder_walk(el, self.work)?;
        let style_own = remainder::declared_bindings(&el.attrs);
        let mut written = remainder::written_names(ops, extra);
        remainder::whole_triplets(&mut written);
        let mut out = Remainder::default();
        let mut left = 0usize;
        let walk =
            remainder::RemainderWalk { family, el, style_own: &style_own, root, written: &written, legacy: self.legacy, work: &mut *self.work };
        remainder::remainder_attributes(walk, &mut out, &mut left)?;
        self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(left);
        Ok(out)
    }

    /// The text of the attributes `foreign` of a properties element under the prefixes the file wrote them with, with the declaration of each prefix before them, **charged first**. An attribute whose
    /// prefix the writer has for another namespace on this element (`pfx`'s own), or that the element binds to another namespace already, cannot be written and is counted for the note.
    fn foreign_attributes(&mut self, pfx: &Pfx, foreign: &[Foreign]) -> Result<String, WriteError> {
        let writer = [
            (pfx.draw.as_str(), super::super::markup::scan::DRAW_URI),
            (pfx.svg.as_str(), super::super::markup::scan::SVG_URI),
            (pfx.fo.as_str(), super::super::markup::scan::FO_URI),
            (pfx.style.as_str(), super::super::markup::scan::STYLE_URI),
            (pfx.text.as_str(), super::super::markup::scan::TEXT_URI),
        ];
        let mut bound: Vec<(&str, &str)> = Vec::new();
        let (mut declarations, mut attributes) = (String::new(), String::new());
        for f in foreign {
            if !f.prefix.is_empty() {
                match writer.iter().find(|(p, _)| *p == f.prefix) {
                    // The writer's own prefix for the same namespace: bound already where the style is written.
                    Some((_, uri)) if *uri == f.uri => {}
                    Some(_) => {
                        self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
                        continue;
                    }
                    None => match bound.iter().find(|(p, _)| *p == f.prefix) {
                        Some((_, uri)) if *uri == f.uri => {}
                        Some(_) => {
                            self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
                            continue;
                        }
                        None => {
                            self.work.charge_attribute(self.limits)?;
                            declarations.push_str(&format!(" xmlns:{}=\"{}\"", f.prefix, super::super::splice::escape_value(&f.uri, b'"')));
                            bound.push((f.prefix.as_str(), f.uri.as_str()));
                        }
                    },
                }
            }
            self.work.charge_attribute(self.limits)?;
            let qname = if f.prefix.is_empty() { f.local.clone() } else { format!("{}:{}", f.prefix, f.local) };
            attributes.push_str(&format!(" {qname}=\"{}\"", super::super::splice::escape_value(&f.value, b'"')));
        }
        declarations.push_str(&attributes);
        Ok(declarations)
    }

    /// Writes the attributes `attrs` of a style's text properties in the forms ODF 1.4 lists (`ext::odf14::form_14`): a weight, a slant or a variant of another text is the value
    /// 1.4 lists nearest to it, and the text it had is a carrier in `carriers`, written beside it once for each name (a second of a name is written as it is nearest and counted as one that was
    /// not carried).
    fn forms_1_4(&mut self, attrs: &mut [(Ns, String, String)], carriers: &mut Vec<Foreign>) {
        use crate::ext::odf14::{Space, form_14, listed};
        let mut seen: HashSet<&'static str> = HashSet::new();
        for (ns, local, text) in attrs.iter_mut() {
            let space = match ns {
                Ns::Fo => Space::Fo,
                Ns::Style => Space::Style,
                _ => continue,
            };
            let Some((kind, carrier)) = listed(space, local) else { continue };
            let Some(form) = form_14(kind, text) else { continue };
            if seen.insert(carrier) {
                self.work.forms_1_4 = true;
                carriers.push(Foreign {
                    prefix: crate::ext::names::PREFIX.to_owned(),
                    uri: diacraft_doc::DIACRAFT_URN.to_owned(),
                    local: carrier.to_owned(),
                    value: std::mem::take(text),
                });
            } else {
                self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
            }
            *text = form.to_owned();
        }
    }

    /// The faces the held values `values` name, each as the style is written with it: the file's own name while the part declares a face of it, else the declared face of the family the paragraph's own
    /// text is in ([`Editor::declared_face_of`], the same call [`Editor::make_named_style`] makes), in the order of the values and of their attributes. Each attribute is a look at one name.
    fn written_faces(&mut self, values: &[&HeldStyleValue]) -> Result<Vec<String>, WriteError> {
        let mut faces: Vec<String> = Vec::new();
        for value in values {
            for (key, text) in value.attrs.iter() {
                let Some(local) = key.strip_prefix("style:").filter(|l| is_face_attribute(l)) else { continue };
                if !super::super::markup::kept::is_qname(key) || super::super::splice::has_bad_char(text) {
                    continue;
                }
                faces.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: faces.len() as u64 })?;
                faces.push(self.declared_face_of(local, text)?);
            }
        }
        Ok(faces)
    }

    /// The attributes a run's style is written with, as one text: the cells' `ops`, each attribute a held value states standing in the place of the op of the same name (the way
    /// [`Editor::make_named_style`] writes them), the faces as it names them. **A held value that states no attribute adds none** (a value that says the style stated none of its group changes the
    /// ops by skipping the group, which the ops show), so two asks of one name that write the same attributes have the same text, whichever of them holds such a value or says a property by a
    /// value where the other says it by a cell. Each attribute is a look at one name, as in [`Editor::ops_key`] and [`Editor::written_faces`].
    fn written_set_key(&mut self, ops: &[Op], values: &[&HeldStyleValue]) -> Result<String, WriteError> {
        let mut set: HashMap<String, String> = HashMap::new();
        for o in ops {
            let value = match &o.val {
                Val::Text(t) => t.clone(),
                Val::Length(inches) => length_text(*inches, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))?,
                Val::Remove => continue,
            };
            set.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: set.len() as u64 })?;
            set.insert(format!("{:?}:{}", o.ns, o.local), value);
        }
        for value in values {
            for (key, text) in value.attrs.iter() {
                let Some((prefix, local)) = key.split_once(':') else { continue };
                let ns = match prefix {
                    "fo" => Ns::Fo,
                    "style" => Ns::Style,
                    _ => continue,
                };
                if !super::super::markup::kept::is_qname(key) || super::super::splice::has_bad_char(text) {
                    continue;
                }
                let text = if ns == Ns::Style && is_face_attribute(local) { self.declared_face_of(local, text)? } else { text.to_owned() };
                set.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: set.len() as u64 })?;
                set.insert(format!("{ns:?}:{local}"), text);
            }
        }
        let mut parts: Vec<String> = set.iter().map(|(name, value)| format!("{name}={value}")).collect();
        parts.sort_unstable();
        Ok(parts.join(";"))
    }

    /// The style of `family` the file called `name`, asked for again with a `content` other than the one it was made with: **a style of its own that says what the file's said**, the text properties among
    /// it, under a name the save gives it, and made once for each content. The remainder is the file's style's, which `name` finds.
    ///
    /// **A content that says nothing is no style**, as it is when it is the first the name is asked for with ([`Editor::held_style`]): a paragraph whose cells and held values write
    /// nothing, because the graphic style of its shape gives every property the file's style stated, and whose style holds nothing no cell reads either, is written with no style, and not with an
    /// automatic style whose properties element has no attribute. A style that holds something no cell reads is still made, with just that. The content is looked at before a name is taken for it,
    /// and a style that [`Editor::make_named_style`] finds nothing to write for after all (what its values state is under a prefix the writer does not spell) is no style either.
    fn held_variant(&mut self, family: Fam, name: &str, content: &str, ops: &[Op], values: &[&HeldStyleValue]) -> Result<Option<String>, WriteError> {
        let key = (family, name.to_owned(), content.to_owned());
        if let Some(made) = self.texts.held_variants.get(&key) {
            return Ok(made.clone());
        }
        let mut kept: Option<Remainder> = None;
        let mut nothing = false;
        if ops.is_empty() && values.iter().all(|v| v.attrs.is_empty()) {
            let found = self.text_remainder(family, name, &[], &[])?;
            nothing = found.is_empty();
            kept = Some(found);
        }
        let made = if nothing {
            None
        } else {
            let fresh = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?.names.next(family);
            self.make_named_style(family, &fresh, name, ops, values, kept)?.then_some(fresh)
        };
        self.texts.held_variants.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.held_variants.insert(key, made.clone());
        Ok(made)
    }

    /// A new automatic style of `family` called `name`, with the attributes `ops` and the held values `held` (each of its attributes over the op that writes the same name). `source` is the name the file
    /// gave the style, which its kept remainder is found by (`name` itself for a style written under the file's name). `kept` is what the style's remainder holds, when the caller has asked for it already.
    ///
    /// **Gives whether a style was made.** A style that would hold no property at all (what its held values state is under a prefix the writer does not spell, and no cell or remainder says anything)
    /// is no style and is not put in the part: the caller names none.
    fn make_named_style(
        &mut self,
        family: Fam,
        name: &str,
        source: &str,
        ops: &[Op],
        held: &[&HeldStyleValue],
        kept: Option<Remainder>,
    ) -> Result<bool, WriteError> {
        let (word, element, prop) = if family == Fam::Text { ("text", "text-properties", 2) } else { ("paragraph", "paragraph-properties", 1) };
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?;
        let scope =
            book.auto.as_ref().map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let inner = pfx.without_declarations();
        let (mut extra, mut text_extra) = self.held_attributes(family, held)?;
        let (mut carriers, mut text_carriers) = self.held_font_forms(family, &mut extra, &mut text_extra);
        let (kept_ops, remainder) = self.kept_remainder(family, source, ops, &mut extra, &text_extra, kept)?;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut attrs = self.ctx().attributes(&inner, &kept_ops, &mut wrote)?;
        for (ns, local, value) in &extra {
            self.work.charge_attribute(self.limits)?;
            attrs.push_str(&inner.attr(*ns, local, value));
        }
        carriers.extend(remainder.same_foreign);
        text_carriers.extend(remainder.other_foreign);
        attrs.push_str(&self.foreign_attributes(&pfx, &carriers)?);
        let s = &pfx.style;
        let mut more = String::new();
        if !text_extra.is_empty() || !remainder.other.is_empty() || !text_carriers.is_empty() {
            more.push_str(&format!("<{s}:text-properties"));
            for (ns, local, value) in text_extra.iter().chain(remainder.other.iter()) {
                self.work.charge_attribute(self.limits)?;
                more.push_str(&inner.attr(*ns, local, value));
            }
            more.push_str(&self.foreign_attributes(&pfx, &text_carriers)?);
            more.push_str("/>");
        }
        if attrs.is_empty() && more.is_empty() {
            return Ok(false);
        }
        let main = named_style::main_element(family, s, element, &attrs, &more);
        let text = format!(
            "<{s}:style {s}:name=\"{}\" {s}:family=\"{word}\"{}>{main}{more}</{s}:style>",
            super::super::splice::escape_value(name, b'"'),
            pfx.declare
        );
        self.put_style(text)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?;
        book.written.push(Written { name: name.to_owned(), family, attrs: wrote, prop });
        Ok(true)
    }

    /// The text of the elements of one paragraph: its characters, with each element opened where its stretch starts and closed where it ends, and each field and mark where it stands. **One sweep
    /// over the cut points** (the starts and ends of the covers, the fields and the marks), **with the open elements a stack** whose top ends first: the covers nest, since the ones that cross or
    /// are nested too deep are left out before ([`drop_crossing`]), so each cut is a look at the top and the sweep is linear in the covers.
    fn paragraph_content(
        &mut self,
        para: &ModelPara<'_>,
        mut covers: Vec<Cover>,
        mut marks: Vec<(usize, String)>,
        mut fields: Vec<FieldAt>,
        text_prefix: &str,
    ) -> Result<String, WriteError> {
        let cuts = paragraph_content::paragraph_cuts(para, &mut covers, &mut marks, &mut fields)?;
        let cuts = self.cuts_outside_fields(cuts, &fields)?;
        let (mut out, next_mark) = self.paragraph_sweep(para, &covers, &marks, &fields, &cuts, text_prefix)?;
        self.trailing_marks(&mut out, &marks, next_mark)?;
        Ok(out)
    }

    /// Writes `text` on `out`, **charging its bytes first**.
    fn push_charged(&mut self, out: &mut String, text: &str) -> Result<(), WriteError> {
        self.work.charge_copy(text.len(), self.limits)?;
        out.push_str(text);
        Ok(())
    }

    /// The start and end tags of the kept element `shell` (its attributes as held, with `style` added as the attribute `(name, value)`), written where the shape is: `None` when the namespace of a
    /// prefix it uses is not known here.
    fn shell_tags(&mut self, shell: &RawElement, style: Option<(String, String)>, page: &ScanPage, pfx: &Pfx) -> Result<Option<Tags>, WriteError> {
        let mut element = RawElement { name: Arc::clone(&shell.name), attrs: shell.attrs.clone(), children: Vec::new() };
        if let Some((name, value)) = style {
            element.attrs.push(&name, &value);
        }
        let Some((text, _)) = self.kept_element(&element, page, pfx)? else {
            // A prefix the page binds nothing for: the element is not written as it was, and the save says so.
            self.texts.unbound = self.texts.unbound.saturating_add(1);
            return Ok(None);
        };
        let Some(open) = text.strip_suffix("/>") else { return Ok(None) };
        self.work.charge_attribute(self.limits)?;
        Ok(Some(Tags { open: format!("{open}>"), close: format!("</{}>", shell.name) }))
    }

    /// The tags of a field's element: those of the file's own element (`shell`), else a bare one of the field's kind (`local`). A date the row states (`dated`) is the value the
    /// element states: the file's element as it is when it says that date already, else with that value, and a bare element states it, a time's element for a time of day alone.
    fn field_tags(&mut self, shell: Option<&RawElement>, local: &str, dated: Option<&str>, page: &ScanPage, pfx: &Pfx) -> Result<Tags, WriteError> {
        if let Some(shell) = shell {
            let shell = match dated {
                Some(date) => {
                    self.work.charge_steps(shell.attrs.len())?;
                    let room = (shell.attrs.len() as u64).saturating_mul(64);
                    self.work.hold(room, "namespace bindings of a held field")?;
                    let stated = stating(shell, date, &pfx.text, &self.scopes);
                    self.work.release(room);
                    stated
                }
                None => Cow::Borrowed(shell),
            };
            if let Some(tags) = self.shell_tags(&shell, None, page, pfx)? {
                return Ok(tags);
            }
        }
        let (local, value) = match dated {
            Some(date) => {
                self.work.charge_attribute(self.limits)?;
                let clock = date.strip_prefix(SERIAL_ZERO_DAY);
                if local == "time" || clock.is_some() {
                    ("time", pfx.attr(Ns::Text, "time-value", clock.unwrap_or(date)))
                } else {
                    ("date", pfx.attr(Ns::Text, "date-value", date))
                }
            }
            None => (local, String::new()),
        };
        Ok(Tags { open: format!("<{}:{local}{value}>", pfx.text), close: format!("</{}:{local}>", pfx.text) })
    }

    /// The lists round the next paragraph, as the file had them while its row holds, else from the row's own bullet.
    fn levels_for(
        &mut self,
        held: Option<&Held<'_>>,
        pp: Option<&Arc<Props>>,
        page: &ScanPage,
        pfx: &Pfx,
        made_list: &mut Option<String>,
        limit: usize,
    ) -> Result<Vec<Want>, WriteError> {
        if let Some(h) = held.filter(|h| h.row_holds) {
            *made_list = None;
            return self.held_levels(&h.para.levels, page, pfx, limit);
        }
        let Some(props) = pp.filter(|p| p.bullet) else {
            *made_list = None;
            return Ok(Vec::new());
        };
        // The paragraphs of one row at one place are the items of one list.
        let fresh = made_list.as_deref() != Some(props.key.as_str());
        let list = if fresh {
            let name = self.list_style_of(props)?;
            self.work.charge_attribute(self.limits)?;
            Some(Tags { open: format!("<{0}:list{1}>", pfx.text, pfx.attr(Ns::Text, "style-name", &name)), close: format!("</{}:list>", pfx.text) })
        } else {
            None
        };
        *made_list = Some(props.key.clone());
        Ok(vec![Want { list, item: Some(bare(&pfx.text, "list-item")) }])
    }

    /// The automatic list style a bullet row asks for (the table's character or `BulletStr`, the face and the size of the bullet, and the label's margin and indent): **one the part
    /// holds with this very content is that style** (a file DiaCraft wrote holds the list style it made as the document's data, and a save that made it again would add a second for each save),
    /// else a new one named by R27. A bullet of more than one character is cut to its first (a level holds one: the row is carried).
    fn list_style_of(&mut self, props: &Arc<Props>) -> Result<String, WriteError> {
        if let Some(done) = self.texts.lists.get(&props.key) {
            return Ok(done.clone());
        }
        let spec = props.list.as_ref().ok_or(WriteError::Mismatch("a list made from a row that has no bullet"))?;
        let bullet: String = spec.bullet.chars().take(1).collect();
        let (font, pfx) = self.list_font(spec)?;
        let mut attributes = 3u64;
        let level = self.list_indents(spec, &pfx, &mut attributes)?;
        let text_props = self.list_props(spec, font.as_deref(), &pfx, &mut attributes)?;
        let (t, st) = (&pfx.text, &pfx.style);
        let element = |name: &str| {
            format!(
                "<{t}:list-style{} {st}:name=\"{}\"><{t}:list-level-style-bullet {t}:level=\"1\" {t}:bullet-char=\"{}\">{level}{text_props}</{t}:list-level-style-bullet></{t}:list-style>",
                pfx.declare,
                super::super::splice::escape_value(name, b'"'),
                super::super::splice::escape_value(&bullet, b'"')
            )
        };
        let (signature, found) = self.list_signature(&element("x"), &props.key)?;
        if let Some(found) = found {
            return Ok(found);
        }
        for _ in 0..attributes {
            self.work.charge_attribute(self.limits)?;
        }
        self.work.charge_copy(bullet.len(), self.limits)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a list style without the styles of the part"))?;
        let name = book.names.next(Fam::List);
        self.put_style(element(&name))?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a list style without the styles of the part"))?;
        book.written.push(Written { name: name.clone(), family: Fam::List, attrs: Vec::new(), prop: 0 });
        self.texts.lists.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.lists.insert(props.key.clone(), name.clone());
        if let (Some(signature), Some(index)) = (signature, self.texts.list_index.as_mut()) {
            index.insert(signature, name.clone());
        }
        Ok(name)
    }

    /// The list styles the part holds, by their content without their names, made once (a pass over their bytes, charged).
    fn index_list_styles(&mut self) -> Result<(), WriteError> {
        if self.texts.list_index.is_some() {
            return Ok(());
        }
        let mut index: HashMap<String, String> = HashMap::new();
        let defs: Vec<(String, usize, usize)> = self
            .book
            .as_ref()
            .map(|b| b.defs.iter().filter(|d| d.family == Fam::List).map(|d| (d.name.clone(), d.open.0, d.end)).collect())
            .unwrap_or_default();
        for (name, from, to) in defs {
            self.work.charge_steps(1)?;
            self.work.charge_scan(to.saturating_sub(from), self.limits)?;
            if let Some(text) = self.bytes.get(from..to).and_then(|b| std::str::from_utf8(b).ok())
                && let Some(signature) = list_signature(text)
            {
                index.entry(signature).or_insert(name);
            }
        }
        self.texts.list_index = Some(index);
        Ok(())
    }

    /// The lists a held paragraph was in, as they are written.
    fn held_levels(&mut self, levels: &[OdfListLevel], page: &ScanPage, pfx: &Pfx, limit: usize) -> Result<Vec<Want>, WriteError> {
        if levels.len() > MAX_LIST_LEVELS {
            return refuse(WORDS_LIST_LEVELS);
        }
        if levels.len() > limit {
            return refuse(WORDS_LIST_DEPTH);
        }
        self.work.charge_steps(levels.len().saturating_mul(2))?;
        let mut out: Vec<Want> = Vec::with_capacity(levels.len());
        for level in levels {
            let list = match level.list.as_ref() {
                Some(shell) => Some(self.shell_tags(shell, None, page, pfx)?.unwrap_or_else(|| bare(&pfx.text, "list"))),
                None => None,
            };
            let item = match level.item.as_ref() {
                Some(shell) => Some(self.shell_tags(shell, None, page, pfx)?.unwrap_or_else(|| bare(&pfx.text, "list-item"))),
                None => None,
            };
            out.push(Want { list, item });
        }
        Ok(out)
    }

    /// Opens and closes the lists between the paragraph just written and the next, so that the open ones are `want` (see [`Want`]).
    fn lists(&mut self, out: &mut String, stack: &mut Vec<Level>, want: Vec<Want>, text_prefix: &str) -> Result<(), WriteError> {
        fn close_down(out: &mut String, stack: &mut Vec<Level>, to: usize) {
            while stack.len() > to {
                if let Some(level) = stack.pop() {
                    if let Some(item) = level.close_item {
                        out.push_str(&item);
                    }
                    out.push_str(&level.close_list);
                }
            }
        }
        for (i, w) in want.iter().enumerate() {
            self.work.charge_steps(1)?;
            if stack.len() > i {
                if w.list.is_some() {
                    close_down(out, stack, i);
                } else if let Some(item) = &w.item {
                    // A new item of the list open at this depth: what is deeper goes, and the item before it.
                    close_down(out, stack, i + 1);
                    if let Some(level) = stack.get_mut(i) {
                        if let Some(close) = level.close_item.take() {
                            out.push_str(&close);
                        }
                        out.push_str(&item.open);
                        level.close_item = Some(item.close.clone());
                    }
                    continue;
                } else {
                    continue;
                }
            }
            // Open the list at this depth, and its item.
            let list = w.list.clone().unwrap_or_else(|| bare(text_prefix, "list"));
            let item = w.item.clone().unwrap_or_else(|| bare(text_prefix, "list-item"));
            out.push_str(&list.open);
            out.push_str(&item.open);
            stack.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the lists of a text", max: want.len() as u64 })?;
            stack.push(Level { close_list: list.close, close_item: Some(item.close) });
        }
        close_down(out, stack, want.len());
        Ok(())
    }
}

fn refuse<T>(words: &'static str) -> Result<T, WriteError> {
    Err(WriteError::Unsupported(words))
}

/// Whether a held value is the whole statement of its group on a run's style (the attributes the cells write for the group are then not written): the groups a style states differently than the
/// cells say, `Size` (the row holds one always), `Style` (one number for five attributes), `Color` and `FontScale`, and **any value with no attribute**, which says the style stated none of
/// its group (`read/kept/spelled.rs`). The other values of 0.2 add attributes the cells have no place for.
fn states_whole(value: &HeldStyleValue) -> bool {
    matches!(value.group, TextGroup::Size | TextGroup::Style | TextGroup::Color | TextGroup::FontScale) || value.attrs.is_empty()
}

/// The places of the stretches that overlap the characters `from..to`, in `stretches` (the stretches of a paragraph, in order: each begins where an earlier one ended or later, none before the
/// one before it): from the first whose end is past `from` to the last that begins before `to`. Two searches, so the cost is the logarithm of the stretches and not their number. Empty when
/// `from` is not before `to`, and never past the stretches.
fn overlapping(stretches: &[(usize, usize, u32)], from: usize, to: usize) -> std::ops::Range<usize> {
    if from >= to {
        return 0..0;
    }
    let first = stretches.partition_point(|&(_, end, _)| end <= from);
    let count = stretches.get(first..).map_or(0, |rest| rest.partition_point(|&(start, _, _)| start < to));
    first..first.saturating_add(count)
}

/// The element kinds of a field the reader maps to a `Field` row, by the formula the row holds: the local name of its element.
fn field_element(formula: &str) -> Option<&'static str> {
    let f: String = formula.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase();
    Some(match f.as_str() {
        "PAGENUMBER()" => "page-number",
        "PAGECOUNT()" => "page-count",
        "FILENAME()" => "file-name",
        "NOW()" => "date",
        _ => return None,
    })
}

/// Whether a `Format` picture shows a clock and no date (`h:mm tt`, `HH:mm:ss`): it has an hour and no day, month or year. Text in quotes or after a backslash is no token, and the `am/pm` mark
/// is none either (its `M` is no month).
fn picture_is_clock(picture: &str) -> bool {
    let (mut hour, mut date) = (false, false);
    let mut chars = picture.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '"' | '\'' => {
                for quoted in chars.by_ref() {
                    if quoted == c {
                        break;
                    }
                }
            }
            'a' | 'A' if chars.as_str().get(..4).is_some_and(|rest| rest.eq_ignore_ascii_case("m/pm")) => {
                chars.nth(3);
            }
            'h' | 'H' => hour = true,
            'd' | 'D' | 'y' | 'Y' | 'M' => date = true,
            _ => {}
        }
    }
    hour && !date
}

/// Whether the local name `local` names a field of the text namespace whose content the reader takes as it stands (so it is written as plain text, with no `text:s`).
fn is_field_name(local: &str) -> bool {
    matches!(local, "page-number" | "page-count" | "file-name") || super::super::paragraphs::zero::field_name(local).is_some()
}

/// The local name of an element name as written.
fn local_of(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// The held names of the automatic styles the paragraphs and runs of every text of `doc` named, so that **no new name of the save is one of them** (a new style never takes a name the file's
/// paragraphs may name). Walks the shapes of every page and master with a stack of its own, charging each shape, paragraph and run. The family is the paragraph or text family.
pub(crate) fn held_names(doc: &Document, work: &mut WriteWork) -> Result<Vec<(Fam, String)>, WriteError> {
    let mut out: Vec<(Fam, String)> = Vec::new();
    let mut seen: HashSet<(bool, Arc<str>)> = HashSet::new();
    let mut stack: Vec<&Arc<Shape>> = Vec::new();
    let mut note = |family: Fam, name: Option<&Arc<str>>, out: &mut Vec<(Fam, String)>| {
        if let Some(name) = name
            && seen.insert((family == Fam::Text, Arc::clone(name)))
        {
            out.push((family, name.to_string()));
        }
    };
    stack.extend(doc.pages.iter().flat_map(|p| p.shapes.iter()));
    stack.extend(doc.masters.iter().flat_map(|m| m.shapes.iter()));
    while let Some(shape) = stack.pop() {
        work.charge_steps(1)?;
        if let Some(odf) = shape.text.as_ref().and_then(|t| t.ext.get()).map(|e| &e.odf) {
            for para in &odf.paragraphs {
                work.charge_steps(1 + para.runs.len())?;
                note(Fam::Paragraph, para.style.name.as_ref(), &mut out);
                for run in &para.runs {
                    note(Fam::Text, run.style.name.as_ref(), &mut out);
                }
            }
        }
        stack.extend(shape.children.iter());
    }
    Ok(out)
}

/// Whether `local` is an attribute of the text properties that names a face (`style:font-name` and its Asian and complex-script forms).
fn is_face_attribute(local: &str) -> bool {
    matches!(local, "font-name" | "font-name-asian" | "font-name-complex")
}

/// The faces the cells put the own text of the paragraph `cx` in, when its style's held text properties name a face: the cells of the first stretch of the paragraph that is on the row those
/// properties were read with (the stamp they carry), as (the attribute that names the face, the family). None when no held value names a face, or no stretch is on that row. A look at each held
/// value and at each stretch at most.
fn own_faces(cx: &Ctx<'_, '_>, char_rows: &mut ModelRows<'_>) -> Vec<(&'static str, String)> {
    let Some(held) = cx.held.filter(|h| h.row_holds) else { return Vec::new() };
    let own = held
        .para
        .style
        .held
        .iter()
        .find(|v| !v.group.is_paragraph() && v.attrs.iter().any(|(k, _)| k.strip_prefix("style:").is_some_and(is_face_attribute)));
    let Some(stamp) = own.and_then(|v| v.stamp) else { return Vec::new() };
    let Some(row) = cx.para.stretches.iter().map(|s| s.row).find(|row| char_rows.stamp(*row) == stamp) else { return Vec::new() };
    char_rows.props(row).map(|(props, _)| props.faces.clone()).unwrap_or_default()
}

/// The part of an inherited character size a fresh ODF shape's own text style must say: its master or the
/// model's root style has no corresponding ODF style name. Leave invalid sizes on the existing extension path.
pub(in crate::write) fn inherited_run_size(
    resolver: &diacraft_doc::Resolver<'_>,
    sheet: &diacraft_doc::SheetRef,
    ix: u32,
) -> Option<diacraft_doc::Cell> {
    use diacraft_doc::{Cell, CellAddr, RowKey, Source};
    let size = CellAddr::in_row("Character", None, RowKey::Ix(ix), "Size");
    let found = resolver.resolve(sheet, &size)?;
    if !matches!(found.value.source, Source::Style { id: 0, .. } | Source::Master(_)) {
        return None;
    }
    let value = found.value.cell?.value.as_ref()?;
    let inches = value.number().filter(|v| v.is_finite() && *v >= 0.0)?;
    length_text(super::super::paragraphs::runs::written_size(inches), crate::read::values::units::LenUnit::Pt)?;
    Some(Cell::constant(value.clone()))
}

/// The held paragraph each model paragraph is, by the stamp of its characters: **in order**, each looked for among the next [`LOOKAHEAD`] held paragraphs after the one matched last.
///
/// **The work is held to what the two texts are.** A candidate is skipped, with no hashing, when one of its runs ends past the model paragraph's last character (the stamp holds the
/// count: it cannot match); one that is hashed costs `1 + characters / 64 + its runs` steps, **charged before it is hashed**; the steps of all the candidates of the shape are held to
/// eight times the paragraphs, the held runs and the characters / 64 of the shape, which a paragraph of the file that matches nothing (looked at again for each paragraph of the model
/// that follows) would pass: past it no more paragraphs are matched, and what is left is written from the cells. `left` counts the runs of the held paragraphs too large to match.
fn match_held<'h>(
    paras: &[ModelPara<'_>],
    held: Option<&'h OdfText>,
    rows: &mut ModelRows<'_>,
    work: &mut WriteWork,
    left: &mut usize,
) -> Result<Vec<Option<Held<'h>>>, WriteError> {
    let mut out: Vec<Option<Held<'h>>> = Vec::new();
    out.try_reserve_exact(paras.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape's text", max: paras.len() as u64 })?;
    let Some(held) = held.filter(|h| !h.paragraphs.is_empty()) else {
        out.resize_with(paras.len(), || None);
        return Ok(out);
    };
    work.charge_steps(held.paragraphs.len())?;
    let total_runs = held.paragraphs.iter().fold(0usize, |sum, h| sum.saturating_add(h.runs.len()));
    let characters = paras.iter().fold(0usize, |sum, p| sum.saturating_add(p.chars.len() / 64));
    let mut budget = paras.len().saturating_add(total_runs).saturating_add(characters).saturating_mul(8).saturating_add(1024);
    // The last character any run of a held paragraph ends at, made once for each (a step for each run).
    let mut ends: HashMap<usize, u32> = HashMap::new();
    let mut too_big: HashSet<usize> = HashSet::new();
    let mut next = 0usize;
    let mut exhausted = false;
    for para in paras {
        let mut found: Option<usize> = None;
        for at in next..held.paragraphs.len().min(next.saturating_add(LOOKAHEAD)) {
            if exhausted {
                break;
            }
            let Some(h) = held.paragraphs.get(at) else { break };
            let runs = h.runs.len();
            if runs > MOST_HELD_RUNS {
                if too_big.insert(at) {
                    *left = left.saturating_add(runs);
                }
                continue;
            }
            let last = match ends.get(&at) {
                Some(last) => *last,
                None => {
                    work.charge_steps(runs)?;
                    let last = h.runs.iter().map(|r| r.to.max(r.from)).max().unwrap_or(0);
                    ends.insert(at, last);
                    last
                }
            };
            if last as usize > para.count {
                continue;
            }
            let cost = 1usize.saturating_add(para.chars.len() / 64).saturating_add(runs);
            if cost > budget {
                exhausted = true;
                break;
            }
            budget -= cost;
            work.charge_steps(cost)?;
            let spans = h.runs.iter().map(|r| (r.from, r.to));
            if h.characters == Some(characters_stamp(para, spans)) {
                found = Some(at);
                break;
            }
        }
        match found.and_then(|at| held.paragraphs.get(at).map(|h| (at, h))) {
            Some((at, h)) => {
                next = at + 1;
                let current = rows.stamp(para.pp);
                out.push(Some(Held { para: h, row_holds: h.style.stamp == Some(current) }));
            }
            None => out.push(None),
        }
    }
    Ok(out)
}

/// Whether a span of the file stands for a stretch of the model whose row has the stamp `row_stamp`: the span was read with that row (its stamp is the row's), **or it was read with
/// none because its own text is the text of an element inside it, over the same characters** (`<text:span><text:a>here</text:a></text:span>`: a span that has no characters of its own has no
/// row of its own, and its stamp is the empty row's; the characters of the element read through the span's style, which is the model's row for them). `holds_element` says an element of the file
/// lies over the same characters.
fn stands_for_row(run: &OdfRun, row_stamp: diacraft_doc::Stamp, holds_element: bool) -> bool {
    run.style.stamp == Some(row_stamp) || (holds_element && run.style.stamp == Some(diacraft_doc::stamp_text_row(&Row::default())))
}

/// The kind of a field of the model, by the formula of its row's `Value`: the element the reader reads it from, when the row's formula is one of the four it maps. **What else the row holds, or shows,
/// decides only whether the file says all of it** (the rows of a VSDX file hold a `Type` and a `Format`, and were written as plain text). `NOW()` is the element of a time when
/// the row's `Format` is a clock and no date, and the date's otherwise.
fn field_kind(rows: &HashMap<u32, &Row>, ix: u32, shown: &str) -> Option<FieldKind> {
    let row = rows.get(&ix)?;
    let value = row.cells.get("Value")?;
    let element = field_element(value.formula.text()?)?;
    let clock = element == "date" && row.cells.get("Format").and_then(|f| f.value.as_ref()).is_some_and(|f| picture_is_clock(f.text()));
    // The field element gives the row's value through its characters or through its date attribute.
    let only_value = row.cells.len() == 1 && value.extra.is_none() && value.raw.is_empty();
    let same = value.value.as_ref().map(diacraft_doc::Value::text) == Some(shown);
    Some(FieldKind { local: if clock { "time" } else { element }, whole: only_value && (same || stated_date(row).is_some()) })
}

/// The date a `NOW()` row states, which its element carries as its value: the reader takes it from `text:date-value` or `text:time-value`, as a `DATE` cell of the form it reads back
/// as. `None` for a row of another formula, of no `DATE` unit or of a value in another form.
fn stated_date(row: &Row) -> Option<&str> {
    let value = row.cells.get("Value")?;
    if value.formula.text().and_then(field_element) != Some("date") || value.unit.as_deref() != Some("DATE") {
        return None;
    }
    let held = value.value.as_ref().map(diacraft_doc::Value::text)?;
    (date_time(held, false).as_deref() == Some(held)).then_some(held)
}

/// The file's date or time field with the value its row states. Keep a matching value as spelled, and replace a changed one under its original name and in its original place.
fn stating<'e>(shell: &'e RawElement, date: &str, text_prefix: &str, scopes: &Scopes) -> Cow<'e, RawElement> {
    use super::super::markup::kept::declared_by;

    let time = local_of(&shell.name) == "time";
    let local = if time { "time-value" } else { "date-value" };
    // The reader puts local bindings used below the page holder on the shell. Other prefixes inherit the holder's bindings.
    let mut text_bindings = HashMap::new();
    for (name, value) in shell.attrs.iter() {
        if let Some(prefix) = declared_by(name) {
            text_bindings.insert(prefix, value == TEXT_URI);
        } else if let Some((prefix, _)) = name.split_once(':') {
            text_bindings.entry(prefix).or_insert_with(|| scopes.holder_binding(prefix) == Some(TEXT_URI));
        }
    }
    let existing = shell
        .attrs
        .iter()
        .find(|(name, _)| name.split_once(':').is_some_and(|(prefix, part)| part == local && text_bindings.get(prefix) == Some(&true)));
    let value = if time { date.strip_prefix(SERIAL_ZERO_DAY).unwrap_or(date) } else { date };
    let attrs = if let Some((name, held)) = existing {
        if date_time(held, time).as_deref() == Some(date) {
            return Cow::Borrowed(shell);
        }
        RawAttrs::from_pairs(shell.attrs.iter().map(|(key, old)| (key, if key == name { value } else { old })))
    } else {
        let mut attrs = shell.attrs.clone();
        let mut prefix = Cow::Borrowed(prefix_of(&shell.name, text_prefix));
        // An unprefixed field can shadow the writer's text prefix. Declare a free one on the field without rebinding any name it uses.
        if !shell.name.contains(':') {
            let mut suffix = 0usize;
            while text_bindings.get(prefix.as_ref()) == Some(&false) {
                suffix += 1;
                prefix = Cow::Owned(format!("text{suffix}"));
            }
            if !text_bindings.contains_key(prefix.as_ref()) {
                attrs.push(&format!("xmlns:{prefix}"), TEXT_URI);
            }
        }
        attrs.push(&format!("{prefix}:{local}"), value);
        attrs
    };
    Cow::Owned(RawElement { name: Arc::clone(&shell.name), attrs, children: Vec::new() })
}

/// A list style's content without its name, written canonically: what two list styles of one content have in common. `None` for a text that does not parse (a list style whose prefixes the
/// wrapper does not declare is never one the writer would make).
fn list_signature(text: &str) -> Option<String> {
    use super::super::markup::scan::{FO_URI, STYLE_URI, SVG_URI, TEXT_URI};
    let wrapped = format!("<w xmlns:text=\"{TEXT_URI}\" xmlns:style=\"{STYLE_URI}\" xmlns:fo=\"{FO_URI}\" xmlns:svg=\"{SVG_URI}\">{text}</w>");
    let mut root = diacraft_container::xml::parse(wrapped.as_bytes()).ok()?;
    let mut found = None;
    for child in &mut root.children {
        if let diacraft_container::xml::Node::El(el) = child {
            el.attrs.retain(|(k, _)| k != "style:name" && !k.starts_with("xmlns"));
            found = Some(el.clone());
            break;
        }
    }
    let el = found?;
    let mut out: Vec<u8> = Vec::new();
    diacraft_container::xml::write_element(&mut out, &el).ok()?;
    String::from_utf8(out).ok()
}

/// Takes out the held covers that cross another cover, and says how many: **one sweep** (the covers sorted outer first, a stack of the open ones, each new cover tested against the top of it).
/// A file's own markup nests, but the model's runs are the rows' and need not nest in its elements; an element that crosses one is not written (its characters are, from the cells), where
/// splitting it at every run it crosses would write it again and again.
///
/// **A held cover that would be nested deeper than `max_depth` is not written either** (the part must stay as deep as the files DiaCraft reads allow, and the model's own runs go inside it):
/// the stack of the sweep is the nesting.
fn drop_crossing(covers: &mut Vec<Cover>, max_depth: usize) -> usize {
    covers.shared_sort_by(|a, b| a.from.cmp(&b.from).then(b.to.cmp(&a.to)));
    let mut stack: Vec<usize> = Vec::new();
    let mut dropped = vec![false; covers.len()];
    for i in 0..covers.len() {
        let Some(current) = covers.get(i) else { break };
        let (from, to, held) = (current.from, current.to, current.held);
        while stack.last().is_some_and(|&t| covers.get(t).is_some_and(|c| c.to <= from)) {
            stack.pop();
        }
        while let Some(&top) = stack.last() {
            let Some(top_cover) = covers.get(top) else { break };
            if to <= top_cover.to {
                break;
            }
            // `current` runs past the end of `top`, which it starts inside of: they cross. The held one of the two is not written.
            if held {
                if let Some(slot) = dropped.get_mut(i) {
                    *slot = true;
                }
                break;
            } else if top_cover.held {
                if let Some(slot) = dropped.get_mut(top) {
                    *slot = true;
                }
                stack.pop();
            } else {
                break;
            }
        }
        if held
            && stack.len() >= max_depth
            && let Some(slot) = dropped.get_mut(i)
        {
            *slot = true;
        }
        if !dropped.get(i).copied().unwrap_or(false) {
            stack.push(i);
        }
    }
    let count = dropped.iter().filter(|d| **d).count();
    if count > 0 {
        let mut at = 0usize;
        covers.retain(|_| {
            let keep = !dropped.get(at).copied().unwrap_or(false);
            at += 1;
            keep
        });
    }
    count
}

/// The start and end tags of `local` of the text namespace under `prefix`, with no attribute.
fn bare(prefix: &str, local: &str) -> Tags {
    Tags { open: format!("<{prefix}:{local}>"), close: format!("</{prefix}:{local}>") }
}

/// The prefix of an element name as written, or `fallback` for a name with none.
fn prefix_of<'a>(name: &'a str, fallback: &'a str) -> &'a str {
    name.split_once(':').map_or(fallback, |(p, _)| p)
}

/// Whether two rows of the `Character` section say the same to a file.
fn same_run_props(rows: &mut ModelRows<'_>, a: u32, b: u32) -> bool {
    a == b
        || match (rows.props(a), rows.props(b)) {
            (Some((x, _)), Some((y, _))) => x.key == y.key,
            (None, None) => true,
            _ => false,
        }
}

/// The next `n` characters of the paragraph's text, from where `chars` stands.
fn take<'t>(text: &'t str, chars: &mut std::iter::Peekable<std::str::CharIndices<'t>>, n: usize) -> Result<&'t str, WriteError> {
    let start = chars.peek().map_or(text.len(), |(b, _)| *b);
    for _ in 0..n {
        chars.next();
    }
    let end = chars.peek().map_or(text.len(), |(b, _)| *b);
    text.get(start..end).ok_or(WriteError::Mismatch("characters of a paragraph that are not in its text"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/text_model/tests.rs"]
mod tests;
