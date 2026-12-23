//! What the browser version decides about its clipboard without a browser:
//! the browser's types of a copy's formats, the copy's mark, the order a paste reads in,
//! and which clipboard a paste reads. `web.rs` (`wasm32` only) is the page's side, which meets the browser; the tests run this on the desktop.
//!
//! A copy is the window's item in the browser's types, set as the event's HTML and written as one item of every type the browser
//! supports ([`plan`]); a copy that holds shapes offers no plain text. The HTML carries a mark of the copy ([`mark_html`]), so a
//! paste in the same page knows its own copy, and a browser with no custom formats still pastes the shapes in the page that copied them. A
//! paste takes DiaCraft's shapes first, then the window's order, each within its cap; [`resolve`] picks the one clipboard it
//! reads, and another page's custom formats are left out ([`listed`]). `docs/commands/clipboard.md`, "The browser build's
//! clipboard", gives both rules in full.

mod reading;
mod write_plan;

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

pub use reading::Reading;
pub use write_plan::WritePlan;

use std::future::Future;
use std::sync::Arc;

use diacraft_clipboard::{ClipboardError, CustomFormat, Format, Item};
use diacraft_engine::native_fragment;
use diacraft_ui_egui::system_clipboard::{ShapesOffer, shapes_format};
use web_time::Instant;

/// The browser's type of DiaCraft's shapes: a web custom format of the shapes' MIME type.
pub const SHAPES_TYPE: &str = "web application/x-diacraft-shapes";

/// The attribute of the copy's HTML that holds its mark.
pub const MARK_ATTRIBUTE: &str = "data-diacraft-copy";

/// The types every browser that writes items takes: a browser that cannot say what it supports is taken to support these.
pub const SURE_TYPES: [&str; 3] = ["text/plain", "text/html", "image/png"];

/// How far into a pasted HTML the mark is looked for: the copy puts it at the start of its fragment.
pub const MARK_SCAN: usize = 8 * 1024;

/// The most types of one clipboard that are looked at.
pub const MAX_TYPES: usize = 64;

/// The most steps of a read: the steps of [`OfferRead`](diacraft_ui_egui::system_clipboard::OfferRead) end of themselves, and the bound keeps a mistake from spinning.
const MAX_STEPS: usize = 64;

/// One part of the item a copy writes through the asynchronous API.
#[derive(Clone, Debug)]
pub struct Part {
    /// The item's format it is.
    pub format: Format,
    /// The key in the browser's item: a MIME type, or `web ` and one.
    pub key: String,
    /// The type of its blob: the key without `web `.
    pub blob_type: String,
    pub bytes: Arc<[u8]>,
}

/// What a read needs next, in the browser's types.
#[derive(Debug)]
pub enum Need {
    /// Whether the clipboard holds this page's own copy: [`Reading::owns`].
    Owns,
    /// The types it holds: [`Reading::types`].
    Types,
    /// The data of this type, at most this many bytes: [`Reading::loaded`].
    Load { kind: String, cap: usize },
    /// Nothing: this is what it holds.
    Done(ShapesOffer),
}

/// What a paste reads from: the paste event's data, or an item of the asynchronous API.
pub trait Source {
    /// The types it holds, as the browser lists them (files by their own types).
    fn types(&self) -> Vec<String>;
    /// The data of `kind`, refused past `cap` bytes before it is copied; `None` when it holds no such type.
    fn load(&self, kind: &str, cap: usize) -> impl Future<Output = Result<Option<Vec<u8>>, ClipboardError>>;
    /// The mark of the copy its HTML carries.
    fn mark(&self) -> impl Future<Output = Option<u64>>;
}

/// The browser's asynchronous clipboard, as a paste reads it.
pub trait AsyncClipboard {
    type Item: Source;
    /// Whether the page may ask for it at all: a secure page in a browser that has `navigator.clipboard.read`.
    fn can_read(&self) -> bool;
    /// Whether the browser lets the page read it now without asking the person.
    fn read_granted(&self) -> impl Future<Output = bool>;
    /// Its first item, `None` when it holds none; refused, in the browser's words.
    fn read(&self) -> impl Future<Output = Result<Option<Self::Item>, String>>;
}

/// The HTML format of a copy, as the window's pictures name it.
fn html_format() -> Option<Format> {
    CustomFormat::new("HTML Format", "public.html", "text/html").ok().map(Format::Custom)
}

