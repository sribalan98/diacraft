//! Exporting from the window: a page as a picture, the drawing as a draw.io diagram, or its pages as one web page or one presentation, with
//! Export in the File view and in the View tab's Export group.
//!
//! The person chooses a file with the app's native Save dialog (`ExportPicker`, filtered to `EXPORT_EXTENSIONS`), on a thread of its own as
//! Open's and Save's are, and the window runs the engine's `file.export` (`docs/commands/file.md`); a web page is asked about first on the
//! Save as Web Page card (`web_export.rs`), and what a diagram could not keep is shown in the save note's card (`save_note.rs`). **The export
//! is made off the UI thread**, since it scans the machine's fonts and draws the whole page, which can take seconds: in a session of its own
//! that holds a copy of the document (cheap, as pages are shared), so the drawing in the window is never touched, locked or waited for.
//! Failures are told in words for a person, with no command id, class or path (`export_failure_text`). The browser has no dialog: the page's
//! host (or the window's card) names the file, and the export runs on the page's thread a frame after the work notice (`file_host.rs`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::file_access::{Access, allow};
use diacraft_engine::{EngineError, Session, guard, shown};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::{is_drawio, stem_of};

/// The kinds of file the engine writes an export as, by extension: the pictures of a page, a web page of the drawing (`.htm` is its other name), a presentation of its pages and a diagram of the drawing. The Save
/// dialog's filters and the window's check of a chosen name are these (a diagram called `.dio` is taken too).
pub(crate) const EXPORT_EXTENSIONS: [&str; 8] = ["png", "svg", "pdf", "html", "htm", "pptx", "drawio", "excalidraw"];

/// The extension a name chosen without one gets: a picture of the page the people can open anywhere.
pub(crate) const DEFAULT_EXTENSION: &str = "png";

/// An export under way: the file's name for the words that tell its end, the path it writes (a host hands that file over when it is done, `file_host.rs`), and the answer to come.
struct ExportJob {
    name: String,
    path: PathBuf,
    rx: Receiver<Result<Value, EngineError>>,
    /// Whether to show the file in the browser once it is written (a web page, with the card's tick on and the app able to).
    open: bool,
    /// A sentence the window's notice of the export ends with, after what it says of the file.
    note: Option<&'static str>,
}

/// What the window keeps of exporting.
#[derive(Default)]
pub(crate) struct Exporting {
    picker: Option<ExportPicker>,
    /// The Save dialog of the Run Report step, filtered to CSV (`reports_run.rs`).
    pub(crate) csv_picker: Option<ExportPicker>,
    /// The Save dialog, running on its thread.
    pick: Option<Chooser>,
    /// The export, running on its thread: the file's name, and the answer to come.
    job: Option<ExportJob>,
    /// What a web page adds: its card, what it keeps for the session and the opener of the browser (`web_export.rs`).
    pub(crate) web: crate::files::web_export::WebExport,
}

/// What the name the person chose ends in.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// `.png`, `.svg`, `.pdf`, `.html`, `.htm`, `.pptx`, `.drawio`, `.dio` or `.excalidraw`, in any case.
    Kind,
    /// No extension: the window adds the default.
    None,
    /// Another extension, which the engine would refuse.
    Other(String),
}

/// What chooses the file to export to: the desktop app's native Save dialog, with the kinds as its filters. It is given the name to
/// suggest (the drawing's, with `.png`), blocks until the person chooses or cancels, and answers the path or `None`.
pub type ExportPicker = Arc<dyn Fn(String) -> Option<PathBuf> + Send + Sync>;

