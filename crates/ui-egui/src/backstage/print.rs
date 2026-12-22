//! Printing from the window: the Print view of the File view, its settings, and the job that sends a drawing to a printer or to a PDF.
//!
//! The engine plans the print (`docs/commands/file.md`, Printing); the window shows it in the preview
//! (`print_preview.rs`, `print_view.rs`) and, on Print, makes the PDF a printer is given and hands it to the desktop app's
//! [`PrintService`]. A window with no service offers Save as PDF alone, as the web does. Everything slow (listing the printers, the
//! PDF's file dialog, drawing the pages, sending the job) runs on a thread of its own, and a frame never waits for it.
//! The settings are the window's and are not saved with the drawing: paper, orientation, margins and scale are the page's own cells,
//! which Page Setup changes. The window commands are `window.backstage` (page `Print`), `print.set` and `print.start`
//! (`docs/commands/window.md`); the view's rows follow.

mod duplex;
mod header_footer;
mod page_range;
mod print_cancel;
mod print_choices;
mod print_fonts;
pub(crate) mod print_preview;
mod print_refusal;
pub(crate) mod print_view;
mod printer_info;
mod printer_paper;
mod set;

pub use duplex::Duplex;
pub use print_cancel::PrintCancel;
pub use printer_info::PrinterInfo;

pub(crate) use page_range::PageRange;
pub(crate) use print_choices::PrintChoices;
use set::{answer_print_set, apply_custom_print, apply_print_set, parse_print_choices, parse_sheet_and_zoom};

pub(crate) use print_fonts::PrintFonts;
use print_refusal::print_refusal;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::doc::Document;
use diacraft_engine::print::{JobPlan, Pages, PrintColor, PrintOptions, PrintOrigin, TextMode, failure_words, print_snapshot, printable_pages};
use diacraft_engine::{EngineError, guard, shown};
use egui::Context;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::backstage::print::print_preview::Preview;
use crate::commands::bad;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::export::ExportPicker;
use crate::files::file_dialog::FileDialog;

/// The most copies of a print.
pub(crate) const MAX_COPIES: u32 = 999;

/// What the person picks to print to when the service lists no printer, or to save what a printer would be given.
pub(crate) const PDF_WORD: &str = "pdf";

/// The least and most zoom of the preview, in percent. 100 is a sheet at its real size (96 points to an inch).
pub(crate) const MIN_ZOOM: f64 = 25.0;
pub(crate) const MAX_ZOOM: f64 = 400.0;

/// A job for the spooler: the PDF goes with it. `paper`: its sheets' paper in inches, shorter side first, for the spooler (`None`: the printer's).
#[derive(Clone, Debug, PartialEq)]
pub struct PrintJob {
    /// `None`: the system's default printer.
    pub printer: Option<String>,
    /// The job's name in the print queue.
    pub title: String,
    pub copies: u32,
    pub collate: bool,
    pub duplex: Duplex,
    pub grayscale: bool,
    pub paper: Option<(f64, f64)>,
}

/// The system's printing, as the desktop app supplies it. Both calls block, and the window calls them on a thread of its own.
pub trait PrintService: Send + Sync {
    /// The printers the system knows, with the default marked.
    fn printers(&self) -> Vec<PrinterInfo>;

    /// Sends `pdf` (a page for each sheet, all of one paper) as `job`. Gives the spooler's message, or the words of why it did not.
    fn submit(&self, pdf: &[u8], job: &PrintJob, cancel: &PrintCancel) -> Result<String, String>;
}

/// Where the print goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    Printer(String),
    /// A PDF file of what a printer would be given.
    Pdf,
}

/// The printers: not asked for yet, being listed, or listed.
enum Printers {
    Unknown,
    Loading(Receiver<Vec<PrinterInfo>>),
    Ready(Vec<PrinterInfo>),
}

/// A plan, and what it is of: the drawing, print scope and visible source and clock fields.
struct Planned {
    key: (u64, u64, Pages),
    source: Option<PathBuf>,
    unsaved_name: Option<String>,
    clock_key: Option<String>,
    plan: Result<Arc<JobPlan>, String>,
}

/// A job under way.
struct Running {
    /// What it prints to, for the words that tell its end.
    to: String,
    /// The PDF it writes, when it writes one: a host (the browser) hands it over when the job ends.
    pdf: Option<PathBuf>,
    rx: Receiver<Result<Sent, String>>,
    cancel: Arc<PrintCancel>,
}

