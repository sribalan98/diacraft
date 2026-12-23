use diacraft_engine::Session;
use serde_json::json;

use super::super::native_extension;
use super::*;

/// A drawing saved in `folder` as `name`, made by commands: one page with a rectangle.
fn made(folder: &Scratch, name: &str) -> String {
    let path = folder.file(name).ok().unwrap();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 3.0 })).unwrap();
    session.execute("file.save_as", &json!({ "path": path })).unwrap();
    path
}

#[test]
fn the_type_of_the_diacraft_file_follows_what_the_input_is() {
    let folder = Scratch::new().ok().unwrap();
    for (name, extension) in [("a.vsdx", "diacraft"), ("a.vsdm", "diacraft"), ("a.vssx", "diacraft-stencil"), ("a.vstx", "diacraft-template")] {
        let path = made(&folder, name);
        let mut session = Session::new();
        session.execute("file.open", &json!({ "path": path, "edit_template": true })).unwrap();
        assert_eq!(native_extension(&mut session), extension, "{name}");
    }
    // A session with no drawing says nothing of what it holds: a drawing's type.
    assert_eq!(native_extension(&mut Session::new()), "diacraft");
}

#[test]
fn the_scratch_folder_is_new_private_and_gone_with_its_owner() {
    let (first, second) = (Scratch::new().ok().unwrap(), Scratch::new().ok().unwrap());
    assert_ne!(first.0, second.0, "two runs of one process do not share a folder");
    assert!(first.0.is_dir());
    let file = first.file("visit.diacraft").ok().unwrap();
    std::fs::write(&file, b"x").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&first.0).unwrap().permissions().mode() & 0o077, 0, "only its maker may use it");
    }
    let path = first.0.clone();
    drop(first);
    assert!(!path.exists(), "the folder and what is in it are gone");
    assert!(second.0.is_dir(), "another folder is not touched");
    // A name that was taken is never used: the folder that is there is not ours.
    assert_eq!(make_private_folder(&second.0).unwrap_err().kind(), std::io::ErrorKind::AlreadyExists);
}
