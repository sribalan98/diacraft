use super::*;
use crate::file::FileFormat;

/// The extensions a Save As may be asked for, whatever the drawing.
const ALL: [&str; 14] =
    ["diacraft", "diacraft-stencil", "diacraft-template", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg", "drawio", "dio"];

fn allowed(working: Option<FileFormat>, stencil: bool) -> Vec<&'static str> {
    ALL.into_iter().filter(|e| !matches!(save_path(working, stencil, Target::of(Some(e))), SavePath::Refused(_))).collect()
}

/// The query is the table: each working file allows exactly what `save_path` does not refuse, and the table's rows are the ones the design gives.
#[test]
fn a_type_is_allowed_exactly_when_the_save_path_table_does_not_refuse_it() {
    let own = ["diacraft", "diacraft-stencil", "diacraft-template"];
    let vsdx = ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"];
    // A new drawing: DiaCraft's own types, the VSDX types, the OpenDocument drawing and template (the `.odg` model writer is wired) and a draw.io file by either name
    // and no `.fodg` (never offered).
    let new: Vec<&str> = own.iter().chain(vsdx.iter()).chain(["odg", "otg", "drawio", "dio"].iter()).copied().collect();
    assert_eq!(allowed(None, false), new);
    // An opened VSDX file: its own and `.diacraft`, and an OpenDocument type (a save across the formats).
    assert_eq!(allowed(Some(FileFormat::Vsdx), false), new);
    // A `.diacraft` drawing: the VSDX types are written from the model, and so are the `.odg` and `.otg`.
    assert_eq!(allowed(Some(FileFormat::Diacraft), false), new);
    // An opened `.odg`: itself, as a template, `.diacraft`, and a VSDX type (a save across the formats).
    assert_eq!(allowed(Some(FileFormat::Odg), false), new);
    // A drawing that stands on a draw.io file: everything a new drawing is.
    assert_eq!(allowed(Some(FileFormat::Drawio), false), new);
    // A stencil is no OpenDocument file and no draw.io file, whatever its working file is.
    for working in [None, Some(FileFormat::Vsdx), Some(FileFormat::Diacraft), Some(FileFormat::Odg), Some(FileFormat::Drawio)] {
        let kinds = allowed(working, true);
        assert!(!kinds.contains(&"odg") && !kinds.contains(&"otg") && !kinds.contains(&"drawio") && !kinds.contains(&"dio"), "{working:?}");
    }
}

/// A name with an extension in another case, and one that is no type at all.
#[test]
fn the_case_of_the_extension_does_not_matter_and_a_name_with_no_type_is_not_allowed() {
    assert!(save_as_allows(None, false, "DiaCraft"));
    assert!(save_as_allows(None, false, "VSDX"));
    assert!(save_as_allows(None, false, "DrawIO") && save_as_allows(None, false, "DIO"));
    assert!(!save_as_allows(None, false, "txt"));
    assert!(!save_as_allows(None, false, ""));
    assert!(!save_as_allows(None, false, "fodg"), "a flat drawing is never offered");
    assert!(!save_as_allows(None, false, "FODG"), "in any case");
}
