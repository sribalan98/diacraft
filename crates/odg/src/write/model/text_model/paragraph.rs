//! The phases of writing one paragraph's element, its style, its runs and its fields and marks.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{OdfRun, RawNode, Row, Stamp};
use diacraft_fonts::script::FontSlot;

use super::inside::Inside;
use super::{Cover, Ctx, Facts, FieldAt, FieldKind};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{Fam, TEXT_URI};
use crate::write::model::runs_model::{Inline, ModelRows, SlotCursor};

/// What the phases of one paragraph gather: its elements, spans, fields and marks.
#[derive(Default)]
pub(super) struct ParagraphParts<'a> {
    pub(super) field_ranges: HashSet<(usize, usize)>,
    pub(super) covers: Vec<Cover>,
    /// The elements of the file that show no character, and the marks of the text, each as markup at its place.
    pub(super) empties: Vec<(usize, String)>,
    pub(super) marks: Vec<(usize, String)>,
    pub(super) span_by: HashMap<(usize, usize), &'a OdfRun>,
    pub(super) elem_by: HashMap<(usize, usize), &'a OdfRun>,
    pub(super) checked: bool,
    pub(super) stretches: Vec<(usize, usize, u32)>,
    pub(super) own_stamp: Option<Stamp>,
    /// Whether the package does not hold the parent of the paragraph's own style.
    pub(super) own_orphan: bool,
    pub(super) seen_spans: HashSet<(usize, usize)>,
    pub(super) fields: Vec<FieldAt>,
}

impl Editor<'_, '_> {
    /// The paragraph's style: the name the file gave it while the row is the file's, else one made from the row's cells. The faces its text properties name are written as faces the part declares
    /// The family the cells put its own text in says which, for a name the part has no declaration of.
    pub(super) fn paragraph_tags(&mut self, cx: &Ctx<'_, '_>, char_rows: &mut ModelRows<'_>) -> Result<(String, String), WriteError> {
        let pfx = cx.pfx;
        self.texts.own_faces = super::own_faces(cx, char_rows);
        let style = self.paragraph_style_name(cx);
        self.texts.own_faces.clear();
        let style = style?;
        let (open, close) = match cx.held.and_then(|h| h.para.element.as_ref()) {
            Some(shell) => {
                let attr = style.as_deref().map(|s| (format!("{}:style-name", super::prefix_of(&shell.name, cx.text_prefix)), s.to_owned()));
                match self.shell_tags(shell, attr, cx.page, pfx)? {
                    Some(tags) => (tags.open, tags.close),
                    None => self.plain_paragraph_tags(style.as_deref(), pfx)?,
                }
            }
            None => self.plain_paragraph_tags(style.as_deref(), pfx)?,
        };
        Ok((open, close))
    }