/// The browser's type of an item's format: `None` for a format the browser has no type for (Windows' bitmaps and metafile handle, a list of files) and for the map and the
/// numbered format a desktop writes for a page's custom format, which the browser makes itself.
pub fn browser_type(format: &Format) -> Option<String> {
    match format {
        Format::Text => Some("text/plain".to_owned()),
        Format::Png => Some("image/png".to_owned()),
        Format::Custom(custom) if custom.mime() == native_fragment::MIME_NAME => Some(SHAPES_TYPE.to_owned()),
        Format::Custom(custom) if custom.mime().starts_with("application/web;") => None,
        Format::Custom(custom) => Some(custom.mime().to_owned()),
        Format::DibV5 | Format::Dib | Format::Emf | Format::FileList => None,
    }
}

/// The names a paste's read looks at, of the types a clipboard lists: DiaCraft's custom format under the shapes' MIME type; another custom format, the
/// marker of files, and the types of files by their paths (which a page cannot open) left out. At most [`MAX_TYPES`], each once.
pub fn listed(types: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for kind in types.iter().take(MAX_TYPES) {
        let name = if kind == SHAPES_TYPE {
            native_fragment::MIME_NAME
        } else if kind.starts_with("web ")
            || kind == "Files"
            || kind == "text/uri-list"
            || kind == "x-special/gnome-copied-files"
            || kind.starts_with("application/x-moz")
        {
            continue;
        } else {
            kind.as_str()
        };
        if !names.iter().any(|held| held == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// The mark of a copy as the HTML holds it.
fn mark_text(mark: u64) -> String {
    format!(" {MARK_ATTRIBUTE}=\"{mark:016x}\"")
}

/// `html` with `mark` on the first `div` of its fragment (the window's HTML has one, `system_clipboard/picture.rs`), else on its first `div`; as it is
/// when it has none.
pub fn mark_html(html: &str, mark: u64) -> String {
    const FRAGMENT: &str = "<!--StartFragment--><div";
    let at = html.find(FRAGMENT).map(|at| at + FRAGMENT.len()).or_else(|| html.find("<div").map(|at| at + "<div".len()));
    match at.and_then(|at| Some((html.get(..at)?, html.get(at..)?))) {
        Some((before, after)) => format!("{before}{}{after}", mark_text(mark)),
        None => html.to_owned(),
    }
}

/// The HTML of a copy that has none (no picture and no label): its mark alone, so that the shapes still travel with one.
pub fn marked_empty_html(mark: u64) -> String {
    format!(
        "<html><head><meta http-equiv=\"content-type\" content=\"text/html; charset=utf-8\"></head><body>\n<!--StartFragment--><div{}></div><!--EndFragment-->\n</body></html>\n",
        mark_text(mark)
    )
}

/// The mark of a copy in the first [`MARK_SCAN`] bytes of `html`: sixteen hexadecimal digits in [`MARK_ATTRIBUTE`]. `None` for none, or one written
/// otherwise.
pub fn mark_of(html: &str) -> Option<u64> {
    let end = (0..=html.len().min(MARK_SCAN)).rev().find(|at| html.is_char_boundary(*at))?;
    let head = html.get(..end)?;
    let opening = format!("{MARK_ATTRIBUTE}=\"");
    let start = head.find(&opening)? + opening.len();
    let digits = head.get(start..start.checked_add(16)?)?;
    if head.get(start + 16..start + 17) != Some("\"") || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// The plan of a copy of `item` with `mark`: each format made by `deadline` (a picture is made when it is asked for), in the browser's types; a part of
/// the asynchronous item only where `supports` says the browser takes its type.
pub fn plan(item: &mut Item, mark: u64, supports: &dyn Fn(&str) -> bool, deadline: Instant) -> WritePlan {
    let mut plan = WritePlan { order: item.formats(), ..WritePlan::default() };
    let shapes = shapes_format();
    // A copy that holds shapes offers no plain text: its labels travel in the HTML and in DiaCraft's own format. Only a
    // copy that is text, such as one from a text box being edited, offers the text.
    let carries_shapes = shapes.as_ref().is_some_and(|shapes| plan.order.contains(shapes));
    for format in item.formats() {
        if carries_shapes && format == Format::Text {
            continue;
        }
        let Some(kind) = browser_type(&format) else { continue };
        let bytes = match item.fetch(&format, deadline) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(why) => {
                plan.left_out.push((format, why));
                continue;
            }
        };
        let bytes = match kind.as_str() {
            "text/plain" => {
                let Ok(text) = std::str::from_utf8(&bytes) else { continue };
                plan.text = Some(text.to_owned());
                plan.event_formats.push(format.clone());
                bytes
            }
            "text/html" => {
                let Ok(html) = std::str::from_utf8(&bytes) else { continue };
                let marked = mark_html(html, mark);
                let bytes: Arc<[u8]> = Arc::from(marked.as_bytes());
                plan.html = Some(marked);
                plan.event_formats.push(format.clone());
                bytes
            }
            _ => bytes,
        };
        if supports(&kind) {
            let blob_type = kind.strip_prefix("web ").unwrap_or(&kind).to_owned();
            plan.parts.push(Part { format, key: kind, blob_type, bytes });
        }
    }
    if carries_shapes
        && plan.html.is_none()
        && let Some(format) = html_format()
    {
        let html = marked_empty_html(mark);
        if supports("text/html") {
            plan.parts.push(Part {
                format: format.clone(),
                key: "text/html".to_owned(),
                blob_type: "text/html".to_owned(),
                bytes: Arc::from(html.as_bytes()),
            });
        }
        plan.html = Some(html);
        plan.event_formats.push(format.clone());
        plan.order.push(format);
    }
    if carries_shapes
        && plan.html.as_deref().is_some_and(|html| mark_of(html) == Some(mark))
        && let Some(shapes) = shapes
    {
        plan.event_formats.push(shapes);
    }
    plan
}

/// Why a paste could not read the clipboard, in words for the person.
pub fn refused(why: &str) -> String {
    format!("the browser did not let DiaCraft read it ({why}); the keyboard's Paste (Ctrl+V or Command+V) pastes without asking")
}

/// Reads `source` in the order of a paste ([`Reading`]).
pub async fn drive<S: Source>(source: &S, trust_own: bool, own: Option<u64>) -> ShapesOffer {
    let mut read = Reading::new(trust_own);
    for _ in 0..MAX_STEPS {
        match read.need() {
            Need::Owns => {
                let own = own.is_some() && source.mark().await == own;
                read.owns(own);
            }
            Need::Types => read.types(&source.types()),
            Need::Load { kind, cap } => read.loaded(source.load(&kind, cap).await),
            Need::Done(offer) => return offer,
        }
    }
    ShapesOffer::Unreadable("the read did not end".to_owned())
}

/// Whether `types` holds DiaCraft's shapes.
fn holds_shapes(types: &[String]) -> bool {
    types.iter().any(|kind| kind == SHAPES_TYPE)
}

/// What a paste takes: from `event`, the data of the browser's paste event, when it raised one; else from the asynchronous clipboard
/// alone. `trust_own`: the window holds the copy it last put there; `own`: that copy's mark.
pub async fn resolve<C: AsyncClipboard, S: Source>(clipboard: &C, event: Option<&S>, trust_own: bool, own: Option<u64>) -> ShapesOffer {
    let Some(event) = event else {
        if !clipboard.can_read() {
            return ShapesOffer::Unavailable;
        }
        return match clipboard.read().await {
            Ok(Some(item)) => drive(&item, trust_own, own).await,
            Ok(None) => ShapesOffer::Empty,
            Err(why) => ShapesOffer::Unreadable(refused(&why)),
        };
    };
    let mark = event.mark().await;
    if trust_own && own.is_some() && mark == own {
        return ShapesOffer::Own;
    }
    let empty = listed(&event.types()).is_empty();
    let ask = clipboard.can_read() && (mark.is_some() || empty || clipboard.read_granted().await);
    if ask {
        match clipboard.read().await {
            Ok(Some(item)) if empty || holds_shapes(&item.types()) => return drive(&item, trust_own, own).await,
            Ok(None) if empty => return ShapesOffer::Empty,
            Err(why) if empty => return ShapesOffer::Unreadable(refused(&why)),
            // No shapes there, or a refusal: the event's data is what was pasted.
            Ok(_) | Err(_) => {}
        }
    }
    drive(event, trust_own, own).await
}
