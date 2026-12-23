//! The preview of a command on a copy of the drawing: the copy is the drawing the press makes, and the session is as it was.

use std::sync::Arc;

use diacraft_engine::theme::{MAX_PREVIEW_SHAPES, PreviewRequest};
use diacraft_engine::{CommandPreview, PreviewAsk, PreviewWork, Session};
use serde_json::{Value, json};

use crate::draw::relayout::relayout::{join, squares, us_page};
use crate::draw::shapes::edit::doc;
use crate::{run, snapshot};

/// Three squares joined in a chain, each a little lower than the one before and across from it, so that every command has something to move.
fn chain() -> (Session, Vec<u32>) {
    let mut s = us_page(0.5);
    let ids = squares(&mut s, &[(2.0, 6.0), (5.0, 5.4), (8.3, 4.9)], 1.0);
    join(&mut s, ids[0], ids[1]);
    join(&mut s, ids[1], ids[2]);
    (s, ids)
}

fn shown(s: &Session, id: &str, params: &Value) -> diacraft_engine::doc::Document {
    match s.preview_command(1, id, params) {
        Ok(CommandPreview::Shown(made)) => *made,
        other => panic!("{id} {params}: no preview: {other:?}"),
    }
}

/// The preview of `id` is the drawing the press makes, and making it changed nothing of the session: no revision, no undo step, the redo list kept, no journal entry.
fn preview_is_the_press(s: &mut Session, id: &str, params: Value) {
    let before = snapshot(s);
    let made = shown(s, id, &params);
    assert_eq!(snapshot(s), before, "{id}: the preview changed the session");
    let (was_dirty, revision) = (s.is_dirty(), s.revision());
    run(s, id, params.clone());
    assert_eq!(doc(s), &made, "{id} {params}: the preview is not what the press makes");
    // A press that left the drawing as it was made no step: there is none to take back.
    if s.revision() != revision {
        run(s, "edit.undo", json!({}));
    }
    assert_eq!(s.is_dirty(), was_dirty);
}

#[test]
fn a_preview_of_each_command_is_the_drawing_the_press_makes() {
    let (mut s, ids) = chain();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let cases = [
        ("shape.align", json!({"ids": ids, "how": "left", "page": 1})),
        ("shape.distribute", json!({"ids": ids, "how": "center", "page": 1})),
        ("shape.autospace", json!({"page": 1})),
        ("shape.autoalign", json!({"page": 1})),
        ("shape.autoalign_space", json!({"page": 1})),
        ("shape.quick_style", json!({"ids": ids, "page": 1, "row": 2, "column": 3})),
        ("container.add", json!({"page": 1, "ids": ids, "style": "frame"})),
        ("callout.insert", json!({"page": 1, "ids": [ids[0]], "style": "box_line"})),
        ("page.relayout", json!({"page": 1, "style": "flowchart", "direction": "left_to_right"})),
    ];
    for (id, params) in cases {
        preview_is_the_press(&mut s, id, params);
    }
}

#[test]
fn a_container_changed_of_look_is_previewed_as_the_press_changes_it() {
    let (mut s, ids) = chain();
    let made = run(&mut s, "container.add", json!({"page": 1, "ids": [ids[0]]}));
    let frame = made["id"].as_u64().unwrap();
    preview_is_the_press(&mut s, "container.style", json!({"page": 1, "ids": [frame], "style": "tint"}));
}

#[test]
fn the_shape_a_preview_adds_takes_the_id_the_press_gives_it_after_an_undone_add() {
    // An `ID` that has been a shape's is not given again: the copy counts from the same mark, so the preview's callout has the id the press's has.
    let (mut s, ids) = chain();
    run(&mut s, "callout.insert", json!({"page": 1, "ids": [ids[0]], "style": "box_line"}));
    run(&mut s, "edit.undo", json!({}));
    preview_is_the_press(&mut s, "callout.insert", json!({"page": 1, "ids": [ids[1]], "style": "box_line"}));
}

#[test]
fn a_preview_keeps_the_redo_list() {
    let (mut s, ids) = chain();
    run(&mut s, "shape.align", json!({"ids": ids, "how": "top"}));
    run(&mut s, "edit.undo", json!({}));
    let before = snapshot(&s);
    assert_eq!(before.redo_steps, 1);
    shown(&s, "shape.align", &json!({"ids": ids, "how": "left"}));
    assert_eq!(snapshot(&s), before);
}

#[test]
fn what_a_press_would_refuse_is_refused_and_a_command_that_does_not_preview_is_not_run() {
    let (s, ids) = chain();
    let before = snapshot(&s);
    assert!(s.preview_command(1, "shape.align", &json!({"ids": [999_999], "how": "left"})).is_err());
    assert!(s.preview_command(1, "shape.align", &json!({"ids": ids, "how": "sideways"})).is_err());
    for id in ["shape.drop", "shape.delete", "file.new", "file.open", "file.save", "shape.duplicate", "command.batch", "edit.undo", "no.such"] {
        let e = s.preview_command(1, id, &json!({})).expect_err(id).to_string();
        assert!(e.contains("no preview"), "{id}: {e}");
    }
    assert!(s.preview_command(7, "shape.align", &json!({"ids": ids, "how": "left"})).is_err(), "no such page");
    assert_eq!(snapshot(&s), before);
    assert!(Session::new().preview_command(1, "shape.align", &json!({})).is_err(), "no drawing");
}

/// A page of `n` rectangles that all differ from one model only in their id.
fn page_of(n: usize) -> Session {
    let mut s = crate::blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    s.edit("build", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut shapes: Vec<Arc<diacraft_doc::Shape>> = page.shapes.iter().cloned().collect();
        let model = Arc::clone(&shapes[0]);
        for k in 1..u32::try_from(n).unwrap() {
            let mut shape = (*model).clone();
            shape.id = 100 + k;
            shapes.push(Arc::new(shape));
        }
        page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
        Ok(())
    })
    .unwrap();
    s
}

