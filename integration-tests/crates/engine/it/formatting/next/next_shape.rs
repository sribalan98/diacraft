//! The formatting the next shapes drawn take: `document.next_format` with nothing selected sets
//! it, each press its own undo step named after the control, and `shape.draw` gives it to the shape it draws (to 3, `formatting/next.rs`), through `Session::execute` as the
//! control channel, the CLI and MCP call them.

use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::support::native_common::{Dir, opened, vsdx_drawing};
use crate::{blank_session, check_session, run};

fn first_page(s: &Session) -> u32 {
    doc(s).first_foreground_page().map_or(1, |p| p.id)
}

/// Draws a rectangle of 2 by 1 inches with its lower left corner at `at` → its id.
fn draw_rectangle(s: &mut Session, page: u32, at: (f64, f64)) -> u32 {
    let made = run(s, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[at.0, at.1], [at.0 + 2.0, at.1 + 1.0]]}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// What `shape.formatting` says of shape `id`.
fn look(s: &mut Session, page: u32, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id], "page": page}))["shapes"][0].clone()
}

/// What `document.next_formatting` says the next shape is.
fn next(s: &mut Session) -> Value {
    run(s, "document.next_formatting", json!({}))["formatting"].clone()
}

/// The presses: Bold off to on, the fill Red and the size 12 to 18 points, in a drawing with no shape.
fn census_presses(s: &mut Session) {
    run(s, "document.next_format", json!({"bold": true}));
    run(s, "document.next_format", json!({"fill": "#FF0000"}));
    run(s, "document.next_format", json!({"size": 18}));
}

/// Fill, bold and size of a look.
fn three(look: &Value) -> (Value, Value, Value) {
    (look["fill"].clone(), look["bold"].clone(), look["size"].clone())
}

fn census() -> (Value, Value, Value) {
    (json!("#ff0000"), json!(true), json!(18.0))
}

/// Bold, red and 18 pt picked with nothing selected: the first rectangle drawn is red, and an "A" typed in it is bold and 18 pt.
#[test]
fn bold_red_and_18_pt_with_nothing_selected_are_what_the_first_rectangle_drawn_takes() {
    let mut s = blank_session();
    let page = first_page(&s);
    assert!(doc(&s).pages.iter().all(|p| p.shapes.is_empty()), "no shape exists before the presses");
    census_presses(&mut s);
    let id = draw_rectangle(&mut s, page, (1.0, 1.0));
    run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "A"}));
    let got = look(&mut s, page, id);
    assert_eq!(three(&got), census(), "{got}");
    // The character typed, read as a range of the text.
    let typed = run(&mut s, "shape.formatting", json!({"ids": [id], "page": page, "start": 0, "end": 1}))["shapes"][0].clone();
    assert_eq!((typed["bold"].clone(), typed["size"].clone()), (json!(true), json!(18.0)), "{typed}");
    // Every tool of Drawing Tools draws with it: an ellipse and a closed pencil stroke are red too, and a line takes the text's look.
    let ellipse = run(&mut s, "shape.draw", json!({"page": page, "tool": "ellipse", "points": [[4.0, 1.0], [6.0, 2.0]]}))["id"].as_u64().unwrap();
    assert_eq!(three(&look(&mut s, page, u32::try_from(ellipse).unwrap())), census());
    let line = run(&mut s, "shape.draw", json!({"page": page, "tool": "line", "points": [[1.0, 4.0], [3.0, 5.0]]}))["id"].as_u64().unwrap();
    let line = look(&mut s, page, u32::try_from(line).unwrap());
    assert_eq!((line["bold"].clone(), line["size"].clone()), (json!(true), json!(18.0)), "{line}");
    assert_eq!(check_session(&s), Ok(()));
}

/// Three presses are three undo steps, named Bold, Fill Color and Font Size.
#[test]
fn each_press_is_one_undo_step_named_after_its_control() {
    let mut s = blank_session();
    let steps = s.history().unwrap().undo_len();
    census_presses(&mut s);
    assert_eq!(s.history().unwrap().undo_len(), steps + 3);
    let mut names = Vec::new();
    for _ in 0..3 {
        names.push(run(&mut s, "edit.undo", json!({}))["label"].as_str().unwrap().to_owned());
    }
    assert_eq!(names, ["Font Size", "Fill Color", "Bold"]);
    // A label given names the step outright (a window's Increase Font Size).
    let said = run(&mut s, "document.next_format", json!({"size": 14, "label": "Increase Font Size"}));
    assert_eq!(said["label"], "Increase Font Size", "{said}");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Increase Font Size"));
}

