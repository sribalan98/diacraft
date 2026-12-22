use super::*;
use std::path::PathBuf;
use std::sync::Arc;

use diacraft_engine::Session;

fn app_with_picture_picker() -> DiacraftApp {
    DiacraftApp::new(Session::new(), None).with_picture_picker(Arc::new(|| None))
}

fn png_file(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("diacraft-picture-{}-{name}.png", std::process::id()));
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[160, 160, 160, 255]).unwrap();
    }
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_note_becomes_a_sentence() {
    assert_eq!(capitalised("a GIF is kept"), "A GIF is kept.");
    assert_eq!(capitalised(""), "");
}

#[test]
fn a_program_asking_for_a_picture_without_a_path_is_refused_with_words_and_a_person_still_gets_the_chooser() {
    let mut app = app_with_picture_picker();
    app.in_control_request = true;
    let refused = app.command_insert_picture(None).unwrap_err().to_string();
    assert!(refused.contains("give a") && refused.contains("path"), "{refused}");
    assert!(!app.ui.insert.want_dialog && !app.picture_dialog_open(), "a program opens no dialog");
    for (in_control_request, synthetic_frame) in [(false, true), (false, false)] {
        let mut app = app_with_picture_picker();
        app.in_control_request = in_control_request;
        app.synthetic_frame = synthetic_frame;
        let answer = app.command_insert_picture(None).unwrap();
        assert_eq!(answer, json!({"dialog": true}));
        assert!(app.ui.insert.want_dialog && app.picture_dialog_open(), "a person asks for the chooser");
    }
}

#[test]
fn a_program_asking_for_a_picture_with_a_path_still_inserts_it_with_no_dialog() {
    let mut app = app_with_picture_picker();
    app.execute("file.new", &json!({})).unwrap();
    let path = png_file("insert");
    app.in_control_request = true;
    let answer = app.command_insert_picture(Some(path.to_str().unwrap())).unwrap();
    assert!(answer.get("id").is_some(), "{answer}");
    assert!(!app.ui.insert.want_dialog && !app.picture_dialog_open());
    let _ = std::fs::remove_file(&path);
}
