use std::cell::Cell;

use super::*;

use diacraft_engine::draw::Op;

use crate::features::operations::{OPERATIONS, Verdict, command_of, dialog_of, op_of_enabled_command};

fn op_of_command(id: &str) -> Option<Op> {
    OPERATIONS.into_iter().find(|op| command_of(*op) == id)
}

#[test]
fn each_window_command_names_its_operation_and_its_engine_command() {
    for op in OPERATIONS {
        assert_eq!(op_of_command(command_of(op)), Some(op));
        assert!(command_of(op).starts_with("operations."), "{}", command_of(op));
        assert!(op.id().starts_with("shape."), "{}", op.id());
    }
    assert_eq!(op_of_command("shape.union"), None, "the engine's own id is not the window's");
    assert_eq!(op_of_command("operations.join"), Some(Op::Join));
    assert_eq!(op_of_command("operations.trim"), Some(Op::Trim));
    assert_eq!(op_of_command("operations.offset"), Some(Op::Offset));
    assert_eq!(op_of_command("operations.fitCurve"), Some(Op::FitCurve));
    assert_eq!(op_of_command("shape.fit_curve"), None, "the engine's own id is not the window's");
    // The dialogs share the verdict of the operation they run, and are no operation's command.
    assert_eq!(op_of_command("operations.offsetDialog"), None);
    assert_eq!(op_of_enabled_command("operations.offsetDialog"), Some(Op::Offset));
    assert_eq!(op_of_enabled_command("operations.fitCurveDialog"), Some(Op::FitCurve));
    assert_eq!(op_of_enabled_command("operations.union"), Some(Op::Union));
    assert_eq!(op_of_enabled_command("window.zoomDialog"), None);
    assert_eq!(dialog_of(Op::Union), None);
    let mut slots: Vec<usize> = OPERATIONS.iter().map(|op| slot(*op)).collect();
    slots.sort_unstable();
    assert_eq!(slots, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn an_answer_is_kept_for_its_drawing_revision_page_and_selection_and_asked_again_for_any_other() {
    let state = OpsState::default();
    let asked = Cell::new(0);
    let ask = |verdict: Verdict| {
        asked.set(asked.get() + 1);
        verdict
    };
    let key = (3, 1, 1);
    assert_eq!(state.answer(key, &[1, 2], Op::Union, || ask(Ok(()))), Ok(()));
    assert_eq!(state.answer(key, &[1, 2], Op::Union, || ask(Err("changed".into()))), Ok(()), "kept");
    assert_eq!(asked.get(), 1);
    // Another operation on the same selection is its own question, and is kept beside the first.
    assert_eq!(state.answer(key, &[1, 2], Op::Subtract, || ask(Err("no".into()))), Err("no".to_owned()));
    assert_eq!(state.answer(key, &[1, 2], Op::Union, || ask(Err("changed".into()))), Ok(()), "the first is still there");
    assert_eq!(asked.get(), 2);
    // The revision, the page, the drawing's generation and the shapes (and their order) each make it a new question.
    for (other, ids) in [((3, 2, 1), [1, 2]), ((3, 1, 2), [1, 2]), ((4, 1, 1), [1, 2]), ((3, 1, 1), [2, 1]), ((3, 1, 1), [1, 3])] {
        let before = asked.get();
        assert_eq!(state.answer(other, &ids, Op::Union, || ask(Err("new".into()))), Err("new".to_owned()), "{other:?} {ids:?}");
        // **A new key's answer is kept in turn**: asked again it is not asked, and is the answer given (an entry that kept the new answers under the old key
        // would ask each time).
        assert_eq!(state.answer(other, &ids, Op::Union, || ask(Err("again".into()))), Err("new".to_owned()), "{other:?} {ids:?} again");
        assert_eq!(state.answer(other, &ids, Op::Union, || ask(Err("and again".into()))), Err("new".to_owned()), "{other:?} {ids:?} a third time");
        assert_eq!(asked.get(), before + 1, "{other:?} {ids:?} was asked more than once");
    }
}

#[test]
fn a_selection_gone_back_to_is_asked_again_and_never_answered_with_another_selections_answer() {
    let state = OpsState::default();
    let key = (1, 1, 1);
    assert_eq!(state.answer(key, &[1], Op::Union, || Err("one shape".into())), Err("one shape".to_owned()));
    assert_eq!(state.answer(key, &[1, 2], Op::Union, || Ok(())), Ok(()));
    assert_eq!(state.answer(key, &[1], Op::Union, || Err("one shape, asked again".into())), Err("one shape, asked again".to_owned()));
    assert_eq!(state.answer(key, &[1], Op::Union, || Ok(())), Err("one shape, asked again".to_owned()), "and kept");
}
