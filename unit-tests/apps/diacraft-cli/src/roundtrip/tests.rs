use diacraft_engine::{OpenProblem, Session};

use super::*;

#[test]
fn an_error_is_told_by_its_kind_and_nothing_of_its_message_is_used() {
    // Messages that hold part names, one inside another: none of them is read.
    let msg = "the part /a~/b~cd (and /a~/b~, /a~) is damaged".to_owned();
    let cmd = "file.save_as".to_owned();
    for (error, word, problem) in [
        (EngineError::UnknownCommand(msg.clone()), "unknown_command", None),
        (EngineError::Disabled { cmd: cmd.clone(), reason: msg.clone() }, "disabled", None),
        (EngineError::BadParams { cmd: cmd.clone(), msg: msg.clone() }, "bad_params", None),
        (EngineError::Failed { cmd: cmd.clone(), msg: msg.clone() }, "failed", None),
        (EngineError::PastSteps { cmd: cmd.clone(), msg: msg.clone() }, "failed", None),
        (EngineError::CannotOpen { cmd: cmd.clone(), problem: OpenProblem::Damaged, msg: msg.clone() }, "cannot_open", Some("damaged")),
        (EngineError::CannotOpen { cmd: cmd.clone(), problem: OpenProblem::TooBig, msg: msg.clone() }, "cannot_open", Some("too_big")),
        (EngineError::ChangedOnDisk { cmd: cmd.clone(), msg: msg.clone() }, "changed_on_disk", None),
        (EngineError::MacrosNotAllowed { cmd: cmd.clone(), msg: msg.clone() }, "macros_not_allowed", None),
        (EngineError::StencilUnavailable { cmd: cmd.clone(), stencil: "arrows".to_owned(), msg: msg.clone() }, "stencil_unavailable", None),
        (EngineError::NotLoaded { cmd: cmd.clone(), stencil: "arrows".to_owned(), msg: msg.clone() }, "not_loaded", None),
        (EngineError::Internal { cmd: cmd.clone(), msg: msg.clone() }, "internal", None),
    ] {
        assert_eq!(engine_error(&error), (word, problem));
    }
    // A recalculation past its steps is answered as any other failure is.
    let past = EngineError::PastSteps { cmd: cmd.clone(), msg: msg.clone() };
    let failed = EngineError::Failed { cmd, msg };
    assert_eq!(crate::convert::engine_words(&past), crate::convert::engine_words(&failed));
    assert_eq!(past.to_string(), failed.to_string());
}

/// What a save writes of its own is left out of a comparison of two models, and nothing else: the relationship `Id` always; and, only for the trip through `.diacraft`, the name of a part
/// (a master that was added after a file was read has no part until a file is written, and the file read back gives it one) and the slot of what a file says of itself where the saved
/// drawing's object held none.
#[test]
fn a_comparison_of_models_leaves_out_what_a_save_writes_of_its_own_and_only_that() {
    use std::sync::Arc;

    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 3.0 })).unwrap();
    let before = session.document().unwrap().clone();
    assert_eq!(compare_models(&before, &before, Written::RelIds)["equal"], true);
    // The same drawing after a file was written and read back: the page and the master have the names of their parts, and the master a relationship `Id`.
    let mut written = before.clone();
    Arc::make_mut(written.pages.get_mut(0).unwrap()).part_name = Some(Arc::from("/visio/pages/page1.xml"));
    let master = Arc::make_mut(written.masters.get_mut(0).unwrap());
    master.part_name = Some(Arc::from("/visio/masters/master1.xml"));
    master.rel_id = Some(Arc::from("rId9"));
    // A part's name is a difference in the plain round trip of a file over itself, and is left out only by the comparison of the trip through `.diacraft`.
    let strict = compare_models(&before, &written, Written::RelIds);
    assert_eq!((strict["equal"].clone(), strict["differ_count"].clone()), (json!(false), json!(2)), "{strict}");
    assert_eq!(compare_models(&before, &written, Written::Trip)["equal"], true);
    // What a file says of itself, in the slot of a master that held nothing, is the file's bookkeeping; in one that held something it is content, and must come back equal.
    Arc::make_mut(written.masters.get_mut(0).unwrap()).ext.make_mut().vsdx.0.push((Arc::from("Rel"), Default::default()));
    assert_eq!(compare_models(&before, &written, Written::Trip)["equal"], true, "the slot of an object that held none");
    assert_eq!(compare_models(&before, &written, Written::RelIds)["equal"], false);
    assert_eq!(compare_models(&written, &before, Written::Trip)["equal"], false, "a slot that held something and came back empty is a loss");
    // Nothing else is left out: a page without its shapes is another model.
    let mut emptied = written.clone();
    Arc::make_mut(emptied.pages.get_mut(0).unwrap()).shapes = ShapeList::default();
    assert_eq!(compare_models(&before, &emptied, Written::Trip)["equal"], false);
}

#[test]
fn stencil_trip_requires_each_rows_own_prompt_and_keeps_the_rest_of_the_model_comparison() {
    use diacraft_doc::RawAttrs;
    use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
    use std::sync::Arc;

    let description = r#"<Section N="User"><Row N="visAltDescription"><Cell N="Value" V="First description" U="STR"/></Row></Section>"#;
    let bytes = VsdxBuilder::new()
        .master(MasterSpec::new(7, "First").shapes(&shape(1, description)))
        .master(MasterSpec::new(7, "Second").shapes(&shape(1, "")))
        .master(MasterSpec::new(8, "Named").attrs(r#" Prompt="Authored" Hidden="0""#))
        .master(MasterSpec::new(9, "Empty").attrs(r#" Prompt="""#))
        .build();
    let (before, _) = diacraft_vsdx::read(&bytes, &Default::default()).unwrap();
    let mut after = before.clone();
    for (at, text) in ["First description", "Second"].into_iter().enumerate() {
        Arc::make_mut(after.masters.get_mut(at).unwrap()).raw.push("Prompt", text);
    }
    assert_eq!(compare_models(&before, &after, Written::StencilTrip)["equal"], true);
    assert_eq!(compare_models(&before, &after, Written::Trip)["equal"], false, "a non-stencil trip");
    assert_eq!(compare_models(&before, &after, Written::RelIds)["equal"], false, "the plain comparison");
    assert_eq!(compare_models(&before, &before, Written::StencilTrip)["equal"], false, "missing required prompts");
    for (at, attrs) in [
        (0, vec![("Prompt", "First")]),                     // A name in place of the description.
        (1, vec![("Prompt", "First description")]),         // A second row taking another row's text.
        (2, vec![("Prompt", "Named"), ("Hidden", "0")]),    // An authored prompt overwritten.
        (2, vec![("Prompt", "Authored"), ("Hidden", "1")]), // Unrelated metadata changed.
        (3, vec![]),                                        // An authored empty prompt lost.
        (3, vec![("Prompt", "Empty")]),                     // An authored empty prompt overwritten.
    ] {
        let mut wrong = after.clone();
        Arc::make_mut(wrong.masters.get_mut(at).unwrap()).raw = RawAttrs::from_pairs(attrs);
        let report = compare_models(&before, &wrong, Written::StencilTrip);
        assert_eq!(report["differ"], json!([format!("master {}", before.masters.get(at).unwrap().id)]));
    }
}
