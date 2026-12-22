//! A recalculation past its steps of the evaluator, as a caller reads it: the words of each refusal, and which of them a preview answers in its own. Each case enters a budget of no steps
//! ([`SharedSteps`], which every commit of the call draws on), so that nothing is timed and nothing is large.

use std::sync::Arc;

use diacraft_calc::Budget;
use serde_json::{Value, json};

use super::*;
use crate::calc_index::SharedSteps;
use crate::theme::PreviewRequest;

/// What a command and a theme are told of a page too large to preview.
const PREVIEW_WORDS: &str = "the page is too large to preview in the time a preview may take: press it to see it";

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

fn drawing() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

fn rectangle(s: &mut Session, x: f64, y: f64) -> u64 {
    run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap()
}

/// Two rectangles joined by a connector, so that moving one has cells to work out. → the drawing and the rectangles' `ID`s.
fn joined() -> (Session, [u64; 2]) {
    let mut s = drawing();
    let ids = [rectangle(&mut s, 2.0, 2.0), rectangle(&mut s, 7.0, 4.0)];
    run(&mut s, "connector.add", json!({"page": 1, "from": {"id": ids[0]}, "to": {"id": ids[1]}}));
    (s, ids)
}

#[test]
fn a_command_past_its_steps_is_refused_in_words_and_its_preview_says_the_page_is_too_large() {
    let (mut s, ids) = joined();
    let align = json!({"ids": ids, "how": "left", "page": 1});
    let _steps = SharedSteps::enter(0);
    match s.preview_command(1, "shape.align", &align) {
        Ok(CommandPreview::TooLarge(words)) => assert_eq!(words, PREVIEW_WORDS),
        other => panic!("previewed past the steps: {other:?}"),
    }
    let refused = s.execute("shape.align", &align).unwrap_err();
    assert_eq!(refused.to_string(), "`shape.align` failed: the page is too large to recalculate");
    assert!(matches!(refused, EngineError::PastSteps { .. }), "{refused:?}");
    assert!(matches!(refused.without_past_steps(), EngineError::Failed { .. }));
}

#[test]
fn a_theme_preview_past_its_steps_says_the_pages_are_too_large() {
    let (s, _) = joined();
    let _steps = SharedSteps::enter(0);
    let request = PreviewRequest::Theme { id: "tidepool".to_owned(), variant: 0 };
    let Err(refused) = s.preview_theme(1, &request) else { panic!("themed past the steps") };
    assert_eq!(
        refused.to_string(),
        "`theme.preview` failed: the pages are too large to preview in the time a preview may take: apply the theme to see it"
    );
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
}

#[test]
fn a_cell_written_past_its_steps_says_the_page_is_too_large_to_work_out_again() {
    let mut s = drawing();
    let a = rectangle(&mut s, 2.0, 2.0);
    let _steps = SharedSteps::enter(0);
    let refused = s.execute("sheet.set_cell", &json!({"page": 1, "id": a, "cell": "Width", "formula": "1+1"})).unwrap_err();
    let steps = Budget::DEFAULT_STEPS;
    assert_eq!(
        refused.to_string(),
        format!(
            "`sheet.set_cell` failed: the page 1 is too large to work out again after this edit, with the pages the edit reaches (they share {steps} steps of the evaluator): nothing was changed"
        )
    );
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
}

#[test]
fn a_page_renamed_past_its_steps_says_the_cells_that_read_pages_are_too_large() {
    let mut s = drawing();
    let a = rectangle(&mut s, 2.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": a, "cell": "Width", "formula": "LEN(PAGENAME())"}));
    let _steps = SharedSteps::enter(0);
    let refused = s.execute("page.rename", &json!({"id": 1, "name": "Plan"})).unwrap_err();
    let steps = Budget::DEFAULT_STEPS;
    assert_eq!(
        refused.to_string(),
        format!(
            "`page.rename` failed: the cells that read pages are too large to work out again after this change to the pages (they share {steps} steps of the evaluator): nothing was changed"
        )
    );
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
}

#[test]
fn a_master_renamed_past_its_steps_says_the_cells_that_read_it_are_too_large() {
    let mut s = drawing();
    let a = rectangle(&mut s, 2.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": a, "cell": "Width", "formula": "10-LEN(MASTERNAME())"}));
    let _steps = SharedSteps::enter(0);
    let refused = s
        .edit("Rename master", |doc| {
            let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
            master.name = Some(Arc::from("Gauge"));
            master.name_u = Some(Arc::from("Gauge"));
            Ok(())
        })
        .unwrap_err();
    let steps = Budget::DEFAULT_STEPS;
    assert_eq!(
        refused.to_string(),
        format!(
            "`Rename master` failed: the cells that read masters and styles by name are too large to work out again after this change (they share {steps} steps of the evaluator): nothing was changed"
        )
    );
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
}

#[test]
fn a_cell_of_the_document_written_past_its_steps_says_the_sheet_is_too_large() {
    let mut s = drawing();
    run(&mut s, "sheet.add_section", json!({"document": true, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"document": true, "section": "User", "name": "Rate"}));
    let _steps = SharedSteps::enter(0);
    let refused = s.execute("sheet.set_cell", &json!({"document": true, "cell": "User.Rate", "formula": "3+4"})).unwrap_err();
    assert_eq!(refused.to_string(), "`sheet.set_cell` failed: the sheet is too large to work out again after this edit: nothing was changed");
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
}