fn ids_of(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[test]
fn a_page_of_more_shapes_than_a_preview_is_made_for_is_said_too_large_and_the_page_at_the_cap_is_previewed() {
    let at_the_cap = page_of(MAX_PREVIEW_SHAPES);
    let ids = ids_of(&at_the_cap);
    shown(&at_the_cap, "shape.align", &json!({"ids": [ids[0], ids[1]], "how": "left"}));

    let past = page_of(MAX_PREVIEW_SHAPES + 1);
    let before = snapshot(&past);
    let ids = ids_of(&past);
    match past.preview_command(1, "shape.align", &json!({"ids": [ids[0], ids[1]], "how": "left"})) {
        Ok(CommandPreview::TooLarge(words)) => assert!(words.contains(&MAX_PREVIEW_SHAPES.to_string()) && words.contains("press it"), "{words}"),
        other => panic!("a page past the cap was previewed: {other:?}"),
    }
    assert_eq!(snapshot(&past), before);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's shape index is taken modulo 30, exact in f64")]
fn a_page_whose_recalculation_passes_the_previews_steps_is_said_too_large() {
    // Under the cap of shapes, past the budget of steps: many cells that read the place of each shape, which the align moves.
    let mut s = page_of(1_000);
    s.edit("heavy", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut shapes: Vec<Arc<diacraft_doc::Shape>> = page.shapes.iter().cloned().collect();
        for (n, shape) in shapes.iter_mut().enumerate() {
            let shape = Arc::make_mut(shape);
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.cells.insert(
                diacraft_doc::CellName::new("PinX"),
                diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&format!("{}", 1.0 + (n % 30) as f64 * 0.3))),
            );
            for k in 0..600 {
                sheet.cells.insert(
                    diacraft_doc::CellName::new(&format!("Prop.Heavy{k}")),
                    diacraft_doc::Cell::with_formula("PinX*Width+PinY*Height+1", None),
                );
            }
        }
        page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let ids = ids_of(&s);
    match s.preview_command(1, "shape.align", &json!({"ids": ids, "how": "left"})) {
        Ok(CommandPreview::TooLarge(words)) => assert!(words.contains("too large to preview") && words.contains("press it"), "{words}"),
        other => panic!("previewed past the steps: {other:?}"),
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_preview_made_ready_runs_on_another_thread_and_is_the_drawing_as_it_was_when_asked_for() {
    fn needs_send<T: Send>() {}
    needs_send::<PreviewWork>();
    let (mut s, ids) = chain();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let params = json!({"ids": ids, "how": "left", "page": 1});
    let asked_for = shown(&s, "shape.align", &params);
    let work = s.prepare_preview(1, PreviewAsk::Command { id: "shape.align", params: &params }).expect("a preview");
    // The session goes on while the work is on its way: an edit of its own, which the preview is not of.
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shape.align", json!({"ids": ids, "how": "top", "page": 1}));
    let made = std::thread::spawn(move || work.run()).join().expect("the thread ended").expect("the preview was made");
    assert_eq!(made, asked_for, "the work is of the drawing as it was when it was prepared");
    assert_ne!(&made, doc(&s));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "only the edit of the session is a step");
}

#[test]
fn a_theme_preview_made_ready_is_the_theme_the_session_previews() {
    let (s, _) = chain();
    let request = PreviewRequest::Theme { id: "tidepool".to_owned(), variant: 1 };
    let asked_for = s.preview_theme(1, &request).expect("a theme preview").document;
    let work = s.prepare_preview(1, PreviewAsk::Theme(&request)).expect("a preview");
    let made = std::thread::spawn(move || work.run()).join().expect("the thread ended").expect("the preview was made");
    assert_eq!(made, asked_for);
    assert_ne!(&made, doc(&s), "the theme changed the page");
}

#[test]
fn a_preview_refused_while_it_is_made_ready_says_why_in_words_and_says_nothing_where_a_press_would_refuse() {
    let (s, ids) = chain();
    let silent = |id: &str, params: serde_json::Value| match s.prepare_preview(1, PreviewAsk::Command { id, params: &params }) {
        Err(words) => words,
        Ok(_) => panic!("{id} {params}: a preview was made ready"),
    };
    assert_eq!(silent("shape.drop", json!({})), "", "a command that has no preview");
    assert_eq!(
        Session::new().prepare_preview(1, PreviewAsk::Command { id: "shape.align", params: &json!({}) }).err().as_deref(),
        Some(""),
        "no drawing"
    );
    assert_eq!(
        s.prepare_preview(7, PreviewAsk::Command { id: "shape.align", params: &json!({"ids": ids}) }).err().as_deref(),
        Some(""),
        "no such page"
    );
    let unknown = PreviewRequest::Theme { id: "no_such_theme".to_owned(), variant: 0 };
    let words = s.prepare_preview(1, PreviewAsk::Theme(&unknown)).err().expect("a refusal");
    assert!(!words.is_empty(), "a theme the catalogue lacks is said");
    let past = page_of(MAX_PREVIEW_SHAPES + 1);
    let words =
        past.prepare_preview(1, PreviewAsk::Command { id: "shape.align", params: &json!({"ids": [1, 2], "how": "left"}) }).err().expect("a refusal");
    assert!(words.contains("press it"), "{words}");
    let theme = PreviewRequest::Theme { id: "tidepool".to_owned(), variant: 0 };
    let words = past.prepare_preview(1, PreviewAsk::Theme(&theme)).err().expect("a refusal");
    assert!(words.contains(&MAX_PREVIEW_SHAPES.to_string()), "{words}");
}
