use super::*;

/// The classes of the engine's vocabulary (`across::classes::VOCABULARY`, which is not public): the design's twelve, and the nine more that name what they do not.
const CLASSES: [&str; 21] = [
    "line ends",
    "gradients",
    "hatches",
    "glue directions",
    "layer settings",
    "style names",
    "document properties",
    "settings",
    "macro project",
    "embedded objects",
    "window settings",
    "unknown parts",
    "dash patterns",
    "fill images",
    "page layouts",
    "package details",
    "digital signatures",
    "shape data",
    "page data",
    "style data",
    "document data",
];

fn field(classes: &[&str], macros: bool, objects: bool, signatures: u32) -> Value {
    json!({ "carried": { "classes": classes, "document_level": classes.iter().any(|c| *c != "shape data"), "macros": macros, "objects": objects, "signatures_stale": signatures } })
}

/// **Each class is shown** in the words of both formats: the part names the class once in the list, in plain words, and the `.odg`'s sentence of what another program may do is the same
/// for every class.
#[test]
fn each_class_is_named_in_the_words_of_both_formats() {
    for class in CLASSES {
        let result = field(&[class], false, false, 0);
        let vsdx = parts_of(Some(FileFormat::Vsdx), &result);
        assert_eq!(vsdx.len(), 1, "{class}");
        assert_eq!(
            vsdx[0],
            format!(
                "This drawing has data a VSDX file has no place for ({class}). DiaCraft keeps it inside the file and reads it back, but another program that saves the file may leave it out."
            )
        );
        let odg = parts_of(Some(FileFormat::Odg), &result);
        assert_eq!(odg.len(), 1, "{class}");
        assert_eq!(
            odg[0],
            format!(
                "This drawing has data an OpenDocument drawing has no place for ({class}). DiaCraft keeps it inside the file and reads it back. Another program that saves the file may keep this data or leave it out, and what that program changes in the drawing wins where DiaCraft can tell."
            )
        );
    }
}

/// All the classes at once, in the order the engine gives them, and the two parts that follow.
#[test]
fn every_class_together_and_the_other_parts_follow() {
    let result = field(&CLASSES, true, true, 2);
    let parts = parts_of(Some(FileFormat::Vsdx), &result);
    assert_eq!(parts.len(), 3);
    assert!(parts[0].contains(&format!("({})", CLASSES.join(", "))), "{}", parts[0]);
    assert!(parts[1].starts_with("This file carries a macro project and embedded objects that VSDX programs may not show."), "{}", parts[1]);
    assert_eq!(parts[2], "2 digital signature(s) in this file no longer match it.");
    let odg = parts_of(Some(FileFormat::Odg), &result);
    assert!(odg[1].contains("that OpenDocument programs may not show"), "{}", odg[1]);
}

/// With nothing to say there is no note, a `.diacraft` has none to say, and a result that is not a save result of the engine's says nothing and does not stop the window.
#[test]
fn nothing_to_say_is_no_note() {
    assert!(parts_of(Some(FileFormat::Vsdx), &field(&[], false, false, 0)).is_empty());
    assert!(parts_of(Some(FileFormat::Odg), &field(&[], false, false, 0)).is_empty());
    assert!(parts_of(Some(FileFormat::Diacraft), &field(&["line ends"], true, true, 3)).is_empty(), ".diacraft holds everything");
    assert!(parts_of(None, &field(&["line ends"], true, true, 3)).is_empty(), "a drawing with no file of a format");
    for odd in [
        json!({}),
        json!({"carried": null}),
        json!({"carried": 3}),
        json!({"carried": {"classes": [1]}}),
        json!({"carried": {"classes": []}}),
        json!(null),
    ] {
        assert!(parts_of(Some(FileFormat::Vsdx), &odd).is_empty(), "{odd}");
    }
}

/// Only the `carried` field is read: a warning that holds the design's words is not a note (the field is never parsed from warnings).
#[test]
fn a_warning_is_not_a_note() {
    let result = json!({
        "warnings": ["This drawing has data a VSDX file has no place for (line ends). DiaCraft keeps it inside the file and reads it back, but another program that saves the file may leave it out."],
        "warning_count": 1,
    });
    assert!(parts_of(Some(FileFormat::Vsdx), &result).is_empty());
}

