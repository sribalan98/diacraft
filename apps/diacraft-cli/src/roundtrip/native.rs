//! `diacraft-cli roundtrip --via diacraft` and `diacraft-cli compare --content`.
//!
//! The visit sends a drawing, stencil or template of either foreign format through `.diacraft` and back in the engine: open it, make the
//! salted edit of [`EditKind`], save it as the `.diacraft` type of its kind in a scratch folder, open that in a new session so that nothing
//! the first one kept reaches the second, save it back in the input's format, and compare the content of input and output
//! (`compare_content` of `diacraft_vsdx` or `diacraft_odg`). `docs/cli.md`, "Through `.diacraft`", gives the steps and the line.
//!
//! The line is an instrument with one shape every time, and never says `same` for a trip that did not finish: a refused leg leaves `same`
//! null, so it counts as neither a match nor a difference. It carries what the plain round trip lets cross, and the engine's words of a
//! refusal, which hold no text from the file and no path; a bug (`internal`) has no words. `compare --content` reads packages, not drawings.

mod edit;
mod format;
mod scratch;

pub use format::compare_content;
pub(super) use format::{Format, part_word};

use std::path::Path;

use diacraft_container::canon::ContentDiff;
use diacraft_doc::Document;
use diacraft_engine::file::{package_file_cap, read_file};
use diacraft_engine::memory::{self, Hold};
use diacraft_engine::{EngineError, Session, shown};
use diacraft_vsdx::{Limits, Variant};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use edit::Edit;
use format::check;
use scratch::Scratch;

use super::{Written, compare_models, engine_error, first_shape, line, odg, save_time};
use crate::args::{EditKind, RoundtripArgs};
use crate::{Failure, write_line};

/// The line weight `--edit cell` writes, in points: a number no file has by chance.
const SALT_WEIGHT: f64 = 1.23;
/// The inches `--edit move` moves the shape right and up: a power of two, so that the sum with any pin is exact in binary and the cell spells it the same on every machine.
const SALT_SHIFT: f64 = 0.125;
/// The text `--edit retext` gives the shape.
const SALT_TEXT: &str = "salt";
/// The master `--edit add` drops.
const SALT_MASTER: &str = "rectangle";
/// The most characters of the engine's words a line repeats.
const MOST_WORDS: usize = 400;

/// What a file is, as the engine would sniff it (`file.open`: DiaCraft's own first, then an OpenDocument drawing, then a VSDX package): `None` for a `.diacraft` file.
fn format_of(path: &Path, bytes: &[u8]) -> Option<Format> {
    if diacraft_engine::nativefile::sniff(bytes).is_some() {
        None
    } else if odg::is_odg(path, bytes) {
        Some(Format::Odg)
    } else {
        Some(Format::Vsdx)
    }
}

/// Whether the input is an OpenDocument drawing template (an `.otg`, or a flat one), which the trip saves back as a template: `file.save_as` takes the kind from the
/// name, so a template saved under an `.odg` name is a drawing, and the content check of the two would find the kind of the package (its `mimetype` and the root row of its manifest)
/// and count it as a loss of content that no save made. Told by the file's own media type, as `file.open` tells it.
fn is_template(format: Format, bytes: &[u8]) -> bool {
    format == Format::Odg && diacraft_odg::sniff(bytes) == Some(diacraft_odg::Variant::Template)
}

/// Whether `out` names a type of `format`: a VSDX type, or `.odg` (`.otg` for a template, `template`). The trip saves back in the format and the kind the input came in, and a name of
/// another one would compare two formats, or a template with a drawing.
fn names_a_type_of(format: Format, template: bool, out: &str) -> bool {
    let Some(extension) = Path::new(out).extension().and_then(|e| e.to_str()) else { return false };
    match format {
        Format::Vsdx => Variant::from_extension(extension).is_some(),
        Format::Odg => extension.eq_ignore_ascii_case(if template { "otg" } else { "odg" }),
    }
}

/// The words a name that is no type of the input's format is refused in.
fn wrong_type_words(format: Format, template: bool) -> &'static str {
    match format {
        Format::Vsdx => "--out must end in .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm: the trip saves back in the format the file came in",
        Format::Odg if template => {
            "--out must end in .otg: the trip saves back in the format the file came in, and a template is saved back as a template"
        }
        Format::Odg => "--out must end in .odg: the trip saves back in the format the file came in",
    }
}

