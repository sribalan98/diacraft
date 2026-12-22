//! What a command works with: the document, the reader of its cells, the format and the face it names.

mod row_changes;

use super::super::look::{Indent, Reader, Val, row_addr, text_of};
use super::super::runs::{Alloc, Kind, MAX_NAMED_ROWS, number_rows_in_text_order, paragraph_bounds, plan as split, rows_named, too_many_rows};
use super::super::settings::{
    BulletSize, LineSpacing, MARGIN_CELLS, MAX_TAB_STOPS, TabSlots, TabStop, apply_slots, read_row_stops, read_stops, same_place, sorted_stops,
    tab_rows,
};
use super::super::{Edits, New, holds_row};
use super::rows::Rows;
use super::{TabJob, TextFormat};
use crate::draw::{Problem, shown_parts};
use diacraft_doc::cells_of;
use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Reading, ShapeRef, SheetRef, TextPart, Value};
use diacraft_sort::SharedSort as _;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The step of Decrease Indent and Increase Indent, in paper inches.
pub(crate) const INDENT_STEP: f64 = 0.25;

/// The most an indent step takes `IndLeft` to, in paper inches.
pub(crate) const MAX_INDENT: f64 = 100.0;

/// The indents of a bulleted paragraph in files, in paper inches: the text at a quarter inch, the first line back at the margin.
const HANG: f64 = 0.25;

/// What a command works with: the document, the reader of its cells, the format and the face it names.
pub(super) struct Work<'w, 'd, 'c> {
    pub(super) doc: &'d Document,
    pub(super) reader: &'w Reader<'d, 'c>,
    pub(super) f: &'w TextFormat,
    pub(super) face: Option<&'w str>,
    /// What a theme colour of the format comes to on the page, as the text its cell holds until the recalculation works it out on the shape.
    pub(super) picked: Option<&'w str>,
}

