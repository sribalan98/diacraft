//! Paste Special's reads of the system clipboard: the formats
//! it holds that a paste reads, and the read of the one format a person chose.
//!
//! `docs/commands/clipboard.md`, "Paste Special", gives the rules. The list has one entry for each kind of data ([`PasteFormat`]), in the
//! order a plain Paste tries them (`external.rs`), and reads nothing but the few bytes of the browser's custom format map
//! and, for the dialog, the text that may be a scene. The read takes the chosen format alone, through the reader a plain
//! Paste uses for it; a refusal is said in words and no other format takes its place. The clipboard must still be as it was listed
//! (the snapshot), else the read is [`OneRead::Changed`] and nothing is pasted, which keeps the safety of a dialog that closes
//! when the clipboard changes.

use std::sync::Arc;

// The clipboard's deadlines are `web_time`'s, which is std's but in the browser, where std's panics.
use web_time::Instant;

use diacraft_clipboard::{Backend, MAX_OFFER_BYTES};
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::native_fragment;

use super::external::{Candidate, candidates};
use super::offer::{MAX_MAP_BYTES, Platform, listed, offer_of, shapes_format, sorted, web_data_format, web_map_find, web_map_format};
use super::{ShapesOffer, read_time};

/// A format Paste Special lists and reads: one kind of data, whatever names the system gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PasteFormat {
    /// DiaCraft's own shapes.
    Shapes,
    Svg,
    /// An enhanced metafile (EMF).
    Emf,
    /// A Windows metafile (WMF).
    Wmf,
    Png,
    /// A device-independent bitmap (`CF_DIB` or `CF_DIBV5`).
    Bitmap,
    /// A BMP file.
    Bmp,
    Tiff,
    Jpeg,
    /// A GIF, which shows as a placeholder.
    Gif,
    Html,
    Rtf,
    /// The text of an Excalidraw scene.
    Excalidraw,
    /// Plain text.
    Text,
    /// A list of files.
    Files,
}

/// The clipboard as it was listed: its change count where the system keeps one, and the names it listed, sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    count: Option<u64>,
    names: Vec<String>,
}

/// What the clipboard holds that a paste reads, best first, and the clipboard as it was then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub formats: Vec<PasteFormat>,
    pub snapshot: Snapshot,
}

/// How a read of one format ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OneRead {
    /// What the format holds, or why it gave nothing, as a plain Paste's read says it.
    Read(ShapesOffer),
    /// The clipboard is not what it was when it was listed, or it changed while it was read: nothing read is taken.
    Changed,
}

/// What the read of the one format found.
enum Got {
    Offer(ShapesOffer),
    /// The format is not there.
    Missing,
}

impl PasteFormat {
    /// Every format, in the order a plain Paste tries them.
    pub const ALL: [PasteFormat; 15] = [
        PasteFormat::Shapes,
        PasteFormat::Svg,
        PasteFormat::Emf,
        PasteFormat::Wmf,
        PasteFormat::Png,
        PasteFormat::Bitmap,
        PasteFormat::Bmp,
        PasteFormat::Tiff,
        PasteFormat::Jpeg,
        PasteFormat::Gif,
        PasteFormat::Html,
        PasteFormat::Rtf,
        PasteFormat::Excalidraw,
        PasteFormat::Text,
        PasteFormat::Files,
    ];