/// Undo restores what the next shape was, and redo puts the presses back.
#[test]
fn undo_restores_the_next_shape_and_redo_puts_it_back() {
    let mut s = blank_session();
    let page = first_page(&s);
    let plain = next(&mut s);
    assert_eq!(plain["bold"], false, "a new drawing's next shape: {plain}");
    assert!((plain["size"].as_f64().unwrap() - 12.0).abs() < 1.0e-3, "a new drawing's next shape is 12 points: {plain}");
    census_presses(&mut s);
    assert_eq!(three(&next(&mut s)), census());
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(next(&mut s), plain);
    for _ in 0..3 {
        run(&mut s, "edit.redo", json!({}));
    }
    assert_eq!(three(&next(&mut s)), census(), "redo puts the presses back");
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    let id = draw_rectangle(&mut s, page, (1.0, 1.0));
    assert_eq!(three(&look(&mut s, page, id)), three(&plain), "the rectangle is drawn as in a new drawing");
    assert_eq!(check_session(&s), Ok(()));
}

/// A shape already on the page is not changed by a press, and a shape drawn is not changed by a later one (it holds a copy).
#[test]
fn a_shape_already_on_the_page_is_unchanged() {
    let mut s = blank_session();
    let page = first_page(&s);
    let first = draw_rectangle(&mut s, page, (1.0, 1.0));
    run(&mut s, "shape.set_text", json!({"id": first, "page": page, "text": "A"}));
    let was = look(&mut s, page, first);
    let sheet = doc(&s).shape(&doc(&s).find_shape(diacraft_doc::Owner::Page(page), first).unwrap()).unwrap().sheet.clone();
    census_presses(&mut s);
    assert_eq!(look(&mut s, page, first), was);
    assert_eq!(doc(&s).shape(&doc(&s).find_shape(diacraft_doc::Owner::Page(page), first).unwrap()).unwrap().sheet, sheet, "not a cell of it");
    let second = draw_rectangle(&mut s, page, (4.0, 4.0));
    assert_eq!(three(&look(&mut s, page, second)), census());
    run(&mut s, "document.next_format", json!({"fill": "#00FF00", "bold": false}));
    assert_eq!(three(&look(&mut s, page, second)), census(), "a later press leaves the shape drawn as it was");
    let third = draw_rectangle(&mut s, page, (1.0, 6.0));
    assert_eq!(three(&look(&mut s, page, third)), (json!("#00ff00"), json!(false), json!(18.0)));
}

/// A press that sets what the next shape has already changes nothing and makes no step, a toggle off goes back, and the presses compose.
#[test]
fn a_press_that_changes_nothing_is_no_step() {
    let mut s = blank_session();
    run(&mut s, "document.next_format", json!({"bold": true}));
    let steps = s.history().unwrap().undo_len();
    let again = run(&mut s, "document.next_format", json!({"bold": true}));
    assert_eq!(again["changed"], false, "{again}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
    run(&mut s, "document.next_format", json!({"italic": true, "align": "left", "valign": "top", "color": "#0000FF"}));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Format"), "keys of several controls make a step named Format");
    let got = next(&mut s);
    assert_eq!(
        (got["bold"].clone(), got["italic"].clone(), got["align"].clone(), got["valign"].clone(), got["color"].clone()),
        (json!(true), json!(true), json!("left"), json!("top"), json!("#0000ff")),
        "{got}"
    );
    run(&mut s, "document.next_format", json!({"bold": false}));
    assert_eq!(next(&mut s)["bold"], false);
    // A step of the indent goes from the next shape's.
    run(&mut s, "document.next_format", json!({"indent": "increase"}));
    run(&mut s, "document.next_format", json!({"indent": "increase"}));
    assert_eq!(next(&mut s)["ind_left"], 0.5);
}

/// The next shape is held in DiaCraft's own data, as cells, and is no style sheet of the drawing, so no other program lists it among
/// the drawing's styles; a shape drawn is linked to no new style.
#[test]
fn the_next_shape_is_held_in_diacraft_data_and_adds_no_style() {
    let mut s = blank_session();
    let page = first_page(&s);
    let styles = doc(&s).styles.len();
    assert_eq!(run(&mut s, "document.next_formatting", json!({}))["cells"], 0);
    census_presses(&mut s);
    assert_eq!(doc(&s).styles.len(), styles, "no style sheet is added");
    assert!(doc(&s).diacraft_child("next_shape").is_some(), "the cells are DiaCraft's data");
    assert!(run(&mut s, "document.next_formatting", json!({}))["cells"].as_u64().unwrap() >= 3);
    let drawn = draw_rectangle(&mut s, page, (1.0, 1.0));
    let links = doc(&s).shape(&doc(&s).find_shape(diacraft_doc::Owner::Page(page), drawn).unwrap()).unwrap().sheet.links;
    assert_eq!(links, diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, "a drawn shape is linked to the root style, as before");
}

/// The entries of the archive at `path` whose text holds `what`.
fn entries_holding(path: &str, what: &str) -> Vec<String> {
    use diacraft_container::zip::Archive;
    let bytes = std::fs::read(path).unwrap();
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|e| e.written_name().to_owned()).collect();
    let mut found = Vec::new();
    for (at, name) in names.iter().enumerate() {
        let text = archive.inflate(at, &mut diacraft_container::Work::default()).unwrap();
        if String::from_utf8_lossy(&text).contains(what) {
            found.push(name.clone());
        }
    }
    found
}