/// **The words of the check follow the note's own**: the engine's words for the `checked` field, for every format a file is written as, `.diacraft` among them; a check that found
/// nothing, and a save that was not checked (`null`), add nothing; one that could not finish says so in words.
#[test]
fn the_words_of_the_check_follow_the_notes_and_say_a_check_that_could_not_finish() {
    let found = json!({ "done": true, "classes": [{ "class": "pictures", "words": "x", "count": 2 }], "as_values": true, "reason": null });
    let mut result = field(&["line ends"], false, false, 0);
    result["checked"] = found;
    let parts = parts_of(Some(FileFormat::Odg), &result);
    assert_eq!(parts.len(), 4, "{parts:?}");
    assert!(parts[0].starts_with("This drawing has data an OpenDocument drawing has no place for"), "{}", parts[0]);
    assert_eq!(parts[2], "pictures: 2 pictures are missing or differ");
    assert!(parts[3].starts_with("Written as values the file format holds:"), "{}", parts[3]);
    // A `.diacraft` file carries nothing, and the check alone makes the card.
    assert_eq!(parts_of(Some(FileFormat::Diacraft), &result).len(), 3, "the heading, the class, the values group");
    // Nothing found, and no check made, are no words.
    let mut clean = field(&[], false, false, 0);
    clean["checked"] = json!({ "done": true, "classes": [], "as_values": false, "reason": null });
    assert!(parts_of(Some(FileFormat::Vsdx), &clean).is_empty());
    clean["checked"] = Value::Null;
    assert!(parts_of(Some(FileFormat::Vsdx), &clean).is_empty());
    // A check that could not finish.
    let mut unchecked = field(&[], false, false, 0);
    unchecked["checked"] = json!({ "done": false, "classes": [], "as_values": false, "reason": "the file does not read back (zip_bad)" });
    assert_eq!(
        parts_of(Some(FileFormat::Vsdx), &unchecked),
        vec!["The file was written; DiaCraft could not check it: the file does not read back (zip_bad)".to_owned()]
    );
    // A field that is not the engine's adds nothing and does not stop the window.
    for odd in [json!(3), json!({ "done": true }), json!({ "done": true, "classes": [{ "class": "no such class", "count": 1 }], "as_values": false })]
    {
        let mut result = field(&[], false, false, 0);
        result["checked"] = odd;
        assert!(parts_of(Some(FileFormat::Vsdx), &result).is_empty());
    }
}

/// A write of a diagram says the engine's sentences, whatever format the session names; a field that is not one says nothing.
#[test]
fn a_written_diagram_says_the_engines_sentences() {
    let result =
        json!({ "written": { "name": "plan.drawio", "pages": 2, "notes": [{ "class": "drawio_write_fill_pattern", "count": 2, "cases": [] }] } });
    let expected = written::words(&Written::from_json(&result["written"]).unwrap_or_default());
    assert_eq!(expected.len(), 2, "{expected:?}");
    for format in [Some(FileFormat::Drawio), Some(FileFormat::Vsdx), None] {
        assert_eq!(parts_of(format, &result), expected);
    }
    for odd in [json!({ "written": null }), json!({ "written": 3 }), json!({ "written": { "name": "a" } })] {
        assert!(parts_of(Some(FileFormat::Drawio), &odd).is_empty(), "{odd}");
    }
}

/// A part is held to a limit, so a result that is not the engine's cannot put a page of text over the drawing.
#[test]
fn a_part_is_cut_at_the_limit() {
    let long = "x".repeat(PART_CHARS * 3);
    let parts = parts_of(Some(FileFormat::Vsdx), &field(&[long.as_str()], false, false, 0));
    assert_eq!(parts.len(), 1);
    assert!(parts[0].chars().count() <= PART_CHARS + 8, "{}", parts[0].chars().count());
}
#[test]
fn the_export_of_a_scene_says_the_engines_sentences() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let notes = json!([{ "class": "excalidraw_write_pages_left_out", "count": 1, "cases": ["Two"] }]);
    app.set_export_note(
        &json!({ "format": "excalidraw", "written": { "name": "plan.excalidraw", "pages": 1, "scene": true, "notes": notes } }),
        "plan.excalidraw",
    );
    assert_eq!(
        app.save_note().unwrap(),
        [
            "\u{201c}plan.excalidraw\u{201d} keeps how its page looks. Formulas, master shapes, shape data and layers are not in it.",
            "1 other page was not saved: Two."
        ]
    );
    app.set_export_note(&json!({ "format": "png", "notes": ["A note that is no summary."] }), "plan.png");
    assert_eq!(app.save_note().unwrap().len(), 2, "a picture leaves the card as it is");
}
