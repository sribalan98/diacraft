//! The page's clipboard: the window's system clipboard in the browser. It exists on `wasm32` only; what it decides without a browser is in
//! `clipboard.rs`, where the tests run on the desktop.
//!
//! eframe's web runner runs the frame inside the browser's `copy` and `cut` events (Safari lets a page write only then), and a capture-phase
//! listener of ours notes the event first; the frame's put sets the event's marked HTML and, in the same user action, writes one item through
//! the asynchronous Clipboard API. The `paste` event holds no custom format and eframe pastes only its text, so while the drawing has the keys
//! a capture-phase listener takes the event's data, stops the event and raises a paste the next frame reads by `clipboard::resolve`: eframe
//! never sees it, so one paste is never two. A Copy or a Paste from the ribbon has no event and uses the asynchronous API alone.
//! `docs/commands/clipboard.md`, "The browser build's clipboard", gives the rest. Nothing leaves the page but what the person copies, and
//! nothing here may panic: every browser call that can fail is matched, and its failure is words or a line in the console.

mod browser;
mod browser_item;
mod reading;
mod snapshot;
mod writing;

use std::cell::RefCell;
use std::rc::Rc;

use diacraft_clipboard::{ClipboardError, Item, WRITE_BUDGET, Written};
use diacraft_ui_egui::SystemClipboard;
use diacraft_ui_egui::system_clipboard::{PendingOffer, Put, ShapesOffer, Wake};
use js_sys::{Array, Function, JsString, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, ClipboardEvent, DataTransfer, Event};
use web_time::Instant;

use crate::clipboard::{self, AsyncClipboard, MARK_SCAN, MAX_TYPES, Part, WritePlan};
use crate::files::web::{call, call_async};
use crate::page::web::{listen, property};
use crate::web::{describe, wake};

use browser::Browser;
use browser_item::BrowserItem;
use reading::Reading;
use snapshot::Snapshot;
use writing::Writing;

/// The most files of a paste event that are looked at.
const MAX_FILES: u32 = 16;

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// What the page holds of its clipboard.
#[derive(Default)]
struct State {
    /// The window's context, to ask for a frame when a paste is raised.
    ctx: Option<egui::Context>,
    /// The last `copy` or `cut` event: the frame eframe runs inside it writes to it while it is being dispatched.
    event: Option<ClipboardEvent>,
    /// Whether the drawing takes the clipboard's keys, as the last frame left the window.
    drawing: bool,
    /// A paste event's data, raised and not yet taken by a frame.
    raised: Option<Snapshot>,
    /// The paste event's data the frame took, for its read; dropped at the frame's end.
    taken: Option<Snapshot>,
    /// The mark of the last copy this page wrote.
    own: Option<u64>,
    /// How many marks the page has made: a part of the next.
    marks: u64,
}

/// The page's clipboard, as the window's host.
pub struct WebClipboard;

type Slot<T> = Rc<RefCell<Option<T>>>;

impl SystemClipboard for WebClipboard {
    fn put(&mut self, mut item: Item, wake: Wake) -> Put {
        let mark = fresh_mark();
        // The copy or cut event being dispatched now, if this frame runs inside one: a Copy from the ribbon has none.
        let event = with(|s| s.event.clone()).flatten().filter(|event| event.event_phase() != Event::NONE);
        let writes = can_write();
        let now = Instant::now();
        let deadline = now.checked_add(WRITE_BUDGET).unwrap_or(now);
        let plan = clipboard::plan(&mut item, mark, &|kind| writes && supports(kind), deadline);
        let event_set = event.as_ref().is_some_and(|event| set_event_data(event, &plan));
        if event_set || (writes && !plan.parts.is_empty()) {
            let _ = with(|s| s.own = Some(mark));
        }
        if !writes || plan.parts.is_empty() {
            return answered(plan.outcome(event_set, None));
        }
        match write_item(&plan.parts) {
            Err(why) => answered(plan.outcome(event_set, Some(&Err(why)))),
            Ok(promise) => {
                let slot: Slot<Result<Written, String>> = Rc::default();
                let filled = Rc::clone(&slot);
                wasm_bindgen_futures::spawn_local(async move {
                    let ended = JsFuture::from(promise).await.map(|_| ()).map_err(|e| describe(&e));
                    if let Err(why) = &ended {
                        log::warn!("diacraft-web: the browser did not take the copy's item: {why}");
                    }
                    if let Ok(mut slot) = filled.try_borrow_mut() {
                        *slot = Some(plan.outcome(event_set, Some(&ended)));
                    }
                    wake();
                });
                Put::Running(Box::new(Writing(slot)))
            }
        }
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let (event, own) = with(|s| (s.taken.take(), s.own)).unwrap_or((None, None));
        // No event and no asynchronous clipboard (an old browser, a page that is not secure): the window pastes its own copy.
        if event.is_none() && !Browser.can_read() {
            return None;
        }
        let slot: Slot<ShapesOffer> = Rc::default();
        let filled = Rc::clone(&slot);
        wasm_bindgen_futures::spawn_local(async move {
            let offer = clipboard::resolve(&Browser, event.as_ref(), trust_own, own).await;
            if let Ok(mut slot) = filled.try_borrow_mut() {
                *slot = Some(offer);
            }
            wake();
        });
        Some(Box::new(Reading(slot)))
    }