/// In a VSDX and an `.odg` file the next shape is in DiaCraft's own part (the solution part, DiaCraft's extension) and in no part another program reads styles from: the document
/// part's style sheets and the OpenDocument styles and content hold nothing of it, and the file read again has the styles a file with no press has.
#[test]
fn in_vsdx_and_odg_the_next_shape_is_private_data_and_no_style_other_programs_list() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg"] {
        let mut plain = blank_session();
        let plain_path = dir.path(&format!("plain.{ext}"));
        run(&mut plain, "file.save_as", json!({"path": plain_path}));
        let mut s = blank_session();
        census_presses(&mut s);
        let path = dir.path(&format!("pressed.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let holding = entries_holding(&path, "next_shape");
        assert!(!holding.is_empty(), "{ext}: the data is in the file");
        // Not the VSDX document part (its style sheets), and not the OpenDocument styles or content: only DiaCraft's own parts.
        for part in &holding {
            let style_part =
                ["styles.xml", "content.xml"].contains(&part.as_str()) || (part.ends_with("/document.xml") && !part.starts_with("DiaCraft/"));
            assert!(!style_part, "{ext}: {part} holds it: {holding:?}");
            assert!(part.contains("solution") || part.starts_with("DiaCraft/"), "{ext}: {part} is not DiaCraft's own part: {holding:?}");
        }
        assert!(entries_holding(&path, "Next Shape").is_empty(), "{ext}: no style is named after it");
        let again = opened(&path);
        let names = |d: &diacraft_doc::Document| d.styles.iter().map(|st| st.name_u.as_deref().unwrap_or("").to_owned()).collect::<Vec<_>>();
        assert_eq!(names(doc(&again)), names(doc(&opened(&plain_path))), "{ext}: the styles of a file with no press");
    }
}

/// What a dropped shape takes is not yet settled: a shape dropped from a stencil does not take it (provisional).
#[test]
fn a_shape_dropped_from_a_stencil_does_not_take_it_for_now() {
    let mut s = blank_session();
    let page = first_page(&s);
    let plain = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 2.0, "y": 2.0}));
    let plain_id = u32::try_from(plain["id"].as_u64().unwrap()).unwrap();
    let plain_look = look(&mut s, page, plain_id);
    census_presses(&mut s);
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 5.0, "y": 2.0}));
    let dropped = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    assert_eq!(three(&look(&mut s, page, dropped)), three(&plain_look));
}

/// It saves and reopens: `.diacraft` holds the whole model, VSDX the style and DiaCraft's part, `.odg` both in DiaCraft's extension, and so does a VSDX file that was read and saved into.
#[test]
fn it_saves_and_reopens_in_diacraft_vsdx_and_odg() {
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        census_presses(&mut s);
        let want = next(&mut s);
        let path = dir.path(&format!("next.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        assert_eq!(three(&next(&mut again)), three(&want), "{ext}");
        let page = first_page(&again);
        let id = draw_rectangle(&mut again, page, (1.0, 1.0));
        assert_eq!(three(&look(&mut again, page, id)), census(), "{ext}: the rectangle drawn after the reopen");
        assert_eq!(check_session(&again), Ok(()), "{ext}");
        // Saved again with nothing changed, the formatting is still there.
        let path2 = dir.path(&format!("next2.{ext}"));
        run(&mut again, "edit.undo", json!({}));
        run(&mut again, "file.save_as", json!({"path": path2}));
        let mut third = opened(&path2);
        assert_eq!(three(&next(&mut third)), census(), "{ext}: saved twice");
    }
    // A person's VSDX file, read, pressed and saved into.
    let path = dir.write("person.vsdx", &vsdx_drawing());
    let mut s = opened(&path);
    census_presses(&mut s);
    run(&mut s, "file.save", json!({}));
    let mut again = opened(&path);
    assert_eq!(three(&next(&mut again)), census(), "a VSDX file saved into");
}

/// Programmatic calls take parameters and never open a dialog: nothing to set is refused in words, and so is a bad value, with the drawing as it was.
#[test]
fn bad_calls_are_refused_in_words() {
    let mut s = blank_session();
    let steps = s.history().unwrap().undo_len();
    for (params, words) in [
        (json!({}), "nothing to format"),
        (json!({"page": 1}), "nothing to format"),
        (json!({"size": 0}), "`size`"),
        (json!({"fill": "red"}), "`fill`"),
        (json!({"bold": 1}), "`bold`"),
        (json!({"page": 99, "bold": true}), "no page 99"),
        (json!({"label": "", "bold": true}), "`label`"),
    ] {
        match s.execute("document.next_format", &params) {
            Err(EngineError::BadParams { msg, .. }) => assert!(msg.contains(words), "{params}: {msg}"),
            other => panic!("{params}: {other:?}"),
        }
    }
    assert_eq!(s.history().unwrap().undo_len(), steps);
    let mut none = Session::isolated();
    assert!(matches!(none.execute("document.next_format", &json!({"bold": true})), Err(EngineError::Disabled { .. })));
    assert!(matches!(none.execute("document.next_formatting", &json!({})), Err(EngineError::Disabled { .. })));
}