// ------------------------------------------------------------------------------------------------------------------------ the content line

/// What the content check found, for the line: whether the two are the same, how many differences there are (exactly), and the first of them (200 at the most, the check's own cap) by part,
/// path and kind.
fn content_json(format: Format, diff: &ContentDiff) -> Value {
    let differences: Vec<Value> =
        diff.shown.iter().map(|d| json!({ "part": part_word(format, &d.part), "path": d.path, "found": d.found.word() })).collect();
    json!({ "compared": true, "same": diff.same(), "count": diff.count, "differences": differences, "class": null })
}

/// The content line of a check that was not made: it never says same, and it says why when the check itself refused.
fn not_compared(class: Option<&'static str>) -> Value {
    json!({ "compared": false, "same": null, "count": null, "differences": [], "class": class })
}

/// The content line of a trip: the check of the file that was read and the one the trip's last Save As wrote, `written`. The time of that save is told as `expected`, by name,
/// and is not counted ([`save_time`]).
fn content_of_a_trip(format: Format, read: &[u8], written: &[u8]) -> Value {
    match check(format, read, written) {
        Ok(diff) => {
            let (rest, expected) = save_time::split(format, diff, written);
            let mut content = content_json(format, &rest);
            content["expected"] = save_time::told(format, &expected);
            content
        }
        Err(class) => no_trip_content(Some(class)),
    }
}

/// The content of a trip that was not compared: [`not_compared`], with the key every trip's content has.
fn no_trip_content(class: Option<&'static str>) -> Value {
    let mut content = not_compared(class);
    content["expected"] = json!([]);
    content
}

// ------------------------------------------------------------------------------------------------------------------------ compare --content

// ------------------------------------------------------------------------------------------------------------------------ the visit

/// What the system said, as words: its kind, and not its text, which carries the path.
fn io_words(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "a folder in the path is not there",
        std::io::ErrorKind::PermissionDenied => "permission was refused",
        std::io::ErrorKind::StorageFull => "the disk is full",
        _ => "the system refused",
    }
}

/// The refusal of a leg, for the line: where in the trip it was, the engine's kind of error and of trouble (fixed words), and the engine's words.
fn refusal(leg: &'static str, e: &EngineError) -> Value {
    let (error, problem) = engine_error(e);
    json!({ "leg": leg, "error": error, "problem": problem, "words": words(e) })
}

