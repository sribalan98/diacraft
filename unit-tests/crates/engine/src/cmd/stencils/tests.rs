use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::*;

const CT_STENCIL: &str = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines

fn folder() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-engine-stencil-warnings-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A stencil whose reader gives more than twenty warnings and whose extension disagrees with the package lists the extension's warning first and nineteen of the reader's, and counts them all.
#[test]
fn a_stencil_with_more_than_twenty_warnings_lists_twenty_with_the_extension_note_first() {
    let shapes: String = (0..26).map(|_| r#"<Shape ID="5"/>"#).collect();
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "M").shapes(&shapes)).build();
    let dir = folder();
    let path = dir.join("shapes.vssm");
    std::fs::write(&path, &bytes).unwrap();
    let mut s = Session::isolated();
    let opened = s.execute("stencil.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let file = &opened["file"];
    let warnings = file["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 20, "{opened}");
    assert_eq!(warnings[0], "the extension says a stencil that allows macros, and the package is a stencil");
    assert!(warnings[1].as_str().unwrap().contains("two shapes"), "{opened}");
    assert_eq!(file["warning_count"], 26, "{opened}");
}