/// What a job did.
struct Sent {
    sheets: usize,
    jobs: usize,
    receipts: Vec<String>,
    /// How many kinds of thing the pages left out or drew approximately.
    approximated: usize,
}

/// What the window keeps of printing.
pub(crate) struct PrintState {
    pub(crate) service: Option<Arc<dyn PrintService>>,
    pub(crate) pdf_picker: Option<ExportPicker>,
    pub(crate) choices: PrintChoices,
    printers: Printers,
    planned: Option<Planned>,
    pub(crate) header_footer: Option<header_footer::Dialog>,
    /// What the last plan printed, and a count that moves each time that changes: the preview's pictures are of a scope, so that the first sheet of
    /// Current View is not shown in place of the first sheet of Print All Pages.
    last_scope: Option<Pages>,
    pub(crate) scope_serial: u64,
    /// A count that moves when the date and time fields of the plan's header and footer tell another moment.
    pub(crate) clock_serial: u64,
    /// The sheet on view in the preview, from 0.
    pub(crate) sheet: usize,
    /// The preview's zoom in percent, or `None` for the whole sheet in the area.
    pub(crate) zoom: Option<f64>,
    pub(crate) pan: egui::Vec2,
    pub(crate) preview: Preview,
    /// The Save dialog of a PDF, on its thread.
    pdf_pick: Option<Chooser>,
    running: Option<Running>,
    /// `print.start` asked for a print: the next frame begins it (the window command has no context to start a thread with). The file a program names is written in that
    /// later frame, so the automation roots in force when it asked go with it (`file_access::ScopeHandle`).
    want: Option<(Option<String>, diacraft_engine::file_access::ScopeHandle)>,
    /// The faces the job's text is laid out in.
    pub(crate) fonts: PrintFonts,
    /// How the last job ended, in words.
    pub(crate) outcome: Option<String>,
}

/// Which of Custom Print's spinners is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spinner {
    From,
    To,
}

impl PrintState {
    /// The printers listed, if they have been.
    pub(crate) fn printer_list(&self) -> Option<&[PrinterInfo]> {
        match &self.printers {
            Printers::Ready(list) => Some(list),
            _ => None,
        }
    }

    pub(crate) fn printers_loading(&self) -> bool {
        matches!(self.printers, Printers::Loading(_))
    }

    /// Another drawing replaced the old one: its plan, its sheets and what was last said of printing it are forgotten, and the sheet on view is the first.
    pub(crate) fn began_another_drawing(&mut self) {
        self.planned = None;
        self.sheet = 0;
        self.pan = egui::Vec2::ZERO;
        self.preview.reset();
        self.outcome = None;
    }

    /// Forgets the printers, so that they are listed again.
    pub(crate) fn forget_printers(&mut self) {
        if !self.printers_loading() {
            self.printers = Printers::Unknown;
        }
    }

    /// What the choices come to, as `print.set` reads it back.
    pub(crate) fn destination_word(&self) -> Option<String> {
        self.choices.destination.as_ref().map(|d| match d {
            Destination::Printer(name) => name.clone(),
            Destination::Pdf => PDF_WORD.to_owned(),
        })
    }
}

impl DiacraftApp {
    /// Gives the window the system's printing. Without it the Print view offers the PDF alone.
    pub fn with_print_service(mut self, service: Arc<dyn PrintService>) -> DiacraftApp {
        self.ui.print.service = Some(service);
        self
    }

