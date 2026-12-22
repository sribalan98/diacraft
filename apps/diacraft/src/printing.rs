//! The system's printing, through `craft-print`: the printers the spooler knows and the jobs sent to it.
//!
//! The window crate depends on no spooler, so that it builds for the web, where there is none: it hands a [`PrintService`] the PDF of a print
//! and the job's options, and this is the desktop's service. On macOS and Linux it is CUPS (`lpstat` and `lp`); on Windows it is the spooler
//! in this process, with no program started. The PDF has a page for each sheet at the paper's size, so a job is sent as it is
//! ([`spooler_job`] says what goes as options).
//!
//! Nothing here runs unless the person presses Print: listing the printers reads the spooler and sends nothing. A job is cancelled through the
//! spooler's own token ([`craft_print::Cancel`]) until it starts reaching the spooler.

use diacraft_ui_egui::{Duplex, PrintCancel, PrintJob, PrintService, PrinterInfo};

/// The desktop's [`PrintService`].
pub struct SystemPrint;

impl PrintService for SystemPrint {
    fn printers(&self) -> Vec<PrinterInfo> {
        // The queues only, without asking any driver anything: a Print view lists names, and on Windows a networked printer in power save can
        // hold the drivers' own answers for a long time.
        craft_print::printer_queues().into_iter().map(|p| PrinterInfo { name: p.name, label: p.description, default: p.default }).collect()
    }

    fn submit(&self, pdf: &[u8], job: &PrintJob, cancel: &PrintCancel) -> Result<String, String> {
        let token = craft_print::Cancel::new();
        let held = token.clone();
        cancel.on_cancel(move || {
            // `false` means the job is already being sent, which completes as usual: there is nothing to tell.
            let _ = held.cancel();
        });
        craft_print::submit_cancellable(pdf, &spooler_job(job), &mut |_, _| {}, &token).map_err(|e| e.to_string())
    }
}

/// The job as the spooler is given it: the sheets keep their size, and what the person chose goes as options. The printer's own margins
/// may clip what lies in them, as they do for any exact-size job. Copies, collation and two-sided printing are the spooler's to do and are
/// not made in the PDF. Black and white is made in the PDF (every colour as its grey, as the preview shows it) and is also asked of the
/// spooler as monochrome, so that a printer that reads the option uses its black alone.
pub fn spooler_job(job: &PrintJob) -> craft_print::Job {
    craft_print::Job {
        printer: job.printer.clone(),
        copies: job.copies,
        collate: job.collate,
        duplex: match job.duplex {
            Duplex::PrinterDefault => None,
            Duplex::OneSided => Some(craft_print::Duplex::Off),
            Duplex::LongEdge => Some(craft_print::Duplex::LongEdge),
            Duplex::ShortEdge => Some(craft_print::Duplex::ShortEdge),
        },
        scaling: craft_print::Scaling::Exact,
        grayscale: job.grayscale,
        // The PDF of a black and white print is already grey, so a Windows driver that has no grey option, or does not keep it, still
        // prints the job and is not refused for it.
        grey_pages: job.grayscale,
        title: job.title.clone(),
        // CUPS is asked for the sheets' paper: without it a queue prints on its own default paper, so a Letter sheet sent to a queue that defaults to A4 comes
        // out on A4, cut. The Windows spooler takes the paper from the PDF's pages and does not read this option.
        options: job
            .paper
            .and_then(|(short, long)| craft_print::media_for_size(short * 72.0, long * 72.0))
            .map(|media| vec![("media".to_owned(), media)])
            .unwrap_or_default(),
        // The driver's own settings dialog (Windows) is not offered, so none are chosen.
        driver_settings: None,
        // Windows: the pages go to the driver as XPS, vectors kept.
        windows_route: craft_print::WindowsRoute::Xps,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/printing/tests.rs"]
mod tests;
