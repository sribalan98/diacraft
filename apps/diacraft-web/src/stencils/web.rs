//! The browser's side of the stencil files: fetching a stencil's file from `stencils/` beside the app when the window asks for it. It exists on `wasm32` only, and is, with `assets/web.rs`,
//! a place that touches the browser. `stencils.rs` holds what does not need a browser (the address, the queue of at most four fetches, the check against the engine's index).
//!
//! **Same origin, and nothing else.** The address is relative to the page's folder (`stencils::address`), so the page's content security policy keeps `connect-src 'self'`, and the request sends
//! nothing. **What is read is bounded and checked.** The size the index gives is what is read: the room for it is asked for with `try_reserve_exact` before the first byte, the body is read in the
//! pieces the browser gives it and stops at that size (one more byte is a failure, and the rest is cancelled), and the whole is held to its SHA-256 where the browser has `crypto.subtle`. The
//! engine checks the size and the SHA-256 again when the window hands it the bytes, whatever this module did: a file that is not the index's is dropped, in words.
//!
//! A failure of any kind is the stencil's: it is [`StencilFetch::Failed`] with the engine's [`Why`], and the window says it in words where the stencil's shapes would be. Nothing here
//! may panic (WebAssembly aborts on a panic): every browser call that can fail is matched.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::stencils::{self, Queue};
use crate::web::{FetchError, wake};
use diacraft_engine::stencil::store::{Want, Why};
use diacraft_ui_egui::{StencilFetch, StencilHost};

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Where one stencil's file stands in the page.
enum Slot {
    /// Asked for: in the queue, or on its way.
    Waiting,
    /// Here, until the window has taken it.
    Ready(Arc<[u8]>),
    /// It could not be had.
    Failed(Why),
}

#[derive(Default)]
struct State {
    slots: HashMap<&'static str, Slot>,
    queue: Queue,
    /// The window's context, to wake it when a file has come.
    ctx: Option<egui::Context>,
}

/// The host the window is given in the browser.
pub struct WebStencils;

impl StencilHost for WebStencils {
    fn want(&self, ctx: &egui::Context, file: &Want) {
        let asked = with(|s| {
            if s.ctx.is_none() {
                s.ctx = Some(ctx.clone());
            }
            if s.slots.contains_key(file.id) {
                return false;
            }
            s.slots.insert(file.id, Slot::Waiting);
            s.queue.want(*file)
        })
        .unwrap_or(false);
        if asked {
            start_what_may();
        }
    }

    fn state(&self, id: &str) -> StencilFetch {
        with(|s| match s.slots.get(id) {
            None | Some(Slot::Waiting) => StencilFetch::Waiting,
            Some(Slot::Ready(bytes)) => StencilFetch::Ready(bytes.clone()),
            Some(Slot::Failed(why)) => StencilFetch::Failed(why.clone()),
        })
        .unwrap_or(StencilFetch::Waiting)
    }

    fn release(&self, id: &str) {
        // The window has what it needs (the engine holds the file, or the failure is shown): the bytes go. A later `want` fetches the file again, from the browser's cache when it has it.
        let _ = with(|s| s.slots.remove(id));
    }
}

/// Runs `f` on the page's state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

/// Starts the fetches the queue has room for.
fn start_what_may() {
    while let Some(Some(want)) = with(|s| s.queue.start()) {
        wasm_bindgen_futures::spawn_local(async move {
            let slot = match fetch(&want).await {
                Ok(bytes) => Slot::Ready(bytes),
                Err(why) => {
                    log::warn!("diacraft-web: the stencil `{}` could not be fetched: {}", want.id, describe_why(&why));
                    Slot::Failed(why)
                }
            };
            let ctx = with(|s| {
                s.slots.insert(want.id, slot);
                s.queue.done(want.id);
                s.ctx.clone()
            })
            .flatten();
            // The window draws what it was waiting for; a place in the queue is free for the next.
            wake(ctx);
            start_what_may();
        });
    }
}

/// A failure as the console tells it (the window tells it in the engine's words).
fn describe_why(why: &Why) -> String {
    match why {
        Why::Server(status) => format!("the server answered {status}"),
        Why::Network => "the network is not reachable".to_owned(),
        Why::OtherVersion => "the file is not the one this build was made with".to_owned(),
        Why::Memory => "there is no room in the page for it".to_owned(),
        Why::Unreadable(words) => words.clone(),
        other => format!("{other:?}"),
    }
}

/// Fetches the file `want` names, bounded and checked.
async fn fetch(want: &Want) -> Result<Arc<[u8]>, Why> {
    let address = stencils::address(want).ok_or(Why::OtherVersion)?;
    let expected = usize::try_from(want.bytes).map_err(|_| Why::OtherVersion)?;
    // Relative to the page: the app's own folder.
    let (window, bytes) = crate::web::fetch(&format!("./{address}"), expected).await.map_err(fetch_why)?;
    let digest = match crate::assets::web::digest(&window, &bytes).await {
        Ok(found) => found,
        // The browser has the means and they failed: the download is not vouched for.
        Err(words) => return Err(Why::Unreadable(format!("its file could not be checked ({words})"))),
    };
    if digest.is_none() {
        log::warn!(
            "diacraft-web: the browser has no crypto.subtle (the page is not served over https): the stencil `{}` was checked by its length and by the engine",
            want.id
        );
    }
    stencils::verdict(want, bytes.len(), digest)?;
    Ok(Arc::from(bytes))
}

/// Why a fetch failed, as the stencil host tells it.
fn fetch_why(error: FetchError) -> Why {
    match error {
        FetchError::NoWindow => Why::Unreadable("the page has no window".to_owned()),
        FetchError::Status(status) => Why::Server(status),
        FetchError::Read(reason) => {
            log::warn!("diacraft-web: a stencil could not be read ({reason})");
            Why::Network
        }
        FetchError::NoRoom => Why::Memory,
        FetchError::TooLong(_) | FetchError::OutOfRange => Why::OtherVersion,
        FetchError::Fetch(_) | FetchError::NoResponse | FetchError::NoBody | FetchError::Reader(_) | FetchError::NotBytes | FetchError::BadLength => {
            Why::Network
        }
    }
}