    /// Gives the window a native Save dialog to name the PDF of Save as PDF with. Without one, a PDF is written only to a path a program names.
    pub fn with_print_pdf_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.ui.print.pdf_picker = Some(picker);
        self
    }

    /// Whether anything of printing is still under way on another thread, or asked for and not begun: the printers being listed, the dialog of a PDF, a
    /// job, a preview being drawn. A test waits for it to be false.
    pub fn print_working(&self) -> bool {
        let p = &self.ui.print;
        p.printers_loading() || p.pdf_pick.is_some() || p.running.is_some() || p.want.is_some() || p.preview.busy()
    }

    /// Whether a print job (not a preview) is under way.
    pub fn printing_now(&self) -> bool {
        self.ui.print.running.is_some()
    }

    /// Whether the Save dialog of a PDF is on the screen.
    pub(crate) fn print_dialog_open(&self) -> bool {
        self.ui.print.pdf_pick.is_some()
    }

    /// Whether a print can begin now, by a program that names the file of a PDF itself: a drawing, a plan, nothing under way, and a service for a
    /// printer.
    fn print_ready(&mut self) -> bool {
        if self.ui.print.running.is_some()
            || self.print_dialog_open()
            || self.name_card_for(crate::host::file_host::Purpose::PrintPdf)
            || self.session().document().is_none()
        {
            return false;
        }
        if self.print_plan().is_err() {
            return false;
        }
        match self.ui.print.choices.destination {
            Some(Destination::Printer(_)) => self.ui.print.service.is_some(),
            Some(Destination::Pdf) => true,
            None => false,
        }
    }

    /// Whether Print can be pressed now: a print can begin, and a PDF has a dialog to name its file with.
    pub(crate) fn can_print(&mut self) -> bool {
        // A PDF is named with a file dialog, and one file dialog is open at a time (`file_dialog.rs`); a printer needs none.
        self.print_ready()
            && (self.ui.print.choices.destination != Some(Destination::Pdf)
                || ((self.ui.print.pdf_picker.is_some() || self.has_file_host()) && self.file_dialog().is_none()))
    }

    /// Whether the File view can show the Print page: a drawing is open.
    pub(crate) fn can_open_print(&self) -> bool {
        self.session().document().is_some()
    }

    /// Shows the Print page of the File view (Ctrl+P): a label being typed is sent first, and the sheet on view starts at the first.
    pub(crate) fn open_print_view(&mut self) {
        if !self.can_open_print() {
            return;
        }
        self.commit_pending_text();
        if self.ui.backstage != Some(crate::state::BackstagePage::Print) {
            self.ui.print.sheet = 0;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        self.ui.backstage = Some(crate::state::BackstagePage::Print);
    }

    /// What the choices print now: the page on view, the part of it the drawing area shows and the shapes selected on it are the window's.
    pub(crate) fn print_pages(&mut self) -> Pages {
        let c = &self.ui.print.choices;
        let (range, from, to) = (c.range, c.from, c.to);
        let page = self.current_page();
        match (range, page) {
            (PageRange::All, _) => Pages::All,
            (PageRange::Custom, _) => Pages::Custom { from, to },
            (PageRange::Current, Some(id)) => Pages::One(id),
            (PageRange::View, Some(id)) => Pages::View { page: id, area: self.part_in_view(id) },
            (PageRange::Selection, Some(id)) => Pages::Selection { page: id, shapes: self.selection_here().map(|(_, ids)| ids).unwrap_or_default() },
            (_, None) => Pages::All,
        }
    }

    /// The part of `page` the drawing area shows, in its paper inches (y up): the page's view, or the whole page fitted where it has none yet.
    fn part_in_view(&mut self, page: u32) -> diacraft_engine::print::Rect {
        let area = self.view_area();
        let size = self.current_page_size();
        let view = self.ui.views.get(&page).copied().unwrap_or_else(|| crate::canvas::view::View::fit_page(area, size));
        let ((x0, y0), (x1, y1)) = view.visible(area);
        diacraft_engine::print::Rect::new(x0, y0, x1, y1)
    }

    /// How many pages a print of the whole drawing covers: what Custom Print counts its pages among.
    pub(crate) fn printable_page_count(&self) -> usize {
        self.session().document().map_or(0, |doc| printable_pages(doc).len())
    }

    /// What the fields of a print are told of the drawing: its file and the moment of the print, and for a drawing with no file the name its Save
    /// offers (`Drawing1.diacraft`), which `&f` and `&e` print ((f)).
    pub fn print_origin(&self) -> PrintOrigin {
        let mut origin = PrintOrigin::from_session(self.session());
        origin.region = self.print_region();
        if origin.source.is_none() && self.session().document().is_some() {
            origin.unsaved_name = Some(self.suggested_file_name());
        }
        origin
    }

    /// What a print of the choices puts on paper now, kept until the drawing or what is printed changes (the page on view, the part in view, the
    /// selection, the range). The words of why not, when it cannot be planned.
    pub(crate) fn print_plan(&mut self) -> Result<Arc<JobPlan>, String> {
        if self.session().document().is_none() {
            return Err("There is no drawing to print.".to_owned());
        }
        let pages = self.print_pages();
        if self.ui.print.last_scope.as_ref() != Some(&pages) {
            self.ui.print.scope_serial = self.ui.print.scope_serial.wrapping_add(1);
            self.ui.print.last_scope = Some(pages.clone());
        }
        let key = (self.ui.pictures.generation(), self.session().revision(), pages);
        let origin = self.print_origin();
        let clock_key = self.session().document().and_then(|doc| origin.preview_clock_key(doc));
        if let Some(p) = &self.ui.print.planned {
            let renamed = p.source != origin.source || p.unsaved_name != origin.unsaved_name;
            let clock_moved = p.clock_key != clock_key;
            if p.key == key && !renamed && !clock_moved {
                return p.plan.clone();
            }
            if renamed {
                self.ui.print.scope_serial = self.ui.print.scope_serial.wrapping_add(1);
            }
            // Not the scope's count: the sheet of the moment before stays on view until this moment's is drawn (`print_preview.rs`).
            if clock_moved {
                self.ui.print.clock_serial = self.ui.print.clock_serial.wrapping_add(1);
            }
        }
        let Some(doc) = self.session().document() else { return Err("There is no drawing to print.".to_owned()) };
        let plan = diacraft_engine::print::plan_with_origin(doc, key.2.clone(), &origin).map(Arc::new).map_err(|e| sentence(&e.to_string()));
        self.ui.print.planned = Some(Planned { key, source: origin.source, unsaved_name: origin.unsaved_name, clock_key, plan: plan.clone() });
        plan
    }

    /// Starts listing the printers if they have not been (on a thread: the spooler may be slow). Without a service there are none to list.
    pub(crate) fn print_list_printers(&mut self, ctx: &Context) {
        if !matches!(self.ui.print.printers, Printers::Unknown) {
            return;
        }
        let Some(service) = self.ui.print.service.clone() else {
            self.ui.print.printers = Printers::Ready(Vec::new());
            self.choose_default_destination();
            return;
        };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-printers".into()).spawn(move || {
            // A service that panics lists no printers.
            let list = guard::catch_panic(|| service.printers()).unwrap_or_default();
            let _ = tx.send(list);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.ui.print.printers = Printers::Loading(rx),
            Err(_) => {
                self.ui.print.printers = Printers::Ready(Vec::new());
                self.choose_default_destination();
            }
        }
    }

    /// The system's default printer, else the first, else a PDF: what the person starts with, unless they have chosen.
    fn choose_default_destination(&mut self) {
        if self.ui.print.choices.destination.is_some() {
            return;
        }
        let chosen = match self.ui.print.printer_list() {
            Some(list) => list.iter().find(|p| p.default).or(list.first()).map(|p| Destination::Printer(p.name.clone())),
            None => None,
        };
        self.ui.print.choices.destination = Some(chosen.unwrap_or(Destination::Pdf));
    }

    /// Takes the answers of the threads: the printers, the dialog of a PDF, the job. Runs before every frame; each thread asks for a
    /// frame when it answers.
    pub(crate) fn advance_print(&mut self, ctx: &Context) {
        if let Printers::Loading(rx) = &self.ui.print.printers {
            match rx.try_recv() {
                Ok(list) => {
                    self.ui.print.printers = Printers::Ready(list);
                    // A destination that is a printer the list no longer has is dropped.
                    if let (Some(Destination::Printer(name)), Some(list)) = (&self.ui.print.choices.destination, self.ui.print.printer_list())
                        && !list.iter().any(|p| &p.name == name)
                    {
                        self.ui.print.choices.destination = None;
                    }
                    self.choose_default_destination();
                    ctx.request_repaint();
                }
                Err(TryRecvError::Disconnected) => {
                    self.ui.print.printers = Printers::Ready(Vec::new());
                    self.choose_default_destination();
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        match chooser::answered(&mut self.ui.print.pdf_pick, ctx) {
            Some(Answer::Chosen(path)) => self.print_pdf_to(ctx, path),
            Some(Answer::Failed) => self.set_notice(chooser_closed()),
            Some(Answer::Nothing) | None => {}
        }
        if let Some((path, scope)) = self.ui.print.want.take() {
            scope.run(|| self.begin_print(ctx, path));
        }
        self.advance_print_job(ctx);
    }

    fn advance_print_job(&mut self, ctx: &Context) {
        let Some(running) = &self.ui.print.running else { return };
        let outcome = match running.rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => Err("the print stopped without an answer".to_owned()),
        };
        let (to, pdf) = (running.to.clone(), running.pdf.clone());
        self.ui.print.running = None;
        let name = self.display_name();
        match outcome {
            Ok(sent) => {
                let text = sent_text(&name, &to, &sent);
                self.opening.banner = None;
                self.ui.print.outcome = Some(text.clone());
                self.set_notice(&text);
                // In the browser the engine wrote the PDF in memory: it is handed to the person now.
                if let Some(pdf) = pdf {
                    self.hand_over(ctx, &pdf, &text, "");
                }
            }
            Err(why) => {
                if let Some(pdf) = pdf {
                    self.release_file(&pdf);
                }
                let text = format!("{name} was not printed to {to}. {}", sentence(&shown(&why, 300)));
                self.ui.print.outcome = Some(text.clone());
                self.opening.banner = Some(text);
            }
        }
        ctx.request_repaint();
    }

    /// Print: begins the job for the destination. A PDF with no path asks for one with the Save dialog; a program's path skips it.
    pub(crate) fn begin_print(&mut self, ctx: &Context, path: Option<String>) {
        self.commit_pending_text();
        // A PDF with no name asks with a file dialog, and one is open at a time (`file_dialog.rs`): the person is told why nothing happened.
        if path.is_none() && self.ui.print.choices.destination == Some(Destination::Pdf) && self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        // The button needs a dialog for a PDF; a program that names the file does not.
        if !(if path.is_some() { self.print_ready() } else { self.can_print() }) {
            return;
        }
        match self.ui.print.choices.destination.clone() {
            Some(Destination::Printer(name)) => self.print_to_printer(ctx, name),
            Some(Destination::Pdf) => match path {
                Some(path) => self.print_pdf_text(ctx, &path),
                None => self.ask_for_pdf(ctx),
            },
            None => {}
        }
    }

    /// The Save dialog of a PDF, on its thread.
    fn ask_for_pdf(&mut self, ctx: &Context) {
        let suggestion =
            format!("{}.pdf", Path::new(&self.display_name()).file_stem().map_or_else(|| "Drawing".into(), |s| s.to_string_lossy().into_owned()));
        // With a host (the browser) the page names the file, or the window's own card does (`file_host.rs`).
        if self.has_file_host() {
            let request = crate::files::save_kinds::SaveRequest { name: suggestion, kinds: DiacraftApp::pdf_kinds(), directory: None };
            self.ui.print.pdf_pick = self.ask_for_name(ctx, crate::host::file_host::Purpose::PrintPdf, request);
            return;
        }
        let Some(picker) = self.ui.print.pdf_picker.clone() else { return };
        match self.start_chooser(ctx, FileDialog::Print, "diacraft-print-dialog", move || picker(suggestion)) {
            Ok(chooser) => self.ui.print.pdf_pick = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    /// The file a person chose for the PDF: the type is `.pdf`, added when the name has none; any other type is told in words.
    pub(crate) fn print_pdf_to(&mut self, ctx: &Context, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some("That file name is not text DiaCraft can use, so nothing was printed.".to_owned());
            return;
        };
        let name = path.file_name().map_or_else(|| "the PDF".to_owned(), |n| shown(&n.to_string_lossy(), 64));
        let (text, typed) = match path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()) {
            Some(e) if e == "pdf" => (text.to_owned(), false),
            None => (format!("{text}.pdf"), true),
            Some(other) => {
                self.opening.banner = Some(format!(
                    "{name} was not printed: what a printer would be given is saved as a PDF, and \".{}\" is not one. Name the file with .pdf.",
                    shown(&other, 16)
                ));
                return;
            }
        };
        if crate::files::export::is_own_file(Path::new(&text), self.session().drawing_path()) {
            let name = shown(&Path::new(&text).file_name().map_or_else(|| "that file".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
            self.opening.banner =
                Some(format!("{name} was not printed: that is the drawing's own file, which a print never writes. Choose another name."));
            return;
        }
        if typed && matches!(crate::dialogs::ask::is_there(&text), Ok(true)) {
            self.saving.replacing = Some(crate::dialogs::ask::Replacing::Print(PathBuf::from(text)));
            self.saving.replacing_scope = diacraft_engine::file_access::ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.print_pdf_text(ctx, &text);
    }

    /// Writes what a printer would be given to `text`, a PDF, with the engine's `file.print` operation, on a thread that holds a
    /// copy of the drawing (as an export does), so that the window is never held. The path has an export's rules: the drawing's own
    /// file is never written, and a link is refused.
    pub(crate) fn print_pdf_text(&mut self, ctx: &Context, text: &str) {
        self.commit_pending_text();
        let name = shown(&Path::new(text).file_name().map_or_else(|| "the PDF".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
        if crate::files::export::is_own_file(Path::new(text), self.session().drawing_path()) {
            self.opening.banner =
                Some(format!("{name} was not printed: that is the drawing's own file, which a print never writes. Choose another name."));
            return;
        }
        let Some(document) = self.session().document().cloned() else { return };
        let origin = self.print_origin();
        let mut params = self.print_pages().params();
        params.insert("path".to_owned(), json!(text));
        params.insert("color".to_owned(), json!(self.ui.print.choices.color().word()));
        let params = Value::Object(params);
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = self.run_in_background("diacraft-print-pdf", move || {
            let outcome = guard::catch_panic(|| print_snapshot(&document, &origin, &params))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "file.print".to_owned(), msg }));
            let outcome = outcome.map_err(print_refusal);
            let _ = tx.send(outcome.map(|done| sent_from_command(&done)));
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some(format!("{name} was not printed: this build cannot work in the background."));
            return;
        }
        self.ui.print.outcome = None;
        self.set_work_notice(&format!("Saving {name}..."));
        self.ui.print.running = Some(Running { to: name, pdf: Some(PathBuf::from(text)), rx, cancel: Arc::new(PrintCancel::new()) });
        ctx.request_repaint();
    }

    /// Sends the drawing to `printer`: the PDF of each run of sheets that share a paper, as a job each, on a thread.
    fn print_to_printer(&mut self, ctx: &Context, printer: String) {
        let Some(service) = self.ui.print.service.clone() else { return };
        let Some(document) = self.session().document().cloned() else { return };
        let pages = self.print_pages();
        let origin = self.print_origin();
        let c = self.ui.print.choices.clone();
        let job = PrintJob {
            printer: Some(printer.clone()),
            title: shown(&self.display_name(), 120),
            copies: c.copies.clamp(1, MAX_COPIES),
            collate: c.collate,
            duplex: c.duplex,
            grayscale: c.grayscale,
            paper: None,
        };
        let fonts = self.ui.print.fonts.clone();
        let cancel = Arc::new(PrintCancel::new());
        let (tx, rx) = channel();
        let (wake, held) = (ctx.clone(), Arc::clone(&cancel));
        let spawned = std::thread::Builder::new().name("diacraft-print".into()).spawn(move || {
            let outcome =
                guard::catch_panic(|| send_to_printer(service.as_ref(), &document, pages, &origin, &job, fonts, &held)).unwrap_or_else(|msg| {
                    Err(format!("DiaCraft met an internal problem while printing ({}). Please report this bug.", shown(&msg, 120)))
                });
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some("The drawing was not printed: this build cannot work in the background.".to_owned());
            return;
        }
        let label =
            self.ui.print.printer_list().and_then(|l| l.iter().find(|p| p.name == printer)).map_or_else(|| printer.clone(), |p| p.shown().to_owned());
        self.ui.print.outcome = None;
        self.set_work_notice(&format!("Sending {} to {}...", self.display_name(), shown(&label, 64)));
        self.ui.print.running = Some(Running { to: shown(&label, 64), pdf: None, rx, cancel });
        ctx.request_repaint();
    }

    /// Stops the job under way, if it has not reached the spooler.
    pub(crate) fn cancel_print(&mut self) {
        if let Some(running) = &self.ui.print.running {
            running.cancel.cancel();
        }
    }

    /// `print.set`: the choices and the sheet on view.
    pub(crate) fn print_set(&mut self, p: &Map<String, Value>) -> Result<(), EngineError> {
        let mut next = parse_print_choices(self, p)?;
        apply_custom_print(self, p, &mut next)?;
        let (sheet, zoom) = parse_sheet_and_zoom(p)?;
        apply_print_set(self, next, sheet, zoom);
        answer_print_set(self)
    }

    /// `print.start`: asks for the print; the next frame begins it.
    pub(crate) fn print_start(&mut self, p: &Map<String, Value>) -> Result<(), EngineError> {
        const ID: &str = "print.start";
        let path = match p.get("path") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err(bad(ID, "`path` must be text")),
        };
        if self.ui.print.running.is_some() {
            return Err(EngineError::Failed { cmd: ID.to_owned(), msg: "a print is already under way".to_owned() });
        }
        if let Err(why) = self.print_plan() {
            return Err(EngineError::Failed { cmd: ID.to_owned(), msg: why });
        }
        match &self.ui.print.choices.destination {
            Some(Destination::Pdf) if path.is_none() => {
                return Err(bad(ID, "the destination is a PDF: give `path`, the file to write (a program opens no dialog)"));
            }
            Some(Destination::Printer(_)) if path.is_some() => return Err(bad(ID, "`path` is for a PDF; the destination is a printer")),
            Some(Destination::Printer(_)) if self.ui.print.service.is_none() => {
                return Err(EngineError::Failed { cmd: ID.to_owned(), msg: "this window has no printing service".to_owned() });
            }
            Some(_) => {}
            None => {
                return Err(EngineError::Failed {
                    cmd: ID.to_owned(),
                    msg: "no destination is chosen yet: the printers are still being listed, or `print.set` with `printer`".to_owned(),
                });
            }
        }
        self.ui.print.want = Some((path, diacraft_engine::file_access::ScopeHandle::capture()));
        Ok(())
    }

    /// The Print view's state as `window_state` gives it.
    pub(crate) fn print_state_json(&self) -> Value {
        let p = &self.ui.print;
        let (sheets, plan_error) = match p.planned.as_ref().map(|x| &x.plan) {
            Some(Ok(plan)) => (Some(plan.sheet_count()), None),
            Some(Err(why)) => (None, Some(why.clone())),
            None => (None, None),
        };
        // What the plan prints: its pages, the part in view of Current View and the shapes of Print Selection.
        let plan = p.planned.as_ref().and_then(|x| x.plan.as_ref().ok());
        let planned_pages = plan.map(|plan| plan.pages.iter().map(|page| page.page).collect::<Vec<u32>>());
        let area = plan.and_then(|plan| plan.pages.first()).and_then(|page| page.area).map(diacraft_engine::print::area_json);
        let shapes = plan
            .and_then(|plan| plan.pages.first())
            .and_then(|page| page.sheets.first())
            .and_then(|sheet| sheet.shapes.as_ref())
            .map(|ids| ids.to_vec());
        json!({
            "destination": p.destination_word(),
            "copies": p.choices.copies,
            "collate": p.choices.collate,
            "two_sided": p.choices.duplex.word(),
            "color": if p.choices.grayscale { "grayscale" } else { "color" },
            "pages": p.choices.range.word(),
            "from": p.choices.from,
            "to": p.choices.to,
            "planned": planned_pages,
            "area": area,
            "shapes": shapes,
            "sheet": p.sheet + 1,
            "sheets": sheets,
            "zoom": p.zoom,
            "plan_error": plan_error,
            "printers": p.printer_list().map(|l| l.iter().map(|q| q.name.clone()).collect::<Vec<_>>()),
            "service": p.service.is_some(),
            "busy": self.print_working(),
            "last": p.outcome,
            "preview": {
                "requested": p.preview.requested,
                "received": p.preview.received,
                "drawn": p.preview.shown_for(self.ui.pictures.generation(), p.scope_serial, p.sheet).is_some(),
                "lost": p.preview.lost(),
            },
        })
    }
}

impl Default for PrintState {
    fn default() -> PrintState {
        PrintState {
            service: None,
            pdf_picker: None,
            choices: PrintChoices::default(),
            printers: Printers::Unknown,
            planned: None,
            header_footer: None,
            last_scope: None,
            scope_serial: 0,
            clock_serial: 0,
            sheet: 0,
            zoom: None,
            pan: egui::Vec2::ZERO,
            preview: Preview::threaded(),
            pdf_pick: None,
            running: None,
            want: None,
            fonts: PrintFonts::System,
            outcome: None,
        }
    }
}

/// Custom Print's Pages and to after a press of a spinner's button (`up` or down), among `count` pages: each stays from 1 to `count` (a press
/// past an end changes nothing), Pages raised past to takes to with it, and to lowered under Pages takes Pages with it, so the range never runs
/// backwards. A range that ran backwards or past `count` before is put right by the press.
pub(crate) fn spin((from, to): (u32, u32), count: u32, which: Spinner, up: bool) -> (u32, u32) {
    let count = count.max(1);
    let (from, to) = (from.clamp(1, count), to.clamp(1, count));
    match (which, up) {
        (Spinner::From, true) => {
            let from = from.saturating_add(1).min(count);
            (from, to.max(from))
        }
        (Spinner::From, false) => {
            let from = from.saturating_sub(1).max(1);
            (from, to.max(from))
        }
        (Spinner::To, true) => {
            let to = to.saturating_add(1).min(count);
            (from.min(to), to)
        }
        (Spinner::To, false) => {
            let to = to.saturating_sub(1).max(1);
            (from.min(to), to)
        }
    }
}

/// A sentence: the first letter up, a full stop at the end.
pub(crate) fn sentence(msg: &str) -> String {
    let mut chars = msg.trim().chars();
    let text = chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect());
    if text.ends_with('.') { text } else { format!("{text}.") }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// "Sent plan.vsdx to Office: 6 sheets." and, when pages left something out, how many kinds.
fn sent_text(name: &str, to: &str, sent: &Sent) -> String {
    let jobs = if sent.jobs > 1 { format!(" in {}", plural(sent.jobs, "job", "jobs")) } else { String::new() };
    let verb = if to.to_ascii_lowercase().ends_with(".pdf") { "Saved" } else { "Sent" };
    let what = if verb == "Saved" { format!("Saved the print of {name} as {to}") } else { format!("Sent {name} to {to}") };
    let mut text = format!("{what}: {}{jobs}.", plural(sent.sheets, "sheet", "sheets"));
    let receipts: Vec<&str> = sent.receipts.iter().map(String::as_str).filter(|r| !r.trim().is_empty()).collect();
    if !receipts.is_empty() {
        text.push_str(&format!(" ({})", shown(&receipts.join("; "), 160)));
    }
    match sent.approximated {
        0 => {}
        1 => text.push_str(" One kind of thing on the pages was left out or drawn approximately."),
        n => text.push_str(&format!(" {n} kinds of things on the pages were left out or drawn approximately.")),
    }
    text
}

/// What `file.print` answered, as what a job did.
fn sent_from_command(done: &Value) -> Sent {
    let kinds = done
        .get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count());
    Sent {
        sheets: done.get("sheet_count").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        jobs: 1,
        receipts: Vec::new(),
        approximated: kinds,
    }
}

/// The work of a job to a printer, on its thread: plan, then for each run of sheets that share a paper make the PDF and hand it to the service.
fn send_to_printer(
    service: &dyn PrintService,
    document: &Document,
    pages: Pages,
    origin: &PrintOrigin,
    job: &PrintJob,
    fonts: PrintFonts,
    cancel: &PrintCancel,
) -> Result<Sent, String> {
    let plan = printer_paper::plan(document, pages, origin, job).map_err(|e| e.to_string())?;
    let mut renderer = fonts.renderer();
    let color = if job.grayscale { PrintColor::Grayscale } else { PrintColor::Color };
    let options = PrintOptions { text: TextMode::AsText, title: Some(job.title.clone()), color, ..PrintOptions::default() };
    let runs = plan.runs();
    let mut sent = Sent { sheets: 0, jobs: runs.len(), receipts: Vec::new(), approximated: 0 };
    let mut kinds: Vec<diacraft_render::SkipKind> = Vec::new();
    for run in &runs {
        if cancel.is_cancelled() {
            return Err("the print was cancelled before anything was sent to the printer".to_owned());
        }
        let printed =
            diacraft_engine::print::pdf(&mut renderer, document, &plan, run.first..run.first + run.count, &options).map_err(|e| failure_words(&e))?;
        for s in &printed.skipped {
            if s.kind != diacraft_render::SkipKind::Guide && !kinds.contains(&s.kind) {
                kinds.push(s.kind);
            }
        }
        let receipt = service.submit(&printed.bytes, &PrintJob { paper: Some(run.paper), ..job.clone() }, cancel)?;
        sent.receipts.push(receipt);
        sent.sheets += run.count;
    }
    sent.approximated = kinds.len();
    Ok(sent)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/print/clock_tests.rs"]
mod clock_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/print/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/backstage/print/kani_k23.rs"]
mod kani_k23;