impl DiacraftApp {
    /// Gives the window a native Save dialog for Export. Without one (and without a host for files, `file_host.rs`), Export stays disabled.
    pub fn with_export_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.exporting.picker = Some(picker);
        self
    }

    /// Gives the window a native Save dialog for the Run Report step's Browse: it is given the name to suggest (the report's, with `.csv`) and answers the file chosen.
    /// Without one, and without a host for files, the step has no Browse and its box takes the whole path.
    pub fn with_csv_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.exporting.csv_picker = Some(picker);
        self
    }

    /// Whether the window has a dialog to name the picture with now: the app gave one, and neither it nor an export is under way. (A program
    /// that runs `file.export` with a path needs none.)
    pub(crate) fn export_dialog_available(&self) -> bool {
        (self.exporting.picker.is_some() || self.has_file_host())
            && !self.export_dialog_open()
            && !self.name_card_for(crate::host::file_host::Purpose::Export)
            && !self.exporting_now()
            && self.file_dialog().is_none()
    }

    /// Whether Export can be used now: a drawing is open (the engine's check, `command_enabled`) and the window has a dialog for it.
    pub fn can_export(&self) -> bool {
        self.command_enabled("file.export").is_ok()
    }

    /// Whether the Export dialog is on the screen (its thread has not answered yet).
    pub fn export_dialog_open(&self) -> bool {
        self.exporting.pick.is_some()
    }

    /// Whether a picture is being made and written.
    pub fn exporting_now(&self) -> bool {
        self.exporting.job.is_some()
    }

    /// Export: asks for a file with the dialog, then writes the page on view there.
    pub fn export_dialog(&mut self, ctx: &Context) {
        // The picture is of the drawing with the label being typed in it.
        self.commit_pending_text();
        if !self.can_export() {
            return;
        }
        let suggestion = self.suggested_picture_name();
        // With a host (the browser) the page names the file, or the window's own card does (`file_host.rs`).
        if self.has_file_host() {
            if self.export_dialog_available() {
                let request = crate::files::save_kinds::SaveRequest { name: suggestion, kinds: self.export_kinds(), directory: None };
                self.exporting.pick = self.ask_for_name(ctx, crate::host::file_host::Purpose::Export, request);
            }
            return;
        }
        let Some(picker) = self.exporting.picker.clone() else { return };
        match self.start_chooser(ctx, FileDialog::Export, "diacraft-export-dialog", move || picker(suggestion)) {
            Ok(chooser) => self.exporting.pick = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    /// The name the dialog starts with: the drawing's name without its type (`flow` of `flow.drawio.svg`), and `.png`.
    fn suggested_picture_name(&self) -> String {
        let name = self.display_name();
        format!("{}.{DEFAULT_EXTENSION}", stem_of(&name))
    }

    /// Takes the dialog's answer and the export's when they come. Runs before every frame.
    pub(crate) fn advance_export(&mut self, ctx: &Context) {
        self.advance_web_page_opening(ctx);
        match chooser::answered(&mut self.exporting.pick, ctx) {
            Some(Answer::Chosen(path)) => self.export_to(ctx, path),
            Some(Answer::Failed) => self.set_notice(chooser_closed()),
            Some(Answer::Nothing) | None => {}
        }
        let Some(ExportJob { name, path, rx, open, note }) = &self.exporting.job else { return };
        let outcome = match rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                Err(EngineError::Internal { cmd: "file.export".to_owned(), msg: "the export stopped without an answer".to_owned() })
            }
        };
        let (name, path, open, note) = (name.clone(), path.clone(), *open, *note);
        self.exporting.job = None;
        match outcome {
            Ok(done) => {
                self.opening.banner = None;
                let mut said = exported_text(&name, &done);
                if let Some(note) = note {
                    said = format!("{said} {note}");
                }
                self.set_notice(&said);
                // What a diagram could not keep, in the engine's words. A picture's export leaves the card of a save as it is.
                self.set_export_note(&done, &name);
                // In the browser the engine wrote the picture in memory: it is handed to the person now.
                let head = format!("Exported {name}.");
                let tail = said.strip_prefix(&head).unwrap_or_default().trim().to_owned();
                self.hand_over(ctx, &path, &head, &tail);
                // A web page is shown in the browser when the card said to and the app can (the desktop's, after the file is whole on the disk).
                if open {
                    self.open_written_page(ctx, &path);
                }
            }
            Err(e) => {
                self.opening.banner = Some(export_failure_text(&name, &e));
                self.release_file(&path);
            }
        }
    }

    /// Starts writing the page on view to `path`, on a thread. **A name with no file type gets `.png` here**: the dialog gives a name the extension of the kind chosen, so this is the
    /// fallback for one that did not. It comes after the dialog's own check of the name it was given, so when that file is there the person is asked before it is replaced.
    pub(crate) fn export_to(&mut self, ctx: &Context, path: PathBuf) {
        let name_of = |path: &Path| path.file_name().map_or_else(|| "the picture".to_owned(), |n| shown(&n.to_string_lossy(), 64));
        let Some(text) = path.to_str() else {
            self.opening.banner = Some("That file name is not text DiaCraft can use, so nothing was exported.".to_owned());
            return;
        };
        // A name with no extension gets the default; one with an extension the engine does not write is told so, in words.
        let (text, typed) = match chosen_extension(&path) {
            Chosen::Kind => (text.to_owned(), false),
            Chosen::None => (format!("{text}.{DEFAULT_EXTENSION}"), true),
            Chosen::Other(extension) => {
                self.opening.banner = Some(other_extension_text(&name_of(&path), &extension));
                return;
            }
        };
        let name = name_of(Path::new(&text));
        // The export runs on a copy of the drawing in a session that has no file, so the engine cannot know which file is the drawing's own:
        // the window does, and never writes over it (the engine's rule: "an export never writes the drawing's own file").
        if is_own_file(Path::new(&text), self.session().drawing_path()) {
            self.opening.banner = Some(own_file_text(&name));
            return;
        }
        // A web page is asked about first: which pages, the title, the shape data, the text and whether to open it (`web_export.rs`).
        if crate::files::web_export::is_web_page(Path::new(&text)) {
            self.open_web_page_card(ctx, PathBuf::from(text));
            return;
        }
        if typed && matches!(crate::dialogs::ask::is_there(&text), Ok(true)) {
            self.saving.replacing = Some(crate::dialogs::ask::Replacing::Export(PathBuf::from(text)));
            self.saving.replacing_scope = diacraft_engine::file_access::ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.export_text_to(ctx, &text);
    }

    /// Writes the page on view to `text`, whose file type is settled and which is not the drawing's own file, on a thread.
    pub(crate) fn export_text_to(&mut self, ctx: &Context, text: &str) {
        let target = Path::new(text);
        let name = shown(&target.file_name().map_or_else(|| "the picture".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
        // The copy of the drawing that writes the file does not know that it is a stencil: the drawing on view is asked here.
        if diacraft_engine::file::ExcalidrawExport::of_path(target).is_some() && self.session().is_stencil() {
            self.opening.banner = Some(format!("{name} was not exported: a stencil is not saved as an Excalidraw scene."));
            self.release_file(target);
            ctx.request_repaint();
            return;
        }
        // The picture is of the drawing with the label being typed in it.
        self.commit_pending_text();
        let Some(params) = export_params(text, self.current_page()) else { return };
        self.export_run(ctx, text, params, false);
    }

    /// Runs `file.export` with `params` to `text` on a thread, and shows the file in the browser afterwards when `open`.
    pub(crate) fn export_run(&mut self, ctx: &Context, text: &str, params: Value, open: bool) {
        let name = shown(&Path::new(text).file_name().map_or_else(|| "the picture".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
        // The page is of the drawing with the label being typed in it.
        self.commit_pending_text();
        let Some(document) = self.session().document().cloned() else { return };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = self.run_in_background("diacraft-export", move || {
            let outcome = guard::catch_panic(|| run_in_working_copy(document, "file.export", &params))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "file.export".to_owned(), msg }));
            // The window may have been closed meanwhile; there is nobody to tell.
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some(format!("{name} was not exported: this build cannot work in the background."));
            return;
        }
        self.set_work_notice(&format!("Exporting {name}..."));
        self.exporting.job = Some(ExportJob { name, path: PathBuf::from(text), rx, open, note: None });
        ctx.request_repaint();
    }

    /// Ends what the window will say of the export under way with `words`, when it is done.
    pub(crate) fn end_export_notice_with(&mut self, words: &'static str) {
        if let Some(job) = &mut self.exporting.job {
            job.note = Some(words);
        }
    }
}

/// The parameters of the export to `text`. **A diagram and a presentation hold every page, so they are given none**; a picture is of the page on view, and with no page there is nothing to export.
fn export_params(text: &str, page: Option<u32>) -> Option<Value> {
    if Path::new(text).extension().and_then(|e| e.to_str()).is_some_and(|ext| is_drawio(ext) || ext.eq_ignore_ascii_case("pptx")) {
        return Some(json!({ "path": text }));
    }
    page.map(|page| json!({ "path": text, "page": page }))
}

/// Runs `command` with `params` on a copy of the drawing, in a session of its own: the engine's command, and nothing else, does it.
/// The session has no file of its own, so a link named like a picture that leads to the drawing's file is refused as any link is.
pub(crate) fn run_in_working_copy(document: diacraft_engine::doc::Document, command: &str, params: &Value) -> Result<Value, EngineError> {
    // A copy that nobody saves: it is not held to what a save of the drawing writes.
    let mut session = Session::working_copy();
    session.execute("file.new", &json!({}))?;
    session.edit("Copy of the drawing", |doc| {
        *doc = document;
        Ok(())
    })?;
    session.execute(command, params)
}

/// Whether writing to `target` would replace the drawing that is open: it is the file the drawing came from or was last saved to, by its path
/// or by where the paths lead (a link, a `..`, another spelling). The engine's own rule, which a session with no file cannot apply. **A program's
/// path outside the folders granted is not followed** to find that out: the write that comes after refuses it.
pub(crate) fn is_own_file(target: &Path, own: Option<&Path>) -> bool {
    let Some(own) = own else { return false };
    if target == own {
        return true;
    }
    let Ok(real) = allow(target, Access::Write) else { return false };
    matches!((std::fs::canonicalize(real), std::fs::canonicalize(own)), (Ok(a), Ok(b)) if a == b)
}

/// What a person is told when the file they chose is the drawing's own.
pub(crate) fn own_file_text(name: &str) -> String {
    format!("{name} was not exported: that is the drawing's own file, which an export never writes. Choose another name.")
}

pub(crate) fn chosen_extension(path: &Path) -> Chosen {
    let Some(extension) = path.extension() else { return Chosen::None };
    let extension = extension.to_string_lossy();
    let known = EXPORT_EXTENSIONS.iter().any(|k| k.eq_ignore_ascii_case(&extension)) || is_drawio(&extension);
    if known { Chosen::Kind } else { Chosen::Other(shown(&extension, 16)) }
}

/// What a person is told when the name they chose ends in something an export is not written as.
pub(crate) fn other_extension_text(name: &str, extension: &str) -> String {
    format!(
        "{name} was not exported: Export writes a PNG, SVG or PDF picture of a page, a .html web page or a .pptx presentation of the drawing, a .drawio copy of it or an .excalidraw scene of a page, and \".{extension}\" is none of them. Name the file with .png, .svg, .pdf, .html, .pptx, .drawio or .excalidraw."
    )
}

/// "Exported plan.png.", which the browser puts its word on the download after, and, when the page has things DiaCraft left out or drew approximately, how many kinds. For a presentation, also which of its slides are hidden and how many custom
/// properties it has no place for.
pub(crate) fn exported_text(name: &str, done: &Value) -> String {
    let place = if done.get("slides").is_some() { "on the pages" } else { "on the page" };
    let mut words = format!("Exported {name}.");
    match skipped_kinds(done) {
        0 => {}
        1 => words.push_str(&format!(" One kind of thing {place} was left out or drawn approximately.")),
        n => words.push_str(&format!(" {n} kinds of things {place} were left out or drawn approximately.")),
    }
    for sentence in [hidden_slides_text(done), properties_left_out_text(done)].into_iter().flatten() {
        words.push(' ');
        words.push_str(&sentence);
    }
    words
}

/// Which pages of a presentation are marked hidden, with at most two names. `None` when none is.
fn hidden_slides_text(done: &Value) -> Option<String> {
    let hidden = done.get("hidden")?.as_array()?;
    let name = |at: usize| hidden.get(at).and_then(|page| page.get("name")).and_then(Value::as_str).map(|name| shown(name, 64)).unwrap_or_default();
    let names = match hidden.len() {
        0 => return None,
        1 => return Some(format!("One page is marked hidden, so its slide is hidden: {}.", name(0))),
        2 => format!("{} and {}", name(0), name(1)),
        n => format!("{}, {} and {} more", name(0), name(1), n.saturating_sub(2)),
    };
    Some(format!("{} pages are marked hidden, so their slides are hidden: {names}.", hidden.len()))
}

/// How many custom properties a presentation left out. `None` when it left out none. The answer names at most 20.
fn properties_left_out_text(done: &Value) -> Option<String> {
    match done.get("properties_left_out")?.as_array()?.len() {
        0 => None,
        1 => Some("One custom property was left out.".to_owned()),
        n if n < 20 => Some(format!("{n} custom properties were left out.")),
        _ => Some("20 or more custom properties were left out.".to_owned()),
    }
}

fn skipped_kinds(done: &Value) -> usize {
    done.get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count())
}

/// What a person is told when an export did not work: the engine's own words (they hold no path and no class), as a sentence.
pub(crate) fn export_failure_text(name: &str, error: &EngineError) -> String {
    let sentence = |msg: &str| {
        let mut chars = msg.trim().chars();
        let text = chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect());
        if text.ends_with('.') { text } else { format!("{text}.") }
    };
    match &error.clone().without_past_steps() {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => {
            format!("{name} was not exported. {} The drawing is as it was.", sentence(&shown(msg, 300)))
        }
        EngineError::Internal { .. } => {
            format!(
                "DiaCraft met an internal problem while exporting {name}, so it was not written. The drawing is as it was. Please report this bug."
            )
        }
        other => format!("{name} was not exported: {}.", shown(&other.to_string(), 300)),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/export/tests.rs"]
mod tests;
