//! `diacraft-cli convert FILE --out PATH`: a drawing written as another type, named by the extension of `--out` in any case.
//!
//! A drawing type is the engine's Save As: `file.open`, then `file.save_as`, run through the registry as `run` runs them, so every refusal,
//! warning and way of writing the file is the engine's own. A template is converted as the file itself, since a convert is about the file and
//! not a new drawing made from it. The one rule added is that `--out` is never the input, through a link or another spelling of its path:
//! a Save As over the input would be a Save. A picture, a presentation or an Excalidraw scene goes through [`export`]'s path and options.
//!
//! [`drawing_types`] is made from the lists the formats' crates and the engine name, not typed here, and the tests hold it to
//! `Session::save_as_allows`. The types, the line's fields and the exit statuses are in `docs/cli.md`, "convert".

use std::path::Path;

use diacraft_engine::file::{DRAWIO_OTHER_TYPE, DRAWIO_SAVE_TYPES, DrawioImage};
use diacraft_engine::import::{Imported, what_changed};
use diacraft_engine::{EngineError, nativefile, shown};
use diacraft_vsdx::{Kind, Variant};
use serde_json::{Value, json};

use crate::args::{ConvertArgs, ConvertTo};
use crate::{Failure, export, say, warning_class, write_answer};

/// The most characters of the engine's words an error repeats: a refusal of a save is a sentence and a way out, and is not cut short of it.
const MOST_WORDS: usize = 1_000;

/// The most warnings a line lists, as the engine's answers do. `warning_count` counts them all.
const MOST_WARNINGS: usize = 20;

/// Every type a drawing is written as, by the extension that names it (lower case, no dot), in the order the help lists them: the three kinds of `.diacraft` file (the formats' own words, `nativefile`),
/// the six types of a VSDX package (each kind with and without macros, `diacraft_vsdx::Variant`), the OpenDocument drawing and template, `.odg` and `.otg` (the engine's own list,
/// `diacraft_engine::odgfile::SAVE_TYPES`), and a draw.io file (`diacraft_engine::file::DRAWIO_SAVE_TYPES`).
pub fn drawing_types() -> Vec<&'static str> {
    let mut types: Vec<&'static str> = nativefile::Kind::ALL.into_iter().map(nativefile::variant_word).collect();
    for kind in [Kind::Drawing, Kind::Stencil, Kind::Template] {
        for macro_enabled in [false, true] {
            types.push(Variant { kind, macro_enabled }.extension());
        }
    }
    types.extend(diacraft_engine::odgfile::SAVE_TYPES);
    types.extend(DRAWIO_SAVE_TYPES);
    types
}

/// Whether `extension` (a type [`drawing_type`] gives) is a draw.io file's, inside a picture or not.
pub fn is_drawio(extension: &str) -> bool {
    DRAWIO_SAVE_TYPES.contains(&extension) || extension == DRAWIO_OTHER_TYPE || DrawioImage::of_extension(extension).is_some()
}

/// The drawing type the extension of `path` names, in any case: `None` for any other (a picture type among them). `.dio`, the other name of a `.drawio` file, is taken here and listed no
/// where, and a name ending in `.drawio.svg` or `.drawio.png` is a diagram inside that picture (`drawio.svg`, `drawio.png`) and not the picture.
pub fn drawing_type(path: &str) -> Option<&'static str> {
    if let Some(image) = DrawioImage::of_path(Path::new(path)) {
        return Some(image.extension());
    }
    let extension = Path::new(path).extension()?.to_str()?;
    drawing_types().into_iter().chain([DRAWIO_OTHER_TYPE]).find(|name| name.eq_ignore_ascii_case(extension))
}

/// The types written, as a sentence names them: `.diacraft, .vsdx, ... .pdf`, with the last joined by `or`, for the words of a mistake in the line.
pub fn type_words() -> String {
    let mut names: Vec<String> = drawing_types()
        .into_iter()
        .chain(["png", "svg", "pdf", "pptx"])
        .chain(diacraft_engine::file::ExcalidrawExport::ALL.map(diacraft_engine::file::ExcalidrawExport::extension))
        .map(|name| format!(".{name}"))
        .collect();
    match names.pop() {
        Some(last) => format!("{} or {last}", names.join(", ")),
        None => String::new(),
    }
}

pub fn run(args: ConvertArgs) -> Result<(), Failure> {
    let (line, said) = match args.to {
        ConvertTo::Picture(picture) => {
            let (mut line, input) = export::make(&picture)?;
            line["in"] = json!(input);
            let said = export::summary(&line);
            (line, said)
        }
        ConvertTo::Drawing(extension) => drawing(&args.file, &args.out, extension, (args.drop_macros, args.drop_objects, args.compressed))?,
    };
    write_answer(&line)?;
    for sentence in said {
        say(std::io::stderr(), &format!("{sentence}\n"));
    }
    Ok(())
}