impl Work<'_, '_, '_> {
    /// Plans the writes for one shape into `edits` and `texts`. With `text` false the shape takes its `tab` job alone (a group with no words of its own): nothing else
    /// of the format is written to it. → whether anything is to change.
    pub(super) fn plan_shape(
        &self,
        at: &ShapeRef,
        range: Option<(usize, usize)>,
        edits: &mut Edits,
        texts: &mut Vec<(ShapeRef, Vec<TextPart>)>,
        text: bool,
        tab: Option<&TabJob>,
    ) -> Result<bool, Problem> {
        let sheet = SheetRef::Shape(at.clone());
        // A range counts the characters the shape shows: its own text, or its master's when it holds none; a range that splits runs then writes the shape's own text, made of those parts.
        let shown = shown_parts(self.doc, at);
        let mut local = Edits::default();
        let mut parts: Option<Vec<TextPart>> = None;
        let mut real = if text { self.plan_text(at, &sheet, range, &shown, &mut parts, &mut local)? } else { false };
        match tab {
            Some(TabJob::Whole(stops)) => real |= self.plan_tabs(&sheet, stops, &shown, &mut parts, &mut local)?,
            Some(TabJob::Add(stops)) => real |= self.plan_tabs_add(at, &sheet, stops, &mut local)?,
            Some(TabJob::Slots(slots)) => real |= self.plan_tabs_slots(at, &sheet, slots, &shown, &mut parts, &mut local)?,
            None => {}
        }
        if !real {
            return Ok(false);
        }
        edits.append(local);
        if let Some(parts) = parts {
            texts.push((at.clone(), parts));
        }
        Ok(true)
    }

    /// Plans what the format writes to the text of the shape at `at`, but its tab stops, which [`Work::plan_shape`] plans. `shown` is the text the shape shows, and `parts` is made when
    /// a range splits runs. → whether anything is to change.
    fn plan_text(
        &self,
        at: &ShapeRef,
        sheet: &SheetRef,
        range: Option<(usize, usize)>,
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let own: &[TextPart] = shown;
        let total = total_chars(own);
        // A range is of the characters there are. A text with none has nothing to split: it is formatted whole.
        if let Some((start, end)) = range {
            check_range(start, end, total)?;
        }
        let range = match range {
            Some(_) if total == 0 => None,
            other => other,
        };
        let mut real = false;
        if self.f.character() {
            match range {
                Some((from, to)) if from < to => {
                    let (changed, split_parts) = self.split_kind(sheet, Kind::Run, parts.as_deref().unwrap_or(own), from, to, local)?;
                    real |= changed;
                    *parts = split_parts.or(parts.take());
                }
                Some(_) => {}
                None => real |= self.whole(at, sheet, Kind::Run, local)?,
            }
        }
        if self.f.paragraph() {
            match range {
                Some((from, to)) => {
                    let current = parts.as_deref().unwrap_or(own);
                    if let Some((start, end)) = paragraph_bounds(current, from, to) {
                        let (changed, split_parts) = self.split_kind(sheet, Kind::Paragraph, current, start, end, local)?;
                        real |= changed;
                        *parts = split_parts.or(parts.take());
                    }
                }
                None => real |= self.whole(at, sheet, Kind::Paragraph, local)?,
            }
        }
        if let Some(v) = self.f.valign {
            real |= local.put(self.doc, sheet, CellAddr::direct("VerticalAlign"), &New::whole(v.cell()));
        }
        if let Some(down) = self.f.vertical {
            real |= local.put(self.doc, sheet, CellAddr::direct("TextDirection"), &New::whole(u32::from(down)));
        }
        if let Some(step) = self.f.default_tab {
            real |= self.put_number(sheet, CellAddr::direct("DefaultTabStop"), 0.5, step, local);
        }
        if let Some(on) = self.f.no_proofing {
            real |= local.put(self.doc, sheet, CellAddr::direct("NoProofing"), &New::whole(u32::from(on)));
        }
        for (name, points) in MARGIN_CELLS.into_iter().zip(self.f.margins) {
            if let Some(points) = points {
                real |= self.put_number(sheet, CellAddr::direct(name), 0.0, points / 72.0, local);
            }
        }
        Ok(real)
    }

    /// The whole text: the rows its markers name, or row 0, changed where they are. → whether any cell is to change.
    fn whole(&self, at: &ShapeRef, sheet: &SheetRef, kind: Kind, local: &mut Edits) -> Result<bool, Problem> {
        let text = text_of(&self.reader.res, at);
        let mut rows = text.as_deref().map(|t| rows_named(&t.parts, kind)).unwrap_or_default();
        if rows.is_empty() {
            rows.push(0);
        }
        self.in_place(sheet, kind, &rows, local)
    }

    /// Changes the rows named where they are. → whether any cell is to change. A text that names more rows than a section numbers is refused
    /// before any is planned: a row is several cells, and a text may name millions of markers.
    fn in_place(&self, sheet: &SheetRef, kind: Kind, rows: &[u32], local: &mut Edits) -> Result<bool, Problem> {
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let mut real = false;
        for row in rows {
            for (name, new) in self.row_changes(sheet, kind, *row) {
                real |= local.put(self.doc, sheet, row_addr(kind.section(), *row, name), &new);
            }
        }
        Ok(real)
    }

    /// Splits the runs (or paragraphs) of `current` at the ends of `from..to` and writes the rows. → whether any cell is to change,
    /// and the parts of the text after the split when there is one.
    fn split_kind(
        &self,
        sheet: &SheetRef,
        kind: Kind,
        current: &[TextPart],
        from: usize,
        to: usize,
        local: &mut Edits,
    ) -> Result<(bool, Option<Vec<TextPart>>), Problem> {
        let rows = Rows::new(&self.reader.res, sheet, kind);
        let mut alloc = Alloc::starting_at(rows.next_free(current, kind));
        let plan = split(current, kind, from, to, &mut alloc)?;
        let Some(mut parts) = plan.parts else {
            // The range is whole runs: their rows change where they are.
            return Ok((self.in_place(sheet, kind, &plan.modify, local)?, None));
        };
        let section = kind.section();
        // What the split writes is kept apart until it is known that the format changes something: a bold on text that is bold cuts nothing.
        let mut mine = Edits::default();
        // The rows the text names now, each once, in the order they first appear (a new run's is the next free `IX`). A split writes a row for each, so
        // a text that names more than a section numbers is refused here, before a row is planned; it cannot get this far with a row above 65,535 (a
        // new marker needs a number above the highest and there is none), and the check says so in one place.
        let named = rows_named(&parts, kind);
        if named.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let renumber = named.first() == Some(&0) && !self.inherits_rows_above_zero(&rows, sheet, kind);
        if renumber {
            number_rows_in_text_order(&mut parts, kind, &named);
        }
        let copies: HashMap<u32, u32> = plan.copies.iter().copied().collect();
        let in_range: HashSet<u32> = plan.modify.iter().copied().collect();
        let names = touched(kind, self.f);
        let mut real = false;
        for (position, row) in named.iter().enumerate() {
            let new = if renumber { u32::try_from(position).unwrap_or(u32::MAX) } else { *row };
            let is_new = copies.contains_key(row);
            let source = copies.get(row).copied().unwrap_or(*row);
            let changing = in_range.contains(row);
            if !is_new && new == *row && holds_row(self.doc, sheet, section, *row) {
                // A row that stays and holds cells already: left as it is, or changed where it is.
                if changing {
                    real |= self.in_place(sheet, kind, &[*row], &mut mine)?;
                }
                continue;
            }
            let mut cells = rows.copy(source);
            fill_touched(self.reader, sheet, kind, source, &names, &mut cells);
            if changing {
                real |= self.change_cells(sheet, kind, source, &mut cells)?;
            }
            // A row past the first is whole: what the copy does not hold (a root that states nothing, a row an `.odg` gave) is the value the renderer assumes, and a reader of
            // the file takes nothing for such a row from the styles, nor from a master's row of another run's `IX`. Row 0 leans on the styles.
            if new >= 1 {
                diacraft_doc::root_text::complete_row_cells(section, &mut cells);
            }
            mine.set_row(sheet, section, new, cells);
        }
        if !real {
            return Ok((false, None));
        }
        if renumber {
            // The rows the old markers named past the last number are not named now: all of them go in one pass over the section (`Edits::apply`).
            for old in rows_named(current, kind) {
                if usize::try_from(old).is_ok_and(|old| old >= named.len()) && holds_row(self.doc, sheet, section, old) {
                    mine.remove_row(sheet, section, old);
                }
            }
        }
        local.append(mine);
        Ok((true, Some(parts)))
    }

    /// Whether a master or a style holds a row of the section at `IX` 1 or above for this shape, which a row of the shape's own at that `IX` would be
    /// merged with. **From the rows the command has already found** (`Rows`, once for the command), with no copy of the document: a row of the shape's
    /// effective rows with a cell that `Resolver::inherits` says a master or a style would give if the shape held none of its own, and any row of the
    /// root style at `IX` 1 or above, which `Rows` adds for every shape and which the renderer reads in place of a cell the shape and its chain lack
    /// (so the answer agrees with the rows that are copied). The cost is the cells of the shape's own rows, once.
    fn inherits_rows_above_zero(&self, rows: &Rows<'_>, sheet: &SheetRef, kind: Kind) -> bool {
        if rows.root.iter().any(|(ix, row)| *ix >= 1 && !row.cells.is_empty()) {
            return true;
        }
        rows.own.iter().any(|(ix, row)| {
            *ix >= 1 && row.cells.iter().any(|(name, _)| self.reader.res.inherits(sheet, &row_addr(kind.section(), *ix, name.as_str())))
        })
    }

    /// Changes the cells of a row held in `cells` (a copy of the row `source`), as the format says. → whether any cell is to change.
    fn change_cells(&self, sheet: &SheetRef, kind: Kind, source: u32, cells: &mut BTreeMap<CellName, Cell>) -> Result<bool, Problem> {
        let mut real = false;
        for (name, new) in self.row_changes(sheet, kind, source) {
            let old = cells.get(name);
            if old.is_some_and(Cell::is_guarded) {
                return Err(Problem::failed(format!("the cell {name} is protected by GUARD and cannot be formatted")));
            }
            let cell = new.written_over(old);
            if old != Some(&cell) {
                real = true;
                cells.insert(CellName::new(name), cell);
            }
        }
        Ok(real)
    }

    /// The cells of a row to write for the format, with the row `base` standing for what the row is now (the row itself, or the row a new one is a
    /// copy of).
    fn row_changes(&self, sheet: &SheetRef, kind: Kind, base: u32) -> Vec<(&'static str, New)> {
        let mut out: Vec<(&'static str, New)> = Vec::new();
        match kind {
            Kind::Run => self.run_changes(sheet, base, &mut out),
            Kind::Paragraph => self.paragraph_changes(sheet, base, &mut out),
        }
        out
    }
}

