//! The drawing's own file, or a stencil's, handed to the host: one save at a time waits for the browser's answer, which keeps what it saved unsaved until the file is delivered.

use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_engine::file_access::ScopeHandle;
use egui::Context;

use super::Delivery;
use crate::app::DiacraftApp;

/// How long the window waits for the host to say that it has handed over the drawing's own file. A download starts at once and a write to the file the person chose takes a moment, so 30 seconds is far
/// more than a save needs; past it the browser is not going to answer (a write that hangs, a prompt nobody sees). The wait is bounded because, until the answer, Save, Save As, Open, New and a drop
/// are held back (`save_delivery_pending`): without a bound, a host that never answers would hold them until the page is reloaded. **A save that was given up writes nothing afterwards**: the host is told
/// ([`super::FileHost::give_up`]) and leaves the file alone whenever the browser answers.
const SAVE_PATIENCE: Duration = Duration::from_secs(30);

/// The drawing's own save, or a stencil's, handed to the host and not yet answered: what the answer is reported with, the roots the request had, when the host was asked (on the window's clock), which
/// file it is, and the stencil it is of when it is not the drawing.
pub(super) struct SaveDelivery {
    delivery: Delivery,
    scope: ScopeHandle,
    since: Duration,
    path: PathBuf,
    stencil: Option<String>,
}

impl DiacraftApp {
    /// Takes the host's answer to the drawing's own save, or gives the wait up after [`SAVE_PATIENCE`]. A save that was not delivered keeps the drawing open and unsaved, says so, and can be asked again.
    pub(super) fn advance_save_delivery(&mut self, ctx: &Context) {
        let Some(SaveDelivery { delivery, scope, since, path, stencil }) = self.hosting.save_delivery.take() else { return };
        let failure = match delivery.rx.try_recv() {
            Ok(Ok(how)) => {
                self.report_delivery(delivery, how);
                scope.run_beneath(|| self.finish_delivery(ctx, stencil.as_deref(), None));
                ctx.request_repaint();
                return;
            }
            Ok(Err(why)) => diacraft_engine::shown(&why, 160),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => "the browser gave no answer".to_owned(),
            Err(std::sync::mpsc::TryRecvError::Empty) if self.clock.now().saturating_sub(since) >= SAVE_PATIENCE => {
                // The host's receiver is let go with `delivery`: an answer that comes later has nobody to go to, and the drawing is saved again by asking again. The host is told as well, because
                // the answer it waits for may be the person's, to a question of the browser's that blocks its tab: the file is not written whenever that comes.
                if let Some(host) = &self.hosting.host {
                    host.give_up(&path);
                }
                format!("the browser did not confirm the save within {} seconds", SAVE_PATIENCE.as_secs())
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.hosting.save_delivery = Some(SaveDelivery { delivery, scope, since, path, stencil });
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
        };
        self.finish_delivery(ctx, stencil.as_deref(), Some(&failure));
        ctx.request_repaint();
    }

    fn finish_delivery(&mut self, ctx: &Context, stencil: Option<&str>, failure: Option<&str>) {
        match stencil {
            Some(id) => self.finish_stencil_delivery(ctx, id, failure),
            None => self.finish_browser_save(ctx, failure),
        }
    }

    pub(crate) fn save_delivery_pending(&self) -> bool {
        self.hosting.save_delivery.is_some()
    }

    /// The stencil whose file is being handed over, if one is.
    pub(crate) fn stencil_delivery_pending(&self) -> Option<&str> {
        self.hosting.save_delivery.as_ref().and_then(|delivery| delivery.stencil.as_deref())
    }

    pub(crate) fn forget_save_delivery(&mut self) {
        // A program replaced the drawing; the old delivery must not continue an action on the new drawing. A stencil stays open, and so does its delivery.
        if self.stencil_delivery_pending().is_none() {
            self.hosting.save_delivery = None;
        }
    }

    /// Starts a delivery of the drawing itself. Unlike an export, it keeps the drawing open and dirty until the host answers.
    pub(crate) fn hand_over_save(&mut self, ctx: &Context, path: &Path, head: &str, tail: &str) {
        self.start_delivery(ctx, path, head, tail, None);
    }

    /// Starts a delivery of the file of the stencil `id`, which stays unsaved until the host answers.
    pub(crate) fn hand_over_stencil(&mut self, ctx: &Context, path: &Path, head: &str, tail: &str, id: &str) {
        self.start_delivery(ctx, path, head, tail, Some(id.to_owned()));
    }

    fn start_delivery(&mut self, ctx: &Context, path: &Path, head: &str, tail: &str, stencil: Option<String>) {
        let Some(host) = &self.hosting.host else { return };
        let rx = host.deliver(ctx, path);
        let delivery = Delivery { head: head.to_owned(), tail: tail.to_owned(), rx };
        self.hosting.save_delivery =
            Some(SaveDelivery { delivery, scope: ScopeHandle::capture(), since: self.clock.now(), path: path.to_path_buf(), stencil });
        ctx.request_repaint();
    }
}