/// The words of an error as a person is given them. A bug's text is not told: it may be anything the engine broke on.
fn words(e: &EngineError) -> Option<String> {
    match e {
        EngineError::BadParams { msg, .. }
        | EngineError::Failed { msg, .. }
        | EngineError::PastSteps { msg, .. }
        | EngineError::CannotOpen { msg, .. }
        | EngineError::ChangedOnDisk { msg, .. }
        | EngineError::MacrosNotAllowed { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => Some(shown(msg, MOST_WORDS)),
        EngineError::Disabled { reason, .. } => Some(shown(reason, MOST_WORDS)),
        EngineError::UnknownCommand(_) | EngineError::Internal { .. } => None,
    }
}

/// The page the edit acts on and the shape: the first top-level shape of the first page that has one (`--move`'s own pick), and for a new shape, the first page when none has a shape.
fn target(doc: &Document, edit: Edit) -> Option<(u32, Option<u32>)> {
    match first_shape(doc) {
        Some((page, shape)) => Some((page, Some(shape))),
        None if edit == Edit::Kind(EditKind::Add) => doc.pages.iter().next().map(|page| (page.id, None)),
        None => None,
    }
}

/// Half of a page's extent, in inches: the centre of that side. A figure that is missing, not finite or not above 0 is no extent, and the centre is then the corner (0).
fn half_of(extent: Option<f64>) -> f64 {
    extent.filter(|v| v.is_finite() && *v > 0.0).map_or(0.0, |v| v / 2.0)
}

/// The command of an edit, with its parameters, for the page and shape. A new shape is dropped at the page's centre, which the page's own setup says (inches on the paper).
fn edit_command(session: &mut Session, edit: Edit, page: u32, shape: Option<u32>) -> Result<(&'static str, Value), EngineError> {
    let ids = shape.map(|id| vec![id]).unwrap_or_default();
    Ok(match edit {
        Edit::Kind(EditKind::Cell) => ("shape.format", json!({ "ids": ids, "page": page, "weight": SALT_WEIGHT })),
        Edit::Kind(EditKind::Move) => ("shape.move", json!({ "ids": ids, "page": page, "dx": SALT_SHIFT, "dy": SALT_SHIFT })),
        Edit::Shift(dx, dy) => ("shape.move", json!({ "ids": ids, "page": page, "dx": dx, "dy": dy })),
        Edit::Kind(EditKind::Retext) => ("shape.set_text", json!({ "id": shape, "page": page, "text": SALT_TEXT })),
        Edit::Kind(EditKind::Delete) => ("shape.delete", json!({ "ids": ids, "page": page })),
        Edit::Kind(EditKind::Add) => {
            let setup = session.execute("page.setup", &json!({ "page": page }))?;
            let (x, y) = (half_of(setup["width"].as_f64()), half_of(setup["height"].as_f64()));
            ("shape.drop", json!({ "master": SALT_MASTER, "page": page, "x": x, "y": y }))
        }
    })
}

/// Makes the edit: what was done for the line (`kind`, the page, the shape, and a delta for a move), or the line's `edit` with the class of what stopped it, and the refusal.
fn make_edit(session: &mut Session, edit: Edit) -> Result<Value, (Value, Value)> {
    let kind = edit.word();
    let Some((page, shape)) = session.document().and_then(|doc| target(doc, edit)) else {
        let words = "the file has no shape on any page to edit";
        return Err((json!({ "kind": kind, "error": "no_shape" }), json!({ "leg": "edit", "error": "no_shape", "problem": null, "words": words })));
    };
    let stopped = |e: &EngineError| (json!({ "kind": kind, "page": page, "shape": shape, "error": engine_error(e).0 }), refusal("edit", e));
    let (command, params) = edit_command(session, edit, page, shape).map_err(|e| stopped(&e))?;
    let done = session.execute(command, &params).map_err(|e| stopped(&e))?;
    let mut told = json!({ "kind": kind, "page": page, "shape": if edit == Edit::Kind(EditKind::Add) { done["id"].clone() } else { json!(shape) } });
    if let Some((dx, dy)) = match edit {
        Edit::Shift(dx, dy) => Some((dx, dy)),
        Edit::Kind(EditKind::Move) => Some((SALT_SHIFT, SALT_SHIFT)),
        Edit::Kind(_) => None,
    } {
        told["dx"] = json!(dx);
        told["dy"] = json!(dy);
    }
    Ok(told)
}

/// The extension of the `.diacraft` type that holds what the session has: a stencil's own, a template's own, and the drawing's for everything else.
fn native_extension(session: &mut Session) -> &'static str {
    match session.execute("file.status", &json!({})).ok().and_then(|status| status["kind"].as_str().map(str::to_owned)).as_deref() {
        Some("stencil") => "diacraft-stencil",
        Some("template") => "diacraft-template",
        _ => "diacraft",
    }
}