impl Work<'_, '_, '_> {
    /// The cells a bullet writes in the paragraph row `base`: `Bullet`, and the hanging form of the indents when the bullet is put on a paragraph that has
    /// none and taken off one that has exactly it.
    fn bullet_changes(&self, sheet: &SheetRef, base: u32, bullet: u8, out: &mut Vec<(&'static str, New)>) {
        let reader = self.reader;
        let at = |name: &str| row_addr("Paragraph", base, name);
        let now = reader.num(sheet, &at("Bullet"), 0.0);
        if now != f64::from(bullet) || !plain(reader, sheet, &at("Bullet")) {
            out.push(("Bullet", New::whole(u32::from(bullet))));
        }
        let (left, first) = (reader.num(sheet, &at("IndLeft"), 0.0), reader.num(sheet, &at("IndFirst"), 0.0));
        let was_bulleted = now != 0.0;
        if bullet != 0 && !was_bulleted && left == 0.0 && first == 0.0 {
            out.push(("IndLeft", New::number(HANG)));
            out.push(("IndFirst", New::number(-HANG)));
        } else if bullet == 0 && was_bulleted && left == HANG && first == -HANG {
            out.push(("IndLeft", New::whole(0)));
            out.push(("IndFirst", New::whole(0)));
        }
    }
}

