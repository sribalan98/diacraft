use diacraft_engine::OpenProblem;

use super::*;
use crate::convert::MOST_WORDS;

#[test]
fn half_of_an_extent_is_the_centre_and_a_figure_that_is_no_extent_is_the_corner() {
    assert_eq!(half_of(Some(11.0)), 5.5);
    assert_eq!(half_of(Some(0.25)), 0.125);
    for none in [None, Some(0.0), Some(-3.0), Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY)] {
        assert_eq!(half_of(none), 0.0, "{none:?}");
    }
    assert!(half_of(Some(f64::MAX)).is_finite());
}

#[test]
fn a_refusal_is_told_by_the_leg_the_kind_the_trouble_and_the_engines_words() {
    let msg = "the drawing could not be saved: nothing was written".to_owned();
    let cmd = "file.save_as".to_owned();
    let failed = refusal("save_back", &EngineError::Failed { cmd: cmd.clone(), msg: msg.clone() });
    assert_eq!(failed, json!({ "leg": "save_back", "error": "failed", "problem": null, "words": msg }));
    assert_eq!(refusal("save_back", &EngineError::PastSteps { cmd: cmd.clone(), msg: msg.clone() }), failed);
    let open = refusal("open", &EngineError::CannotOpen { cmd: "file.open".to_owned(), problem: OpenProblem::Damaged, msg: "damaged".to_owned() });
    assert_eq!(open, json!({ "leg": "open", "error": "cannot_open", "problem": "damaged", "words": "damaged" }));
    let bad = refusal("save_diacraft", &EngineError::BadParams { cmd: cmd.clone(), msg: "the file name must end in .odg".to_owned() });
    assert_eq!((bad["error"].clone(), bad["words"].clone()), (json!("bad_params"), json!("the file name must end in .odg")));
    let disabled = refusal("save_diacraft", &EngineError::Disabled { cmd: cmd.clone(), reason: "not for a flat drawing".to_owned() });
    assert_eq!((disabled["error"].clone(), disabled["words"].clone()), (json!("disabled"), json!("not for a flat drawing")));
    // A bug's text, and an unknown command's, are not told: they may be anything the engine broke on or was given.
    for (error, kind) in [
        (EngineError::Internal { cmd: cmd.clone(), msg: "index out of bounds in Secret".to_owned() }, "internal"),
        (EngineError::UnknownCommand("Secret".to_owned()), "unknown_command"),
    ] {
        let told = refusal("save_back", &error);
        assert_eq!((told["error"].clone(), told["words"].clone()), (json!(kind), Value::Null));
        assert!(!told.to_string().contains("Secret"), "{told}");
    }
    // The words are cut, as the engine cuts what it repeats.
    let long = refusal("save_back", &EngineError::Failed { cmd, msg: "w".repeat(10 * MOST_WORDS) });
    assert!(long["words"].as_str().unwrap().chars().count() <= MOST_WORDS + 1, "{}", long["words"]);
}