    /// Every held run is a step, charged before its element is made.
    pub(super) fn held_run_parts<'a>(&mut self, cx: &Ctx<'_, '_>, held_runs: &'a [OdfRun]) -> Result<ParagraphParts<'a>, WriteError> {
        self.work.charge_steps(held_runs.len())?;
        let field_ranges: HashSet<(usize, usize)> = cx
            .para
            .inlines
            .iter()
            .filter_map(|i| if let Inline::Field { at, len, .. } = i { Some((*at, at.saturating_add(*len))) } else { None })
            .collect();
        Ok(ParagraphParts { field_ranges, checked: true, ..ParagraphParts::default() })
    }

    /// Held elements: links, fields the model has no cell for, and any other element round a run.
    pub(super) fn held_elements<'a>(
        &mut self,
        cx: &Ctx<'_, '_>,
        pfx: &Pfx,
        held_runs: &'a [OdfRun],
        parts: &mut ParagraphParts<'a>,
    ) -> Result<(), WriteError> {
        for run in held_runs {
            let range = (run.from as usize, run.to as usize);
            if run.style.stamp.is_some() {
                // A `text:span`: written for the model's own run that is its place.
                parts.span_by.entry(range).or_insert(run);
                continue;
            }
            let Some(shell) = run.element.as_ref() else { continue };
            // A field the model holds as a field is written with its inline; an element round exactly the characters of one is written round it, as any other.
            if parts.field_ranges.contains(&range)
                && matches!(super::local_of(&shell.name), "page-number" | "page-count" | "file-name" | "date" | "time")
            {
                parts.elem_by.insert(range, run);
                continue;
            }
            parts.elem_by.entry(range).or_insert(run);
            if range.0 > range.1 || range.1 > cx.para.count {
                continue;
            }
            let Some(tags) = self.shell_tags(shell, None, cx.page, pfx)? else {
                // An element of no character that is not written keeps its place, empty: the elements round it count what stands there.
                if range.0 == range.1 {
                    parts.empties.push((range.0, String::new()));
                }
                continue;
            };
            let local = super::local_of(&shell.name);
            // A field or white space held with what is inside it is written as it was, over the characters it shows.
            let white = matches!(local, "s" | "tab" | "line-break") && self.name_uri(shell, cx.page, pfx).as_deref() == Some(TEXT_URI);
            // The children of another element may be the counts of the zero-width things that stand inside it at its two ends.
            let ends = Inside::of(shell).filter(|_| !white);
            if white || (ends.is_none() && !shell.children.is_empty()) {
                let inside = self.inside_of(shell, None, cx.page, pfx)?.unwrap_or_default();
                parts.checked = false;
                if range.0 == range.1 {
                    parts.empties.push((range.0, format!("{}{inside}{}", tags.open, tags.close)));
                } else {
                    parts.fields.push(FieldAt { at: range.0, len: range.1 - range.0, bytes: (0, 0), tags, inside: Some(inside) });
                }
                continue;
            }
            let raw = super::is_field_name(local);
            // The check of the bytes made reads the elements it maps (spans, the fields of the standard's list, marks); any other, and a mark at an end of one of those, makes the paragraph one it
            // does not read.
            if !raw || ends.is_some() {
                parts.checked = false;
            }
            if range.0 == range.1 {
                parts.empties.push((range.0, format!("{}{}", tags.open, tags.close)));
            } else {
                parts.covers.push(Cover { from: range.0, to: range.1, tags, raw, held: true, inside: ends.unwrap_or_default() });
            }
        }
        Ok(())
    }

    /// The model's own runs: the spans.
    pub(super) fn span_parts(&mut self, cx: &Ctx<'_, '_>, char_rows: &mut ModelRows<'_>, parts: &mut ParagraphParts<'_>) -> Result<(), WriteError> {
        let mut stretches: Vec<(usize, usize, u32)> = Vec::new();
        for s in &cx.para.stretches {
            match stretches.last_mut() {
                Some(last) if last.1 == s.start && super::same_run_props(char_rows, last.2, s.row) => last.1 = s.end,
                _ => stretches.push((s.start, s.end, s.row)),
            }
        }
        // **The runs the file had inside a stretch of one row are written as they were**: the model holds three runs of one style as one stretch of one row, and one span
        // over it was no span of the file's, so the row was "not confirmed" and the text rode in DiaCraft's data whole (a paragraph the reader then read back with the markup's runs
        // forgotten: the hyperlinks among them, and a check that found one run where it had three).
        let stretches = self.split_at_held_runs(stretches, (&parts.span_by, &parts.elem_by), char_rows)?;
        // The row the paragraph's own text is on, when the file's paragraph says it (the text properties of its style): its stamp is the whole row's.
        // A style whose parent the package does not hold may say it no longer: the text is given a style of its own, from its cells, where they say more than the style ([`Editor::says_all`]).
        let said = cx.held.filter(|h| h.row_holds).map(|h| &h.para.style);
        parts.own_orphan = match said.and_then(|style| style.name.as_deref()).filter(|name| !self.commons.contains(*name)) {
            Some(name) => self.is_orphan(Fam::Paragraph, name)?,
            None => false,
        };
        let own = said.and_then(|style| style.held.iter().find(|v| !v.group.is_paragraph()));
        let own_stamp = own.and_then(|v| v.stamp);
        // The stretches that are the file's own spans, whatever came of them: no span is made for them again.
        parts.stretches = stretches;
        parts.own_stamp = own_stamp;
        parts.seen_spans = HashSet::new();
        Ok(())
    }

    /// The script type of each stretch's letters, which its language is written into the triplet of: one walk of the paragraph's characters, charged as it goes.
    pub(super) fn script_spans(
        &mut self,
        cx: &Ctx<'_, '_>,
        pfx: &Pfx,
        char_rows: &mut ModelRows<'_>,
        facts: &mut Facts,
        parts: &mut ParagraphParts<'_>,
    ) -> Result<(), WriteError> {
        let stretches = std::mem::take(&mut parts.stretches);
        let own_stamp = parts.own_stamp;
        let mut cursor = SlotCursor::new(&cx.para.chars);
        for &(start, end, row) in &stretches {
            facts.used_char.insert(row);
            // Only a row that holds a language is written into a triplet: the letters of the others are not counted.
            let slot = if char_rows.row(row).is_some_and(|r| r.cells.contains_key("LangID")) {
                let walked = cursor.walked();
                let slot = cursor.slot(start, end);
                self.work.charge_steps(cursor.walked().saturating_sub(walked) / 64)?;
                slot
            } else {
                FontSlot::Latin
            };
            let Some((props, lossy)) = char_rows.props_in(row, slot) else { continue };
            facts.native &= !lossy;
            if !props.writes() {
                continue;
            }
            // A row no held span says is not confirmed: the file would number it again, and give it the cells of its chain.
            let held_run = parts.span_by.get(&(start, end)).copied();
            let row_stamp = char_rows.stamp(row);
            let confirmed = held_run.is_some_and(|r| super::stands_for_row(r, row_stamp, parts.elem_by.contains_key(&(start, end))));
            // (A span of no style is written by [`Editor::held_spans`], when it has an attribute of its own.)
            if confirmed && held_run.is_some_and(|run| run.style.name.is_some()) {
                parts.seen_spans.insert((start, end));
            }
            // Text of no span of the file's that is on the row the paragraph's style gives its own text needs no span: the paragraph's style says it.
            if held_run.is_none() && own_stamp == Some(row_stamp) && (!parts.own_orphan || self.says_all(cx, facts, (row, slot), &props)?) {
                continue;
            }
            if !confirmed {
                facts.native = false;
            }
            let Some(name) = self.run_style_name(&props, char_rows.row(row), held_run, confirmed)? else { continue };
            let tags = self.span_tags(&name, held_run.filter(|_| confirmed), cx, pfx)?;
            parts.covers.push(Cover { from: start, to: end, tags, raw: false, held: false, inside: Inside::default() });
        }
        parts.stretches = stretches;
        Ok(())
    }

    /// **The file's spans that no stretch of the model stands for**: a span whose style says nothing a cell reads is on a row that writes nothing, or on the row of the text round it,
    /// so it is no stretch of its own. It is written where it was while the rows under it are the file's (each has the stamp the span was read with), with the style it named.
    pub(super) fn file_spans(
        &mut self,
        cx: &Ctx<'_, '_>,
        pfx: &Pfx,
        char_rows: &mut ModelRows<'_>,
        parts: &mut ParagraphParts<'_>,
    ) -> Result<(), WriteError> {
        self.held_spans(cx, pfx, (&parts.span_by, &parts.elem_by, &parts.seen_spans), &parts.stretches, char_rows, &mut parts.covers)?;
        Ok(())
    }

    /// The fields and marks, and the check of what the bytes made read.
    pub(super) fn fields_and_marks(
        &mut self,
        cx: &Ctx<'_, '_>,
        pfx: &Pfx,
        field_rows: &HashMap<u32, &Row>,
        facts: &mut Facts,
        parts: &mut ParagraphParts<'_>,
    ) -> Result<(), WriteError> {
        for inline in &cx.para.inlines {
            match inline {
                Inline::Field { at, len, ix, bytes } => {
                    let shown = cx.para.chars.get(bytes.0..bytes.1).unwrap_or_default();
                    match super::field_kind(field_rows, *ix, shown) {
                        Some(FieldKind { local, whole }) => {
                            facts.used_field.insert(*ix);
                            // The element is written whatever the row says; a row that says more than it reads back as is carried.
                            facts.native &= whole;
                            // `NOW()` is the date or the time the file's element was (the reader maps both to it).
                            let now = matches!(local, "date" | "time");
                            let shell = parts
                                .elem_by
                                .get(&(*at, at.saturating_add(*len)))
                                .and_then(|r| r.element.as_deref())
                                .filter(|e| super::local_of(&e.name) == local || (now && matches!(super::local_of(&e.name), "date" | "time")));
                            let dated = field_rows.get(ix).and_then(|row| super::stated_date(row));
                            let tags = self.field_tags(shell, local, dated, cx.page, pfx)?;
                            let inside = match shell {
                                Some(shell) => self.inside_of(shell, Some(shown), cx.page, pfx)?,
                                None => None,
                            };
                            parts.checked &= inside.is_none();
                            parts.fields.push(FieldAt { at: *at, len: *len, bytes: *bytes, tags, inside });
                        }
                        None => {
                            // A field no element of the file stands for: its shown text, said.
                            facts.as_text = facts.as_text.saturating_add(1);
                            facts.native = false;
                        }
                    }
                }
                Inline::Mark { at, node } => match node {
                    RawNode::Element(el) => match self.kept_element(el, cx.page, pfx)? {
                        Some((text, _)) => parts.marks.push((*at, text)),
                        None => {
                            // A mark whose prefix the page binds nothing for is not written, and the save says so. It keeps its place, empty, as the elements round it count it.
                            parts.marks.push((*at, String::new()));
                            self.texts.unbound = self.texts.unbound.saturating_add(1);
                            facts.native = false;
                        }
                    },
                    _ => facts.native = false,
                },
            }
        }
        facts.crossing = facts.crossing.saturating_add(super::drop_crossing(&mut parts.covers, self.cover_limit(cx.list_depth)));
        // The check of the bytes made reads a field's content as the text it is: an element inside one is no paragraph it reads (the file is read by the reader all the same).
        if parts.covers.iter().zip(parts.covers.iter().skip(1)).any(|(outer, next)| outer.raw && next.from < outer.to) {
            parts.checked = false;
        }
        Ok(())
    }
}