impl Work<'_, '_, '_> {
    /// The Character cells of the Text dialog's boxes: `Pos`, `ColorTrans`, `FontScale`, `Letterspace` and `LangID`.
    fn dialog_run_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let f = self.f;
        for (name, default, want) in [
            ("Pos", 0.0, f.position.map(|p| f64::from(p.cell()))),
            ("ColorTrans", 0.0, f.transparency.map(|percent| percent / 100.0)),
            ("FontScale", 1.0, f.scale.map(|percent| percent / 100.0)),
            ("Letterspace", 0.0, f.spacing.map(|points| points / 72.0)),
        ] {
            if let Some(want) = want {
                self.number_change(sheet, row_addr("Character", base, name), name, default, want, out);
            }
        }
        if let Some(tag) = f.language.as_deref() {
            self.text_change(sheet, row_addr("Character", base, "LangID"), "LangID", tag, out);
        }
    }

    /// The Paragraph cells of the Text dialog's boxes: the indents, the spacing and the bullet's characters, size and text position. An indent
    /// given is the one written, over the hanging form a bullet put on in the same call brings.
    fn dialog_paragraph_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let f = self.f;
        for (name, given) in [("IndLeft", f.ind_left), ("IndFirst", f.ind_first)] {
            if let Some(inches) = given {
                out.retain(|(written, _)| *written != name);
                self.number_change(sheet, row_addr("Paragraph", base, name), name, 0.0, inches, out);
            }
        }
        for (name, default, want) in [
            ("IndRight", 0.0, f.ind_right),
            ("SpBefore", 0.0, f.space_before.map(|points| points / 72.0)),
            ("SpAfter", 0.0, f.space_after.map(|points| points / 72.0)),
            ("SpLine", -1.2, f.line.map(LineSpacing::cell)),
            ("BulletFontSize", -1.0, f.bullet_size.map(BulletSize::cell)),
            ("TextPosAfterBullet", 0.0, f.text_position),
        ] {
            if let Some(want) = want {
                self.number_change(sheet, row_addr("Paragraph", base, name), name, default, want, out);
            }
        }
        if let Some(chars) = f.bullet_chars.as_deref() {
            self.text_change(sheet, row_addr("Paragraph", base, "BulletStr"), "BulletStr", chars, out);
        }
    }

    /// Plans `want` for a number cell when it holds another number, a formula or the theme's marker.
    fn number_change(&self, sheet: &SheetRef, addr: CellAddr, name: &'static str, default: f64, want: f64, out: &mut Vec<(&'static str, New)>) {
        let now = self.reader.num(sheet, &addr, default);
        if (now - want).abs() > 1.0e-12 || !plain(self.reader, sheet, &addr) {
            out.push((name, New::number(want)));
        }
    }

    /// Plans `want` for a text cell when it holds another text, a formula or nothing (`""` stands for an empty or missing cell).
    fn text_change(&self, sheet: &SheetRef, addr: CellAddr, name: &'static str, want: &str, out: &mut Vec<(&'static str, New)>) {
        let same = match self.reader.val(sheet, &addr) {
            Val::Text(now) => &*now == want,
            Val::Missing => want.is_empty(),
            Val::Num(_) | Val::Colour(_) => false,
        };
        if !same || !plain(self.reader, sheet, &addr) {
            out.push((name, New::Value(want.to_owned())));
        }
    }

    /// Plans a number for a cell directly under the shape when it holds another. → whether a write is planned.
    fn put_number(&self, sheet: &SheetRef, addr: CellAddr, default: f64, want: f64, local: &mut Edits) -> bool {
        let now = self.reader.num(sheet, &addr, default);
        if (now - want).abs() <= 1.0e-12 && plain(self.reader, sheet, &addr) {
            return false;
        }
        local.put(self.doc, sheet, addr, &New::number(want))
    }

    /// (ours that there is no range of stops, which R6 says is the selected
    /// paragraphs or the whole block): the stops are set for the whole text, with or without a range, **in one `Tabs` row, the first the text names (row 0 when it names none),
    /// which every paragraph then names**. A text that names several rows is given the list in the first, every marker of the text is made to name it, and each other row that
    /// holds stops goes: a row of the shape's own is taken out, a row a master or a style gives is deleted here (`Del`). A text that names one row is written in place, its markers as
    /// they are. A row whose stops are already the ones asked is left as it is; any other is written whole, the stops in order of their place from `Position0`. **With no stop
    /// every row goes out** and the markers stay. `shown` is the text the shape shows and `parts` the text a range made of it, if it did; the markers are changed in the last of
    /// them (a text a master gives is then the shape's own, as a range makes it). → whether any row or marker is to change.
    fn plan_tabs(
        &self,
        sheet: &SheetRef,
        stops: &[TabStop],
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        self.plan_tabs_sorted(sheet, &sorted_stops("tabs", stops)?, shown, parts, local)
    }

    /// [`Work::plan_tabs`] for the stops `wanted` already checked and in order of their place.
    fn plan_tabs_sorted(
        &self,
        sheet: &SheetRef,
        wanted: &[TabStop],
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let current: &[TextPart] = parts.as_deref().unwrap_or(shown);
        let rows = tab_rows(current);
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let mut real = false;
        for (n, ix) in rows.iter().enumerate() {
            let now = read_stops(self.reader, sheet, *ix);
            // The first row takes the list; with no list every row goes out, and with one every other row that holds stops does.
            let want: &[TabStop] = if n == 0 { wanted } else { &[] };
            real |= self.plan_tab_row(sheet, *ix, &now, want, local);
        }
        if rows.len() > 1 && !wanted.is_empty() {
            let Some(first) = rows.first().copied() else { return Ok(real) };
            let mut folded: Vec<TextPart> = current.to_vec();
            for part in &mut folded {
                if let TextPart::Tp(ix) = part {
                    *ix = first;
                }
            }
            *parts = Some(folded);
            real = true;
        }
        Ok(real)
    }

    /// The shape's own stops, those of the first `Tabs` row its text names, take the slot
    /// change of the dialog's list ([`apply_slots`]), and the result is written as the whole list of the text, one row (the other rows go out, every marker names the first). A row that
    /// names more stops than are read refuses the command in words that name the shape, so that nothing is changed (a file's row would lose the others). → whether any row or marker is to change.
    fn plan_tabs_slots(
        &self,
        at: &ShapeRef,
        sheet: &SheetRef,
        slots: &TabSlots,
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let current: &[TextPart] = parts.as_deref().unwrap_or(shown);
        let rows = tab_rows(current);
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let (own, more) = rows.first().map_or((Vec::new(), false), |first| read_row_stops(self.reader, sheet, *first));
        let wanted = apply_slots(&own, slots);
        if more || wanted.len() > MAX_TAB_STOPS {
            let id = self.doc.shape(at).map_or(0, |shape| shape.id);
            return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
        }
        self.plan_tabs_sorted(sheet, &wanted, shown, parts, local)
    }

    /// Each `Tabs` row the shape's text names keeps its stops and
    /// gains `stops`, one at a place the row holds taking that stop's place (ours: no place holds two stops). A row that would then hold more than 60 stops refuses
    /// the whole command, in words that name the shape (ours: nothing of it), so that nothing is changed. → whether any row is to change.
    fn plan_tabs_add(&self, at: &ShapeRef, sheet: &SheetRef, stops: &[TabStop], local: &mut Edits) -> Result<bool, Problem> {
        let added = sorted_stops("tabs_add", stops)?;
        if added.is_empty() {
            return Ok(false);
        }
        let mut real = false;
        for ix in self.tab_rows_of(at)? {
            let (now, more) = read_row_stops(self.reader, sheet, ix);
            let mut wanted: Vec<TabStop> =
                now.iter().copied().filter(|held| !added.iter().any(|new| same_place(new.position, held.position))).collect();
            wanted.extend_from_slice(&added);
            // A file's row with more stops than are read would lose the others when written again.
            if more || wanted.len() > MAX_TAB_STOPS {
                let id = self.doc.shape(at).map_or(0, |shape| shape.id);
                return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
            }
            wanted.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
            real |= self.plan_tab_row(sheet, ix, &now, &wanted, local);
        }
        Ok(real)
    }

    /// The `Tabs` rows the markers of a shape's text name, each once (row 0 when it names none).
    fn tab_rows_of(&self, at: &ShapeRef) -> Result<Vec<u32>, Problem> {
        let rows = tab_rows(&shown_parts(self.doc, at));
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        Ok(rows)
    }

    /// Plans the row `ix`, which holds `now`, to hold `wanted`, the stops in order of their place. → whether it is to change.
    fn plan_tab_row(&self, sheet: &SheetRef, ix: u32, now: &[TabStop], wanted: &[TabStop], local: &mut Edits) -> bool {
        if now.len() == wanted.len() && now.iter().zip(wanted).all(|(a, b)| a.align == b.align && (a.position - b.position).abs() <= 1.0e-12) {
            return false;
        }
        if wanted.is_empty() {
            let given = (0..MAX_TAB_STOPS).any(|j| self.reader.res.inherits(sheet, &row_addr("Tabs", ix, &format!("Position{j}"))));
            if given {
                local.set_deleted_row(sheet, "Tabs", ix);
            } else {
                local.remove_row(sheet, "Tabs", ix);
            }
            return true;
        }
        // A row of a map of its own, which the model's writer puts in (`Edits::apply`): no node moves here.
        let cells = cells_of(wanted.iter().enumerate().flat_map(|(j, stop)| {
            [
                (CellName::new(&format!("Position{j}")), New::number(stop.position).written_over(None)),
                (CellName::new(&format!("Alignment{j}")), New::whole(stop.align.cell()).written_over(None)),
            ]
        }));
        local.set_revived_row(sheet, "Tabs", ix, cells.into());
        true
    }
}