/// The words of an engine error as a person is given them: its own, and not the command's name round them. A bug (`Internal`) is told whole, with the request to report it.
pub(crate) fn engine_words(error: &EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. }
        | EngineError::Failed { msg, .. }
        | EngineError::PastSteps { msg, .. }
        | EngineError::CannotOpen { msg, .. }
        | EngineError::ChangedOnDisk { msg, .. }
        | EngineError::MacrosNotAllowed { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => shown(msg, MOST_WORDS),
        EngineError::Disabled { reason, .. } => shown(reason, MOST_WORDS),
        EngineError::UnknownCommand(_) | EngineError::Internal { .. } => shown(&error.to_string(), MOST_WORDS),
    }
}

/// A drawing type: `file.open`, then `file.save_as`, in a session of this process; the line is the save's, and with it what is said to a person afterwards: for a draw.io file, the sentences of
/// what it could not keep.
pub(crate) fn drawing(
    file: &str,
    out: &str,
    extension: &'static str,
    (drop_macros, drop_objects, compressed): (bool, bool, bool),
) -> Result<(Value, Vec<String>), Failure> {
    export::refuse_the_drawing_itself(file, out)?;
    let mut session = crate::new_session();
    // A template is the file itself, as `roundtrip` opens one: the file is what is converted, and not a new drawing made from it.
    let opened = session
        .execute("file.open", &json!({ "path": file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    let saved = session
        .execute("file.save_as", &json!({ "path": out, "drop_macros": drop_macros, "drop_objects": drop_objects, "compressed": compressed }))
        .map_err(|e| Failure::Message(format!("cannot save the drawing as .{extension}: {}", engine_words(&e))))?;
    // The save's own fields, picked: a warning is told by its class and in words (`warning_class`: the engine's own sentence where it holds words and numbers only, a sentence of the class where it
    // may name a part), and `other` is only a warning no class knows.
    let legacy = legacy_notes(&opened);
    let mut warnings = legacy.as_ref().map(legacy_warnings).unwrap_or_default();
    let count = saved["warning_count"].as_u64().unwrap_or_default().saturating_add(warnings.len() as u64);
    if let Some(saved) = saved["warnings"].as_array() {
        warnings.extend(saved.iter().filter_map(Value::as_str).map(|text| {
            let told = warning_class::told(text);
            json!({ "class": told.class, "words": told.words })
        }));
    }
    warnings.truncate(MOST_WARNINGS);
    let mut said = export::summary(&saved);
    let mut line = json!({
        "in": opened["file"]["variant"],
        "out": out,
        "format": extension,
        "bytes": saved["bytes"],
        "variant": saved["variant"],
        "macros_dropped": saved["macros_dropped"],
        "parts": saved.get("parts").cloned().unwrap_or(Value::Null),
        "copied": saved.get("copied").cloned().unwrap_or(Value::Null),
        // What the file carries: the engine's own field, never a warning.
        "carried": saved.get("carried").cloned().unwrap_or(Value::Null),
        // What the check after the save found: the file read back and compared with the drawing, class by class; `null` for a save that is not checked.
        "checked": saved.get("checked").cloned().unwrap_or(Value::Null),
        "warning_count": count,
        "warnings": warnings,
    });
    let variant = opened["file"]["variant"].as_str();
    if let Some(imported) = legacy {
        line["imported"] = imported.to_json();
    } else if matches!(variant, Some("graphml" | "bpmn" | "mermaid"))
        && let Some(imported) = opened.get("imported").and_then(Imported::from_json).map(Imported::without_cases)
    {
        said.extend(what_changed(&imported));
        line["imported"] = imported.to_json();
    } else if matches!(variant, Some("excalidraw" | "dot"))
        && let Some(imported) = opened.get("imported").and_then(Imported::from_json).map(Imported::without_cases)
    {
        if variant != Some("excalidraw") {
            said.extend(what_changed(&imported));
        }
        line["imported"] = imported.to_json();
    }
    Ok((line, said))
}

/// What the open of a legacy XML drawing left out, by class and count and with no text of the file; `None` for any other file.
fn legacy_notes(opened: &Value) -> Option<Imported> {
    let legacy = opened["file"]["variant"].as_str().is_some_and(|variant| matches!(variant, "vdx" | "vsx" | "vtx"));
    legacy.then(|| opened.get("imported").and_then(Imported::from_json)).flatten().map(Imported::without_cases)
}

/// The same as warnings, each with its class and the engine's sentence.
fn legacy_warnings(imported: &Imported) -> Vec<Value> {
    imported.notes.iter().zip(what_changed(imported)).map(|(note, words)| json!({ "class": note.class, "words": words })).collect()
}