    fn take_page_paste(&mut self) -> bool {
        with(|s| {
            s.taken = s.raised.take();
            s.taken.is_some()
        })
        .unwrap_or(false)
    }

    fn drawing_takes_clipboard(&mut self, takes: bool) {
        let _ = with(|s| {
            s.drawing = takes;
            s.taken = None;
        });
    }
}

/// Runs `f` on the page's clipboard state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

/// The browser's asynchronous clipboard (`navigator.clipboard`), in a secure page only.
fn async_clipboard() -> Option<JsValue> {
    let window = window()?;
    if !window.is_secure_context() {
        return None;
    }
    property(&JsValue::from(window.navigator()), "clipboard")
}

/// Whether `target` has the method `name`.
fn has_function(target: &JsValue, name: &str) -> bool {
    property(target, name).is_some_and(|f| f.is_function())
}

/// The browser's `ClipboardItem`, where it has one.
fn clipboard_item_class() -> Option<Function> {
    property(&js_sys::global().into(), "ClipboardItem")?.dyn_into::<Function>().ok()
}

/// Whether the page can write an item through the asynchronous API.
fn can_write() -> bool {
    async_clipboard().is_some_and(|c| has_function(&c, "write")) && clipboard_item_class().is_some()
}

/// Whether the browser says an item may hold `kind`; a browser that cannot say takes the sure types.
fn supports(kind: &str) -> bool {
    let Some(class) = clipboard_item_class() else { return false };
    let class = JsValue::from(class);
    if !has_function(&class, "supports") {
        return clipboard::SURE_TYPES.contains(&kind);
    }
    call(&class, "supports", &[JsValue::from_str(kind)]).ok().and_then(|answer| answer.as_bool()).unwrap_or(false)
}

/// A mark no other copy of this page has, and one another page is unlikely to have.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "Math.random is in [0, 1), so twice 2^31 is non-negative and below 2^32")]
fn fresh_mark() -> u64 {
    let made = with(|s| {
        s.marks = s.marks.wrapping_add(1);
        s.marks
    })
    .unwrap_or_default();
    // `as` saturates and makes a NaN 0: a random number in [0, 1) becomes 32 bits.
    let half = || (js_sys::Math::random() * 4_294_967_296.0) as u64;
    (half() << 32 | half()) ^ made
}

/// The bytes of `blob`, refused past `cap` before they are read.
async fn blob_bytes(blob: &Blob, cap: usize) -> Result<Vec<u8>, ClipboardError> {
    // A size that is not a number is refused too.
    if blob.size().partial_cmp(&(cap as f64)).is_none_or(|order| order.is_gt()) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    let buffer = call_async(blob, "arrayBuffer", &[]).await.map_err(|e| ClipboardError::Failed(describe(&e)))?;
    let bytes = Uint8Array::new(&buffer);
    if usize::try_from(bytes.length()).map_or(true, |length| length > cap) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    Ok(bytes.to_vec())
}

