//! Document paths the desktop delivers before the first window is ready or while it is busy.
//! The producer only copies a bounded local path and wakes the window. Reading it and asking about
//! unsaved work belong to the same flow as File > Open.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use egui::Context;

use crate::DiacraftApp;
use crate::files::save::Then;

const MAX_PENDING: usize = 64;

// Well above macOS's filesystem path limit. Bound the bytes retained even for a malformed request.
const MAX_PATH_BYTES: usize = 32 * 1024;

#[derive(Debug, PartialEq)]
enum Request {
    Open(PathBuf),
    /// A file dropped on the window: a drawing opens and a picture is placed. Only a drop is placed: a file the system hands over is an open.
    Drop(PathBuf),
    Refused(String),
    Full,
}

#[derive(Default)]
struct Pending {
    requests: VecDeque<Request>,
    wake: Option<Context>,
}

/// A single queue for one application launch, including its graphics retries. The native callback holds
/// a clone and passes it absolute filesystem paths after validating the file URLs.
#[derive(Clone, Default)]
pub struct DocumentOpens(Arc<Mutex<Pending>>);

impl DocumentOpens {
    /// eframe keeps raw input for another frame when the window is occluded. Drain the drops once.
    /// One path beyond capacity is enough to queue the overflow notice, regardless of the batch size.
    pub(crate) fn take_dropped_files(&self, input: &mut egui::RawInput) {
        for file in input.dropped_files.drain(..).take(MAX_PENDING + 1) {
            self.push_dropped(file.path());
        }
    }

    /// Queue one file dropped on the window: a drawing among them opens and a picture is placed on the drawing.
    pub fn push_dropped(&self, path: &Path) {
        self.push_as(path, Request::Drop);
    }

    /// Queue one local path in delivery order. Overflow keeps the earlier requests and leaves a
    /// message in their order. Never inspect the filesystem on the native callback thread.
    pub fn push(&self, path: &Path) {
        self.push_as(path, Request::Open);
    }

    /// [`DocumentOpens::push`] as the request `made` makes of the path.
    fn push_as(&self, path: &Path, made: fn(PathBuf) -> Request) {
        self.enqueue(|| {
            let bytes = path.as_os_str().as_encoded_bytes();
            if bytes.len() <= MAX_PATH_BYTES && path.is_absolute() && !bytes.contains(&0) {
                made(path.to_owned())
            } else {
                Request::Refused("The desktop sent a file path DiaCraft cannot open.".to_owned())
            }
        });
    }

    /// Preserve the native decoder's refusal in the same order as the files it could deliver.
    pub fn reject(&self, reason: &str) {
        self.enqueue(|| Request::Refused(format!("The desktop could not deliver a file. {}", diacraft_engine::shown(reason, 240))));
    }

    fn enqueue(&self, request: impl FnOnce() -> Request) {
        let wake = {
            let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let requests = &mut pending.requests;
            if requests.len() < MAX_PENDING {
                requests.push_back(request());
            } else if requests.len() == MAX_PENDING && requests.back() != Some(&Request::Full) {
                // One extra slot is reserved for the notice that further files could not be queued.
                requests.push_back(Request::Full);
            } else {
                return;
            }
            pending.wake.clone()
        };
        if let Some(ctx) = wake {
            ctx.request_repaint();
        }
    }

    /// Whether a request is waiting to be taken.
    pub(crate) fn waiting(&self) -> bool {
        !self.0.lock().unwrap_or_else(PoisonError::into_inner).requests.is_empty()
    }

    fn next(&self) -> Option<Request> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).requests.pop_front()
    }
}

impl DiacraftApp {
    /// Attach the window to this launch's queue. A file received before this call is still pending.
    pub fn with_document_opens(mut self, opens: DocumentOpens, ctx: &Context) -> Self {
        opens.0.lock().unwrap_or_else(PoisonError::into_inner).wake = Some(ctx.clone());
        self.opening.desktop = Some(opens);
        ctx.request_repaint();
        self
    }

    /// Says why a request was not taken, with the File view closed: the message is drawn only then, and one that stands unseen holds back the requests after it.
    fn refuse_request(&mut self, message: String) {
        self.ui.backstage = None;
        self.opening.banner = Some(message);
    }

    /// Give the next request to the window only when it can actually take it. A previous file's
    /// error stays visible until dismissed, and an open or a decision in progress is left alone.
    pub(crate) fn advance_document_opens(&mut self, ctx: &Context) {
        let Some(opens) = &self.opening.desktop else { return };
        if self.modal_besides_splash()
            || self.splash_kind() == Some(crate::window::splash::SplashKind::About)
            || self.file_dialog().is_some()
            || self.open_error().is_some()
            || self.saving.after.is_some()
            || self.saving.may_close
            || self.quit_requested()
            || ctx.input(|i| i.viewport().close_requested())
        {
            return;
        }
        match opens.next() {
            Some(Request::Open(path)) => self.ask_then(ctx, Then::Open(path)),
            Some(Request::Drop(path)) => {
                self.drop_for_person(ctx, &path, None);
            }
            Some(Request::Refused(message)) => self.refuse_request(message),
            Some(Request::Full) => self.refuse_request("Too many files were waiting to open. Choose the remaining files again.".to_owned()),
            None => return,
        }
        // If taking the path failed synchronously, a later request still gets a turn.
        ctx.request_repaint();
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/document_opens/tests.rs"]
mod tests;