    /// The word a program names it by (`window.pasteSpecial {format}`).
    pub fn id(self) -> &'static str {
        match self {
            PasteFormat::Shapes => "shapes",
            PasteFormat::Svg => "svg",
            PasteFormat::Emf => "emf",
            PasteFormat::Wmf => "wmf",
            PasteFormat::Png => "png",
            PasteFormat::Bitmap => "bitmap",
            PasteFormat::Bmp => "bmp",
            PasteFormat::Tiff => "tiff",
            PasteFormat::Jpeg => "jpeg",
            PasteFormat::Gif => "gif",
            PasteFormat::Html => "html",
            PasteFormat::Rtf => "rtf",
            PasteFormat::Excalidraw => "excalidraw",
            PasteFormat::Text => "text",
            PasteFormat::Files => "files",
        }
    }

    /// The format a program names by `id`, if it names one.
    pub fn from_id(id: &str) -> Option<PasteFormat> {
        PasteFormat::ALL.into_iter().find(|format| format.id() == id)
    }

    /// Its name in the As list. Two names are the reference application's, **Unformatted Unicode Text** and
    /// **Bitmap**; the others are ours.
    pub fn name(self) -> &'static str {
        match self {
            PasteFormat::Shapes => "DiaCraft Shapes",
            PasteFormat::Svg => "SVG",
            PasteFormat::Emf => "Enhanced Metafile",
            PasteFormat::Wmf => "Windows Metafile",
            PasteFormat::Png => "PNG",
            PasteFormat::Bitmap => "Bitmap",
            PasteFormat::Bmp => "BMP",
            PasteFormat::Tiff => "TIFF",
            PasteFormat::Jpeg => "JPEG",
            PasteFormat::Gif => "GIF",
            PasteFormat::Html => "HTML",
            PasteFormat::Rtf => "Rich Text",
            PasteFormat::Excalidraw => "Excalidraw Scene",
            PasteFormat::Text => "Unformatted Unicode Text",
            PasteFormat::Files => "Files",
        }
    }

    /// The Result line: what a paste of it makes, in one sentence.
    pub fn result(self) -> &'static str {
        match self {
            PasteFormat::Shapes => "Pastes the shapes, which you can edit.",
            PasteFormat::Svg => "Pastes the drawing as shapes you can edit.",
            PasteFormat::Emf
            | PasteFormat::Wmf
            | PasteFormat::Png
            | PasteFormat::Bitmap
            | PasteFormat::Bmp
            | PasteFormat::Tiff
            | PasteFormat::Jpeg => "Pastes a picture, which keeps its look and cannot be edited as shapes.",
            PasteFormat::Gif => "Pastes a picture, which is kept as it is and shown as a placeholder.",
            PasteFormat::Html => "Pastes the picture inside it, or a diagram or scene in its text, or else its text in a text box.",
            PasteFormat::Rtf => "Pastes its text in a text box, without its formatting.",
            PasteFormat::Excalidraw => "Pastes the scene as shapes you can edit.",
            PasteFormat::Text => "Pastes the text in a text box, or a diagram it holds as shapes.",
            PasteFormat::Files => "Pastes the pictures among the files.",
        }
    }

    /// The entry a kind of another program's data is listed under.
    fn of(kind: Kind) -> PasteFormat {
        match kind {
            Kind::Svg => PasteFormat::Svg,
            Kind::Emf => PasteFormat::Emf,
            Kind::Wmf => PasteFormat::Wmf,
            Kind::Png => PasteFormat::Png,
            Kind::Dib => PasteFormat::Bitmap,
            Kind::Bmp => PasteFormat::Bmp,
            Kind::Tiff => PasteFormat::Tiff,
            Kind::Jpeg => PasteFormat::Jpeg,
            Kind::Gif => PasteFormat::Gif,
            Kind::CfHtml | Kind::Html => PasteFormat::Html,
            Kind::Rtf => PasteFormat::Rtf,
            Kind::Text => PasteFormat::Text,
            Kind::DropFiles | Kind::UriList => PasteFormat::Files,
        }
    }
}

/// Lists the formats the clipboard of `client` holds that a paste reads, by `deadline`. An `Err` is why it could not be asked, in words.
pub fn list_formats(client: &mut dyn Backend, deadline: Instant) -> Result<Listed, String> {
    list_formats_on(client, Platform::current(), deadline)
}

/// [`list_formats`] of a clipboard whose names are `platform`'s.
pub fn list_formats_on(client: &mut dyn Backend, platform: Platform, deadline: Instant) -> Result<Listed, String> {
    list_on(client, platform, false, deadline)
}