/// A range must be of the characters there are: `start` not above `end`, and `end` not past the `total` (fields are not counted). Every command that
/// takes a range (`text.format`, and `shape.formatting` with `start` and `end`) refuses a bad one in these words, with the document untouched.
pub(in crate::formatting) fn check_range(start: usize, end: usize, total: usize) -> Result<(), Problem> {
    if start > end || end > total {
        return Err(Problem::bad(format!(
            "the range {start} to {end} is not within the text, which has {total} characters (fields are not counted); `start` must not be more than `end`"
        )));
    }
    Ok(())
}

/// How many characters a text holds.
pub(in crate::formatting) fn total_chars(parts: &[TextPart]) -> usize {
    parts.iter().map(|p| if let TextPart::Chars(s) = p { s.chars().count() } else { 0 }).fold(0, usize::saturating_add)
}

/// Where a step of Decrease or Increase Indent takes an `IndLeft` of `now` inches, or `None` when it stays: an indent that is no number, one of `MAX_INDENT` or more that
/// is increased, one of 0 or less that is decreased, and **one so large that a quarter inch does not move it** (past about 2^51 inches, and past half the largest number, where its
/// count of quarter inches is no number).
pub(crate) fn indent_to(now: f64, step: Indent) -> Option<f64> {
    // A little under a whole number of steps is that number, so that 0.25 stepped down is 0 and not 0.25 less a hair.
    const FUZZ: f64 = 1.0e-9;
    if !now.is_finite() {
        return None;
    }
    let to = match step {
        Indent::Increase if now < MAX_INDENT => Some((((now / INDENT_STEP + FUZZ).floor() + 1.0) * INDENT_STEP).min(MAX_INDENT)),
        Indent::Decrease if now > FUZZ => Some((((now / INDENT_STEP - FUZZ).ceil() - 1.0) * INDENT_STEP).max(0.0)),
        _ => None,
    };
    to.filter(|to| to.is_finite() && *to != now)
}