/// Takes the data of a paste event.
fn snapshot(data: &DataTransfer) -> Snapshot {
    let mut taken = Snapshot::default();
    let listed = data.types();
    for kind in listed.iter().take(MAX_TYPES).filter_map(|kind| kind.as_string()) {
        // Files are listed below by their own types; a type the read would not look at is not taken, nor DiaCraft's shapes, which are bytes that only
        // the asynchronous API gives as they are (an event gives a string).
        if kind == clipboard::SHAPES_TYPE || clipboard::listed(std::slice::from_ref(&kind)).is_empty() {
            continue;
        }
        let Ok(text) = call(data, "getData", &[JsValue::from_str(&kind)]).and_then(|v| v.dyn_into::<JsString>()) else { continue };
        if text.length() == 0 {
            continue;
        }
        if kind == "text/html" {
            let head = text.substring(0, u32::try_from(MARK_SCAN).unwrap_or(u32::MAX));
            taken.mark = head.as_string().and_then(|head| clipboard::mark_of(&head));
        }
        taken.types.push(kind.clone());
        taken.strings.push((kind, text));
    }
    if let Some(files) = data.files() {
        for n in 0..files.length().min(MAX_FILES) {
            let Some(file) = files.get(n) else { continue };
            let kind = file.type_();
            if !kind.is_empty() && !taken.types.contains(&kind) {
                taken.types.push(kind.clone());
                taken.files.push((kind, file));
            }
        }
    }
    taken
}

/// Sets the event's plain text and HTML; whether one of them was set. The event is cancelled, which is what makes the browser write them.
fn set_event_data(event: &ClipboardEvent, plan: &WritePlan) -> bool {
    let Some(data) = event.clipboard_data() else { return false };
    let mut set = false;
    for (kind, value) in [("text/plain", &plan.text), ("text/html", &plan.html)] {
        if let Some(value) = value {
            match data.set_data(kind, value) {
                Ok(()) => set = true,
                Err(e) => log::warn!("diacraft-web: the copy's {kind} was not set: {}", describe(&e)),
            }
        }
    }
    if set {
        event.prevent_default();
    }
    set
}

/// A blob of `bytes` of type `kind`.
fn blob(bytes: &[u8], kind: &str) -> Result<Blob, String> {
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(kind);
    Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| describe(&e))
}

/// Starts the write of an item of `parts` through the asynchronous API: the promise of its end.
fn write_item(parts: &[Part]) -> Result<Promise, String> {
    let class = clipboard_item_class().ok_or_else(|| "this browser has no clipboard items".to_owned())?;
    let clipboard = async_clipboard().ok_or_else(|| "this page has no clipboard to write".to_owned())?;
    let entries = Object::new();
    for part in parts {
        let made = blob(&part.bytes, &part.blob_type)?;
        Reflect::set(&entries, &JsValue::from_str(&part.key), &made).map_err(|e| describe(&e))?;
    }
    let item = Reflect::construct(&class, &Array::of1(&entries)).map_err(|e| describe(&e))?;
    call(&clipboard, "write", &[Array::of1(&item).into()])
        .map_err(|e| describe(&e))?
        .dyn_into::<Promise>()
        .map_err(|_| "the browser did not answer with a promise".to_owned())
}

/// A put whose end is known at once.
fn answered(answer: Result<Written, String>) -> Put {
    match answer {
        Ok(written) => Put::Done(written),
        Err(why) => Put::Failed(why),
    }
}

/// Starts the page's clipboard: the listeners for the browser's `copy`, `cut` and `paste` events, before eframe's (which are on the document).
pub fn install(ctx: &egui::Context) -> WebClipboard {
    let _ = with(|s| s.ctx = Some(ctx.clone()));
    if let Some(window) = window().map(JsValue::from) {
        for name in ["copy", "cut"] {
            listen(&window, name, true, |event| {
                if let Ok(event) = event.dyn_into::<ClipboardEvent>() {
                    let _ = with(|s| s.event = Some(event));
                }
            });
        }
        listen(&window, "paste", true, |event| {
            let Ok(event) = event.dyn_into::<ClipboardEvent>() else { return };
            // A text field has the keys: its paste is eframe's, which gives it the text.
            if !with(|s| s.drawing).unwrap_or(false) {
                return;
            }
            let Some(data) = event.clipboard_data() else { return };
            let taken = snapshot(&data);
            event.prevent_default();
            event.stop_immediate_propagation();
            let _ = with(|s| s.raised = Some(taken));
            wake(with(|s| s.ctx.clone()).flatten());
        });
    }
    WebClipboard
}