/// The list of Paste Special's dialog: [`list_formats`], and a text that is a scene under an entry of its own before the text. It reads that
/// text, which a list made for a menu does not.
pub fn list_paste_formats(client: &mut dyn Backend, deadline: Instant) -> Result<Listed, String> {
    list_paste_formats_on(client, Platform::current(), deadline)
}

/// [`list_paste_formats`] of a clipboard whose names are `platform`'s.
pub fn list_paste_formats_on(client: &mut dyn Backend, platform: Platform, deadline: Instant) -> Result<Listed, String> {
    list_on(client, platform, true, deadline)
}

fn list_on(client: &mut dyn Backend, platform: Platform, scenes: bool, deadline: Instant) -> Result<Listed, String> {
    let count = client.change_count();
    let names = client.formats(deadline).map_err(|why| why.to_string())?;
    let mut formats = Vec::new();
    if holds_shapes(client, &names, deadline) {
        formats.push(PasteFormat::Shapes);
    }
    for candidate in candidates(&names, platform) {
        let format = PasteFormat::of(candidate.kind);
        if !formats.contains(&format) {
            if scenes && format == PasteFormat::Text && holds_scene(client, &candidate, deadline) {
                formats.push(PasteFormat::Excalidraw);
            }
            formats.push(format);
        }
    }
    Ok(Listed { formats, snapshot: Snapshot { count, names: sorted(names) } })
}

/// Whether the text of `candidate` is a scene. A text that cannot be read is listed as text alone: its read says why when it is chosen.
fn holds_scene(client: &mut dyn Backend, candidate: &Candidate, deadline: Instant) -> bool {
    !read_time::passed(deadline)
        && matches!(client.read(&candidate.format, candidate.kind.cap(), deadline), Ok(Some(bytes)) if external::is_scene(&bytes))
}

/// Whether `names` hold DiaCraft's shapes: under their own names, or in a web page's custom format map that names them (its few bytes are read).
fn holds_shapes(client: &mut dyn Backend, names: &[String], deadline: Instant) -> bool {
    if listed(names, shapes_format()) {
        return true;
    }
    let Some(map) = web_map_format().filter(|map| listed(names, Some(map.clone()))) else { return false };
    if read_time::passed(deadline) {
        return false;
    }
    // A map that cannot be read is listed as holding no shapes: the other formats are still there to be chosen.
    matches!(client.read(&map, MAX_MAP_BYTES, deadline), Ok(Some(bytes)) if web_map_find(&bytes, native_fragment::MIME_NAME).is_some())
}

/// Reads `format` alone from the clipboard of `client`, by `deadline`. With `snapshot` the clipboard must still be as it was then.
pub fn read_format(client: &mut dyn Backend, format: PasteFormat, snapshot: Option<&Snapshot>, deadline: Instant) -> OneRead {
    read_format_on(client, Platform::current(), format, snapshot, deadline)
}

/// [`read_format`] of a clipboard whose names are `platform`'s.
pub fn read_format_on(client: &mut dyn Backend, platform: Platform, format: PasteFormat, snapshot: Option<&Snapshot>, deadline: Instant) -> OneRead {
    let before = client.change_count();
    if snapshot.is_some_and(|s| s.count.is_some() && s.count != before) {
        return OneRead::Changed;
    }
    let names = match client.formats(deadline) {
        Ok(names) => sorted(names),
        Err(why) => return OneRead::Read(offer_of(why)),
    };
    if snapshot.is_some_and(|s| s.count.is_none() && s.names != names) {
        return OneRead::Changed;
    }
    if read_time::passed(deadline) {
        return OneRead::Read(ShapesOffer::Unreadable("it did not answer in time".to_owned()));
    }
    let got =
        if format == PasteFormat::Shapes { read_shapes(client, &names, deadline) } else { read_foreign(client, &names, platform, format, deadline) };
    let offer = match got {
        // It was listed and is gone.
        Got::Missing if snapshot.is_some() => return OneRead::Changed,
        Got::Missing => ShapesOffer::Refused(format!("the clipboard holds no {}", format.name())),
        Got::Offer(offer) => offer,
    };
    // The one snapshot: the clipboard after the read is the one it was before.
    let same = match before {
        Some(before) => client.change_count() == Some(before),
        None => match client.formats(deadline) {
            Ok(after) => sorted(after) == names,
            // A read that failed is said in its own words: the failed check must not replace it with a change.
            Err(_) if matches!(&offer, ShapesOffer::Unreadable(_) | ShapesOffer::Unavailable) => return OneRead::Read(offer),
            Err(_) => false,
        },
    };
    if same { OneRead::Read(offer) } else { OneRead::Changed }
}