/// `roundtrip FILE --out PATH --via diacraft`.
pub fn run(args: &RoundtripArgs, bytes: &[u8]) -> Result<(), Failure> {
    let Some(format) = format_of(Path::new(&args.file), bytes) else {
        return Err(Failure::Message(
            "the file is a .diacraft file already: --via diacraft sends a VSDX package or an OpenDocument drawing through it".to_owned(),
        ));
    };
    let template = is_template(format, bytes);
    if !names_a_type_of(format, template, &args.out) {
        return Err(Failure::Message(wrong_type_words(format, template).to_owned()));
    }
    let input_sha256: String = Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    let mut report = json!({
        "via": "diacraft",
        "format": format.word(),
        "input": { "sha256": input_sha256, "bytes": bytes.len() },
        "opened": false,
        "variant": null,
        "edit": null,
        "diacraft": null,
        "output": null,
        "content": no_trip_content(None),
        "model": { "same": null },
        "refusal": null,
    });
    // The input is held for the whole run, beside the sessions' reads and the read of what came back (`diacraft_engine::memory`).
    let _held = Hold::new(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let scratch = Scratch::new()?;
    visit(args, bytes, format, &scratch, &mut report)?;
    write_line(&line(&report)?)
}

/// The legs of the trip, filling `report` as each is done. A leg the engine refuses ends the visit with `refusal` in the report, and the visit is then a report and not a failure; what
/// is not a refusal (a file that cannot be read back, a scratch folder) is a failure of the command.
fn visit(args: &RoundtripArgs, bytes: &[u8], format: Format, scratch: &Scratch, report: &mut Value) -> Result<(), Failure> {
    // 1. Open the input, as the file itself.
    let mut first = crate::new_session();
    if let Err(e) = first.execute("file.open", &json!({ "path": args.file, "edit_template": true })) {
        report["refusal"] = refusal("open", &e);
        return Ok(());
    }
    report["opened"] = json!(true);
    let status = first.execute("file.status", &json!({})).unwrap_or(Value::Null);
    report["variant"] = status["variant"].clone();
    // 2. The salted edit, if one was asked for.
    if let Some(edit) = Edit::of(args) {
        match make_edit(&mut first, edit) {
            Ok(told) => report["edit"] = told,
            Err((told, stopped)) => {
                report["edit"] = told;
                report["refusal"] = stopped;
                return Ok(());
            }
        }
    }
    // 3. Save as `.diacraft`, in the scratch folder.
    let native = scratch.file(&format!("visit.{}", native_extension(&mut first)))?;
    if let Err(e) = first.execute("file.save_as", &json!({ "path": native })) {
        report["refusal"] = refusal("save_diacraft", &e);
        return Ok(());
    }
    let diacraft_bytes =
        std::fs::metadata(&native).map(|m| m.len()).map_err(|e| Failure::Message(format!("cannot look at what was saved: {}", io_words(&e))))?;
    report["diacraft"] = json!({ "bytes": diacraft_bytes });
    // What the first session holds of the drawing, as it was saved: the model the output is compared with. The session lets go of its own when it ends, and this is held in its place.
    let before: Option<Document> = first.document().cloned();
    let _model_held = Hold::new(first.model_held().unwrap_or(0));
    drop(first);
    // 4. Open it in a session of its own, and 5. save it back in the format the input came in.
    let mut second = crate::new_session();
    if let Err(e) = second.execute("file.open", &json!({ "path": native, "edit_template": true })) {
        report["refusal"] = refusal("open_diacraft", &e);
        return Ok(());
    }
    if let Err(e) = second.execute("file.save_as", &json!({ "path": args.out })) {
        report["refusal"] = refusal("save_back", &e);
        return Ok(());
    }
    drop(second);
    let cap = package_file_cap(&Limits::default());
    let after = read_file(Path::new(&args.out), cap).map_err(|e| Failure::Message(format!("cannot read what was saved: {e}")))?;
    let output_sha256: String = Sha256::digest(&after).iter().map(|byte| format!("{byte:02x}")).collect();
    report["output"] = json!({ "sha256": output_sha256, "bytes": after.len() });
    report["content"] = content_of_a_trip(format, bytes, &after);
    if let Some(before) = &before {
        let variant = Path::new(&args.out).extension().and_then(|ext| ext.to_str()).and_then(Variant::from_extension);
        let written = if variant.is_some_and(|v| v.kind == diacraft_vsdx::Kind::Stencil) { Written::StencilTrip } else { Written::Trip };
        report["model"] = model_of(format, before, &after, written);
    }
    Ok(())
}

/// Whether the model the output file reads as is the drawing that was saved as `.diacraft` (the first session's, after the edit): the equality `roundtrip` reports for a save, with the
/// differences by name (a page, a master, the styles) and never by content. `same` is `null` when the output cannot be read back.
fn model_of(format: Format, before: &Document, after: &[u8], written: Written) -> Value {
    let read = match format {
        Format::Vsdx => {
            // The read of what came back leaves room for the input, the model held and what a session holds, and holds what it is given while it runs.
            let reading = memory::reserve_read();
            diacraft_vsdx::read(after, &reading.limits()).map(|(doc, _)| doc).map_err(|e| e.class())
        }
        Format::Odg => diacraft_odg::read(after, &diacraft_odg::Limits::default()).map(|(doc, _)| doc).map_err(|e| e.class()),
    };
    match read {
        Ok(read) => {
            let compared = compare_models(before, &read, written);
            json!({ "same": compared["equal"], "differ": compared["differ"], "differ_count": compared["differ_count"] })
        }
        Err(class) => json!({ "same": null, "class": class }),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/roundtrip/native/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/apps/diacraft-cli/src/roundtrip/native/kani_proofs.rs"]
mod kani_proofs;
