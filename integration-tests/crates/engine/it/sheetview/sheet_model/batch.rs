//! `sheet.set_cells` in the sequences: many writes in one call, some of them to one cell.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{BAD_TEXT, Base, Event, Form, Run, Txt, Which, note};

impl Run {
    /// `sheet.set_cells`: writes planned one after the other on a copy of the model, the call all or nothing; the bad last write makes the whole call refused. A call is a step when a cell it
    /// wrote is not as it was before the call, whatever it held between.
    pub(super) fn batch(&mut self, writes: &[(u8, u8, Form)], bad_last: bool) -> Result<(), String> {
        let start = self.model.clone();
        let mut items: Vec<Value> = Vec::new();
        // The number that stands in each cell this call wrote, which a clear keeps. A number is in its cell as soon as it is written; a formula is worked out once, at the end of the call,
        // and until then its cell holds the number it held before.
        let mut standing: BTreeMap<(Which, String), Option<i64>> = BTreeMap::new();
        for (sheet, row, form) in writes {
            let candidates = self.with_rows();
            let Some(w) = candidates.get(usize::from(*sheet) % candidates.len().max(1)).copied() else { break };
            let rows = self.model.user(w);
            let Some(held) = rows.get(usize::from(*row) % rows.len().max(1)) else { break };
            let (name, was) = (held.name.clone(), held.txt.value());
            let Some((text, mut txt, reads)) = self.plan(w, &name, form)? else { continue };
            let stands = standing.entry((w, name.clone())).or_insert(was);
            match &mut txt {
                Txt::Const(n) => *stands = Some(*n),
                Txt::Cleared(kept) => *kept = *stands,
                Txt::Formula(_) | Txt::Reader(_) | Txt::Free => {}
            }
            let mut item = w.with(json!({"cell": format!("User.{name}.Value"), "formula": text}));
            if let Some(map) = item.as_object_mut() {
                map.insert("force".into(), json!(false));
            }
            items.push(item);
            self.model.put(w, &name, txt, reads);
        }
        if bad_last {
            items.push(Which::Document.with(json!({"cell": "User.Alpha.Value", "formula": BAD_TEXT[items.len() % BAD_TEXT.len()]})));
        }
        if items.is_empty() {
            self.model = start;
            return Ok(());
        }
        let called = self.call("sheet.set_cells", json!({"writes": items}))?;
        if bad_last {
            self.model = start;
            return match called.answer {
                Err(e) if e.to_string().contains("write ") => Ok(()),
                other => Err(format!("a batch with a bad last write: {other:?}")),
            };
        }
        let answer = called.answer.as_ref().map_err(|e| format!("a batch of {} writes refused: {e}", items.len()))?;
        let changed = self.model != start;
        if called.stepped != changed {
            return Err(format!("a batch ({}) made a step: {}; the model expects {changed}: {answer}", items.len(), called.stepped));
        }
        note(Event::Batch);
        for (w, name) in standing.keys() {
            self.learn_kept(*w, name)?;
        }
        self.commit(&called);
        Ok(())
    }

    /// A cell cleared while it held a formula keeps the formula's value, which only the evaluator knows: the model takes it from the cell, and holds the cell to it from then on.
    pub(super) fn learn_kept(&mut self, w: Which, name: &str) -> Result<(), String> {
        if self.model.row(w, name).is_none_or(|row| row.txt != Txt::Cleared(None)) {
            return Ok(());
        }
        let cell = self.query("sheet.cell", w.with(json!({"cell": format!("User.{name}.Value")})))?;
        let kept = cell["value"].as_f64().and_then(|value| value.to_string().parse().ok());
        self.model.put(w, name, Txt::Cleared(kept), Vec::new());
        Ok(())
    }
}

/// A call that writes one cell more than once, the last time with an empty text, is a step only when another number stands in the cell at its end. The step and the number are given here, not
/// worked out by the model, which must agree.
#[test]
fn a_call_that_ends_with_a_clear_is_a_step_when_another_number_stands() {
    let plus_seven = Form::Cell { sheet: 0, row: 1, times: false, by: 7, alone: false };
    let (clear, zero, five) = (Form::Clear, Form::Const(0), Form::Const(5));
    // What the cell holds before the call, the writes of the call, whether it is a step, and the number that stands at its end.
    let cases = [
        (&zero, vec![&clear, &clear], true, 0.0),
        (&zero, vec![&plus_seven, &clear], true, 0.0),
        (&clear, vec![&clear, &clear], false, 0.0),
        (&clear, vec![&plus_seven, &clear], false, 0.0),
        (&clear, vec![&zero, &clear], false, 0.0),
        (&clear, vec![&five, &clear], true, 5.0),
        (&clear, vec![&five, &plus_seven, &clear], true, 5.0),
        (&clear, vec![&five, &clear, &zero, &clear], false, 0.0),
        (&plus_seven, vec![&clear, &clear], true, 7.0),
        (&plus_seven, vec![&five, &clear], true, 5.0),
    ];
    for (before, writes, step, number) in cases {
        let what = format!("{writes:?} over {before:?}");
        let mut run = Run::new(Base { pages: 1, shapes: 1, instance: false });
        let w = Which::Page(1);
        run.add_section(w, false).unwrap();
        run.add_row(w, false, 0, None).unwrap();
        run.set(0, 0, before).unwrap();
        let at = run.at;
        let writes: Vec<(u8, u8, Form)> = writes.into_iter().map(|form| (0, 0, form.clone())).collect();
        run.batch(&writes, false).unwrap_or_else(|why| panic!("{what}: {why}"));
        assert_eq!(run.at - at, usize::from(step), "{what}: the steps the call made");
        let cell = run.query("sheet.cell", w.with(json!({"cell": "User.Row_1.Value"}))).unwrap();
        assert_eq!((cell["formula"].as_str(), cell["value"].as_f64()), (Some("No Formula"), Some(number)), "{what}: the cell");
        run.verify().unwrap_or_else(|why| panic!("{what}: {why}"));
    }
}

/// The value a cleared formula leaves in its cell is known to the model: a later call that puts the same number there and clears the cell is no step.
#[test]
fn the_number_a_cleared_formula_leaves_is_the_one_a_later_call_is_held_to() {
    for (number, step) in [(7, false), (8, true)] {
        let mut run = Run::new(Base { pages: 1, shapes: 1, instance: false });
        let w = Which::Page(1);
        run.add_section(w, false).unwrap();
        run.add_row(w, false, 0, None).unwrap();
        run.set(0, 0, &Form::Cell { sheet: 0, row: 1, times: false, by: 7, alone: false }).unwrap();
        run.set(0, 0, &Form::Clear).unwrap();
        assert_eq!(run.model.row(w, "Row_1").map(|row| row.txt.clone()), Some(Txt::Cleared(Some(7))));
        let at = run.at;
        run.batch(&[(0, 0, Form::Const(number)), (0, 0, Form::Clear)], false).unwrap();
        assert_eq!(run.at - at, usize::from(step), "{number} and a clear over 7, cleared");
    }
}