/// The shapes under their own names, else in the place a web page's map names.
fn read_shapes(client: &mut dyn Backend, names: &[String], deadline: Instant) -> Got {
    if let Some(shapes) = shapes_format().filter(|f| listed(names, Some(f.clone()))) {
        return match client.read(&shapes, MAX_OFFER_BYTES, deadline) {
            Ok(Some(bytes)) => Got::Offer(ShapesOffer::Shapes(bytes)),
            Ok(None) => Got::Missing,
            Err(why) => Got::Offer(offer_of(why)),
        };
    }
    let Some(map) = web_map_format().filter(|f| listed(names, Some(f.clone()))) else { return Got::Missing };
    let n = match client.read(&map, MAX_MAP_BYTES, deadline) {
        Ok(Some(bytes)) => web_map_find(&bytes, native_fragment::MIME_NAME),
        Ok(None) => None,
        Err(why) => return Got::Offer(offer_of(why)),
    };
    let Some(data) = n.and_then(web_data_format) else { return Got::Missing };
    match client.read(&data, MAX_OFFER_BYTES, deadline) {
        Ok(Some(bytes)) => Got::Offer(ShapesOffer::Shapes(bytes)),
        Ok(None) => Got::Missing,
        Err(why) => Got::Offer(offer_of(why)),
    }
}

/// Another program's format of the kind `format` lists, read and checked by the engine's reader of that kind.
fn read_foreign(client: &mut dyn Backend, names: &[String], platform: Platform, format: PasteFormat, deadline: Instant) -> Got {
    // A scene is read from the text of the clipboard.
    let listed_as = if format == PasteFormat::Excalidraw { PasteFormat::Text } else { format };
    let Some(candidate) = candidates(names, platform).into_iter().find(|c| PasteFormat::of(c.kind) == listed_as) else { return Got::Missing };
    let kind = candidate.kind;
    let bytes = match client.read(&candidate.format, kind.cap(), deadline) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Got::Missing,
        Err(why) => return Got::Offer(offer_of(why)),
    };
    let read = match format {
        PasteFormat::Excalidraw if !external::is_scene(&bytes) => return Got::Missing,
        // The text itself was chosen: a scene in it is its words.
        PasteFormat::Text => external::read_words(&bytes),
        _ => external::read(kind, &bytes),
    };
    Got::Offer(match read {
        Err(why) => ShapesOffer::Refused(why),
        // No other format takes its place: a format with nothing to paste is said to hold nothing.
        Ok(Read::Nothing(why)) => ShapesOffer::Refused(why.unwrap_or_else(|| format!("the {} holds nothing to paste", kind.word()))),
        Ok(Read::Content(content)) => ShapesOffer::External(Arc::from(content)),
        // A format a plain Paste passes over (an SVG with no editable form) is the one chosen here, so its words are said.
        Ok(Read::Skipped(why)) => ShapesOffer::Refused(why),
    })
}

/// The format a program names, for a refusal that lists the words it takes.
pub(crate) fn paste_format_words() -> String {
    let ids: Vec<&str> = PasteFormat::ALL.iter().map(|f| f.id()).collect();
    ids.join(", ")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/system_clipboard/special/tests.rs"]
mod tests;