/// Whether a cell holds a plain number or nothing: no formula, and not the theme's marker.
fn plain(reader: &Reader<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let Some(found) = reader.res.resolve(sheet, addr) else { return true };
    let formula = found.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)));
    let marker = found.value.cell.and_then(|c| c.value.as_ref()).is_some_and(|v| v.reading() == Reading::Themed);
    !formula && !marker
}

/// The names of the cells a format writes.
fn touched(kind: Kind, f: &TextFormat) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    match kind {
        Kind::Run => {
            if f.font.is_some() {
                out.push("Font");
            }
            if f.size.is_some() {
                out.push("Size");
            }
            if f.bold.is_some() || f.italic.is_some() || f.underline.is_some() || f.case.is_some() {
                out.push("Style");
            }
            if f.case.is_some() {
                out.push("Case");
            }
            if f.strike.is_some() {
                out.push("Strikethru");
            }
            if f.color.is_some() {
                out.push("Color");
            }
            for (name, given) in [
                ("Pos", f.position.is_some()),
                ("LangID", f.language.is_some()),
                ("ColorTrans", f.transparency.is_some()),
                ("FontScale", f.scale.is_some()),
                ("Letterspace", f.spacing.is_some()),
            ] {
                if given {
                    out.push(name);
                }
            }
        }
        Kind::Paragraph => {
            if f.align.is_some() {
                out.push("HorzAlign");
            }
            if f.bullet.is_some() {
                out.extend(["Bullet", "IndLeft", "IndFirst"]);
            }
            if f.indent.is_some() && f.bullet.is_none() {
                out.push("IndLeft");
            }
            if f.direction.is_some() {
                out.push("Flags");
            }
            for (name, given) in [
                ("IndLeft", f.ind_left.is_some()),
                ("IndFirst", f.ind_first.is_some()),
                ("IndRight", f.ind_right.is_some()),
                ("SpBefore", f.space_before.is_some()),
                ("SpAfter", f.space_after.is_some()),
                ("SpLine", f.line.is_some()),
                ("BulletStr", f.bullet_chars.is_some()),
                ("BulletFontSize", f.bullet_size.is_some()),
                ("TextPosAfterBullet", f.text_position.is_some()),
            ] {
                if given && !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

/// What a cell holds for a row that resolves to nothing there: the cell's own default.
fn default_text(name: &str) -> Option<String> {
    match name {
        "Font" | "Style" | "Strikethru" | "Color" => Some("0".to_owned()),
        "Size" => Value::from_number(1.0 / 6.0).map(|v| v.text().to_owned()),
        "HorzAlign" => Some("1".to_owned()),
        "Case" | "Bullet" | "IndLeft" | "IndFirst" | "Flags" => Some("0".to_owned()),
        "Pos" | "ColorTrans" | "Letterspace" | "IndRight" | "SpBefore" | "SpAfter" | "TextPosAfterBullet" => Some("0".to_owned()),
        "FontScale" => Some("1".to_owned()),
        "SpLine" => Some("-1.2".to_owned()),
        "BulletFontSize" => Some("-1".to_owned()),
        "BulletStr" => Some(String::new()),
        _ => None,
    }
}

/// A row written whole holds every cell the command writes, with what its source row resolves to there (the cell's own default
/// when that is nothing). A reader that carries a cell from one run to the next one that does not hold it, as LibreOffice does, then shows the
/// row as it is, and not as the run before it, which is the one the command changed.
fn fill_touched(reader: &Reader<'_, '_>, sheet: &SheetRef, kind: Kind, source: u32, names: &[&'static str], cells: &mut BTreeMap<CellName, Cell>) {
    for name in names {
        if cells.contains_key(*name) {
            continue;
        }
        let text = match reader.val(sheet, &row_addr(kind.section(), source, name)) {
            Val::Num(n) => Value::from_number(n).map(|v| v.text().to_owned()),
            Val::Colour(c) => Some(c.hex()),
            Val::Text(t) => Some(t.to_string()),
            Val::Missing => default_text(name),
        };
        if let Some(text) = text {
            cells.insert(CellName::new(name), Cell::constant(Value::from_text(&text)));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/text/work/tests.rs"]
mod tests;
