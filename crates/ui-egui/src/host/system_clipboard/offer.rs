//! The portable half of the system clipboard: the item a copy puts there, the browser's web custom format map, and the read of what is there,
//! step by step, so that a host whose reads come back later drives it as one that waits for each does.
//!
//! `docs/commands/clipboard.md` gives the rules: "Shapes on the system clipboard" and "The browser build's clipboard" for the item, best first
//! (a copy that holds shapes or a picture offers no plain text; the drawing's path goes only under DiaCraft's own names),
//! and "Another program's data" for the read of another program's formats, which ones are passed over, the list of files
//! that holds a picture and the one snapshot. Everything read is another program's: a map is read within its cap and finds
//! only the numbered names the Clipboard API gives (`diacraft_clipboard::webmap`), shapes within the cap of a format, and the formats of
//! [`external`](super::external) within their kind's cap, checked by the engine (`diacraft_engine::external`) on the thread that reads.

mod foreign;

pub use diacraft_clipboard::webmap::{
    MAX_MAP_BYTES, Platform, data_format as web_data_format, find as web_map_find, map_format as web_map_format, write as web_map,
};

use foreign::Foreign;

use std::collections::VecDeque;
use std::sync::Arc;

use diacraft_clipboard::{Backend, ClipboardError, CustomFormat, Format, Item, MAX_OFFER_BYTES};
use diacraft_engine::draw::ClipboardPicture;
use diacraft_engine::external::{self, Content, External, Kind, Read};
use diacraft_engine::native_fragment;

// The clipboard's deadlines are `web_time`'s, which is std's but in the browser, where std's panics.
use web_time::Instant;

use super::external::{Candidate, candidates, unread};
use super::{ShapesOffer, read_time};

/// The most bytes of a fragment that goes to the web custom format map as well: the item holds each copy, and the rich formats to come beside them.
pub const MAX_WEB_COPY: usize = 32 * 1024 * 1024;

/// The most steps of a read: the steps end of themselves, and the bound keeps a mistake from spinning.
const MAX_STEPS: usize = 64;

/// What a read needs next.
#[derive(Debug)]
pub enum Want {
    /// Whether the clipboard still holds what this program wrote: [`OfferRead::owns`].
    Owns,
    /// The names of what it holds: [`OfferRead::types`].
    Types,
    /// The data of this format, at most this many bytes: [`OfferRead::loaded`].
    Load(Format, usize),
    /// The clipboard's change count, where the system keeps one: [`OfferRead::generation`].
    Generation,
    /// Nothing: this is what the clipboard holds.
    Done(ShapesOffer),
}

#[derive(Debug)]
enum Step {
    Owns,
    Types,
    Shapes {
        map: bool,
    },
    Map,
    Data(usize),
    /// Another program's formats.
    Foreign(Box<Foreign>),
    Done(ShapesOffer),
}

/// What the list of files gave, kept until the formats above it have had their try.
#[derive(Debug)]
enum Deferred {
    /// What a list that holds no picture gave: a drawing, which a paste offers, or nothing else.
    Content(Arc<External>),
    /// It held nothing to paste, in words when there is something to say.
    Nothing(Option<String>),
    /// It could not be read, as an offer in words.
    Offer(ShapesOffer),
}

#[derive(Debug)]
enum Phase {
    Loading {
        before: Option<u64>,
    },
    /// The content is read; the change count is compared.
    Counted {
        before: u64,
        found: Arc<External>,
    },
    /// The content is read; the names are compared.
    Listing {
        found: Arc<External>,
    },
}

/// A read of what the clipboard holds of the shapes, one step at a time. An answer given when another is wanted changes nothing.
#[derive(Debug)]
pub struct OfferRead {
    step: Step,
    platform: Platform,
    /// The names listed, kept for the read of another program's formats when no shapes are there after all, by their own name or by the web map.
    names: Vec<String>,
    /// The change count taken before the names were listed (`None`: not taken yet; `Some(None)`: the system keeps none).
    counted: Option<Option<u64>>,
}

impl OfferRead {
    /// A read. `trust_own`: the window holds the copy it last put there, so that finding it there needs no read.
    pub fn new(trust_own: bool) -> OfferRead {
        OfferRead::on(Platform::current(), trust_own)
    }

    /// [`OfferRead::new`] of a clipboard whose names are `platform`'s.
    pub fn on(platform: Platform, trust_own: bool) -> OfferRead {
        OfferRead { step: if trust_own { Step::Owns } else { Step::Types }, platform, names: Vec::new(), counted: None }
    }

    pub fn want(&self) -> Want {
        let load = |format: Option<Format>, cap: usize| format.map_or(Want::Done(ShapesOffer::Other), |format| Want::Load(format, cap));
        match &self.step {
            Step::Owns => Want::Owns,
            // The count before the list, so that a change between the two is seen.
            Step::Types if self.counted.is_none() => Want::Generation,
            Step::Types => Want::Types,
            Step::Shapes { .. } => load(shapes_format(), MAX_OFFER_BYTES),
            Step::Map => load(web_map_format(), MAX_MAP_BYTES),
            Step::Data(n) => load(web_data_format(*n), MAX_OFFER_BYTES),
            Step::Foreign(foreign) => match &foreign.phase {
                Phase::Counted { .. } => Want::Generation,
                Phase::Listing { .. } => Want::Types,
                Phase::Loading { .. } => match foreign.probe.as_ref().or_else(|| foreign.candidates.front()) {
                    Some(candidate) => Want::Load(candidate.format.clone(), candidate.kind.cap()),
                    None => Want::Done(ShapesOffer::Other),
                },
            },
            Step::Done(offer) => Want::Done(offer.clone()),
        }
    }

    pub fn owns(&mut self, answer: Result<bool, ClipboardError>) {
        if !matches!(self.step, Step::Owns) {
            return;
        }
        self.step = match answer {
            Ok(true) => Step::Done(ShapesOffer::Own),
            Ok(false) => Step::Types,
            Err(why) => Step::Done(offer_of(why)),
        };
    }

    pub fn types(&mut self, answer: Result<Vec<String>, ClipboardError>) {
        if let Step::Foreign(foreign) = &self.step {
            if let Phase::Listing { found } = &foreign.phase {
                self.step = Step::Done(match answer {
                    Ok(names) if sorted(names.clone()) == foreign.listed => ShapesOffer::External(Arc::clone(found)),
                    Ok(_) => changed(),
                    Err(why) => offer_of(why),
                });
            }
            return;
        }
        if !matches!(self.step, Step::Types) || self.counted.is_none() {
            return;
        }
        let before = self.counted.flatten();
        self.step = match answer {
            Ok(names) => {
                let map = listed(&names, web_map_format());
                if listed(&names, shapes_format()) {
                    // Kept: the shapes may come back empty, and then the other formats listed are tried.
                    self.names = names;
                    Step::Shapes { map }
                } else if map {
                    self.names = names;
                    Step::Map
                } else if names.is_empty() {
                    Step::Done(ShapesOffer::Empty)
                } else {
                    foreign_step(names, self.platform, before)
                }
            }
            Err(why) => Step::Done(offer_of(why)),
        };
    }

    /// The change count the system keeps, `None` where it keeps none.
    pub fn generation(&mut self, answer: Option<u64>) {
        if matches!(self.step, Step::Types) {
            // Only the first count before the list: the one wanted.
            self.counted.get_or_insert(answer);
            return;
        }
        let Step::Foreign(foreign) = &mut self.step else { return };
        match &foreign.phase {
            Phase::Counted { before, found } => {
                let offer = if answer == Some(*before) { ShapesOffer::External(Arc::clone(found)) } else { changed() };
                self.step = Step::Done(offer);
            }
            Phase::Loading { .. } | Phase::Listing { .. } => {}
        }
    }

    /// The data of the format of another program's that was loaded.
    fn loaded_foreign(&mut self, answer: Result<Option<Vec<u8>>, ClipboardError>) {
        let Step::Foreign(foreign) = &mut self.step else { return };
        let Phase::Loading { before } = foreign.phase else { return };
        let (candidate, probe) = match foreign.probe.take() {
            Some(candidate) => (candidate, true),
            None => {
                let Some(candidate) = foreign.candidates.pop_front() else { return };
                (candidate, false)
            }
        };
        // The Windows metafile handle gives way to the next format when it cannot be pasted: an EMF under another name
        // does not.
        let handle = candidate.format == Format::Emf;
        let mut next = match answer {
            Err(why) if handle => {
                foreign.pass(handle_unread(Some(&why)));
                None
            }
            Ok(None) if handle => {
                foreign.pass(handle_unread(None));
                None
            }
            Err(why) => {
                let offer = offer_of(why);
                if probe {
                    foreign.deferred = Some(Deferred::Offer(offer));
                    None
                } else {
                    Some(offer)
                }
            }
            // It was listed and is gone: the clipboard changed under the read.
            Ok(None) => Some(changed()),
            Ok(Some(bytes)) => match external::read(candidate.kind, &bytes) {
                Err(why) if handle => {
                    foreign.pass(why);
                    None
                }
                Err(why) => {
                    let offer = ShapesOffer::Refused(why);
                    if probe {
                        foreign.deferred = Some(Deferred::Offer(offer));
                        None
                    } else {
                        Some(offer)
                    }
                }
                // A format that cannot be pasted in the form a paste makes of it gives way to the next; the first one's words are kept.
                Ok(Read::Skipped(why)) => {
                    foreign.pass(why);
                    None
                }
                Ok(Read::Nothing(why)) => {
                    if probe {
                        foreign.deferred = Some(Deferred::Nothing(why));
                    } else {
                        foreign.why = foreign.why.take().or(why);
                    }
                    None
                }
                Ok(Read::Content(content)) => {
                    // A list of files is taken before the others only when it holds a picture.
                    if probe && !holds_picture(&content) {
                        foreign.deferred = Some(Deferred::Content(Arc::from(content)));
                    } else {
                        let found = Arc::from(content);
                        foreign.phase = match before {
                            Some(before) => Phase::Counted { before, found },
                            None => Phase::Listing { found },
                        };
                        return;
                    }
                    None
                }
            },
        };
        if next.is_none() {
            next = foreign.finish(before);
        }
        if let Some(offer) = next {
            self.step = Step::Done(offer);
        }
    }

    pub fn loaded(&mut self, answer: Result<Option<Vec<u8>>, ClipboardError>) {
        if matches!(self.step, Step::Foreign(_)) {
            self.loaded_foreign(answer);
            return;
        }
        let before = self.counted.flatten();
        let next = match (&self.step, answer) {
            (Step::Shapes { .. } | Step::Map | Step::Data(_), Err(why)) => Step::Done(offer_of(why)),
            (Step::Shapes { .. } | Step::Data(_), Ok(Some(bytes))) => Step::Done(ShapesOffer::Shapes(bytes)),
            (Step::Shapes { map: true }, Ok(None)) => Step::Map,
            // A web page's map with no shapes of DiaCraft's, or none there: its other formats are another program's.
            (Step::Map, Ok(Some(bytes))) => match web_map_find(&bytes, native_fragment::MIME_NAME) {
                Some(n) => Step::Data(n),
                None => foreign_step(std::mem::take(&mut self.names), self.platform, before),
            },
            // Shapes listed that hold nothing, and no web map to look in, or a map or its data that holds none: the other formats are another program's.
            (Step::Shapes { map: false } | Step::Map | Step::Data(_), Ok(None)) => {
                foreign_step(std::mem::take(&mut self.names), self.platform, before)
            }
            _ => return,
        };
        self.step = next;
    }
}

/// DiaCraft's shapes format.
pub fn shapes_format() -> Option<Format> {
    CustomFormat::new(native_fragment::WINDOWS_NAME, native_fragment::MAC_NAME, native_fragment::MIME_NAME).ok().map(Format::Custom)
}

/// The item of a copy with no pictures: `fragment`, the shapes in their format, when they could be written, and `labels`, the text of their labels, when the
/// copy is text alone. The notes say what could not go in.
pub fn shapes_item(fragment: Option<&[u8]>, labels: &str, platform: Platform) -> (Item, Vec<String>) {
    copy_item(fragment, labels, None, platform)
}

/// The item of a copy: the shapes ([`shapes_item`]), then the pictures of `picture` (`picture.rs`), then the labels' text when the copy is text
/// alone. A copy that holds shapes or a picture offers no plain text (the item 6). The notes say what could
/// not go in.
pub fn copy_item(fragment: Option<&[u8]>, labels: &str, picture: Option<&ClipboardPicture>, platform: Platform) -> (Item, Vec<String>) {
    item_of(fragment, labels, picture, platform, false)
}

/// [`copy_item`], or with `alone` the item of Copy Page as Picture: the pictures only, the SVG marked as a picture of a page (`picture.rs`).
fn item_of(fragment: Option<&[u8]>, labels: &str, picture: Option<&ClipboardPicture>, platform: Platform, alone: bool) -> (Item, Vec<String>) {
    let mut item = Item::new();
    let mut notes = Vec::new();
    if let Some(fragment) = fragment {
        let added = shapes_format()
            .ok_or_else(|| "the shapes have no format name".to_owned())
            .and_then(|format| item.add(format, fragment.to_vec()).map_err(|why| why.to_string()));
        match added {
            Ok(()) if fragment.len() <= MAX_WEB_COPY => {
                if let (Some(map), Some(data)) = (web_map_format(), web_data_format(0)) {
                    // Never the path of the drawing: a web page reads this copy.
                    let web = native_fragment::without_source(fragment).map_err(|why| why.to_string()).and_then(|anonymous| {
                        item.add(map, web_map(native_fragment::MIME_NAME, 0, platform))
                            .and_then(|()| item.add(data, anonymous))
                            .map_err(|why| why.to_string())
                    });
                    if let Err(why) = web {
                        notes.push(format!("a web page cannot read the shapes copied: {why}"));
                    }
                }
            }
            Ok(()) => notes.push("the shapes are too large to be put there for a web page too".to_owned()),
            Err(why) => notes.push(format!("the shapes could not be put on the system clipboard: {why}")),
        }
    }
    if let Some(picture) = picture {
        super::picture::offer(&mut item, picture, labels, platform, alone, &mut notes);
    }
    if fragment.is_none()
        && picture.is_none()
        && !labels.is_empty()
        && let Err(why) = item.add(Format::Text, labels.as_bytes().to_vec())
    {
        notes.push(format!("the labels' text could not be put on the system clipboard: {why}"));
    }
    (item, notes)
}

/// The item of Copy Page as Picture: the pictures of `picture` and nothing else, the item of [`copy_item`] in its pictures-only mode. No shapes
/// format, no web form of it and no plain text; the HTML holds the PNG alone, with no labels, and there is none when no bitmap can be made (a page past 16,384 pixels a
/// side). **Its SVG carries the mark of a picture of a page** (`diacraft_engine::external::PAGE_PICTURE_ATTRIBUTE`), so that a paste into DiaCraft passes it over and takes the
/// metafile or the bitmap beside it, one picture shape, and not the shapes an SVG becomes. The notes say what could not go in.
pub fn page_picture_item(picture: &ClipboardPicture, platform: Platform) -> (Item, Vec<String>) {
    item_of(None, "", Some(picture), platform, true)
}

/// The first step of a read of another program's formats among `names`, the names of a clipboard of `platform`, whose change count before they were listed was `before`.
fn foreign_step(names: Vec<String>, platform: Platform, before: Option<u64>) -> Step {
    let mut candidates: VecDeque<Candidate> = candidates(&names, platform).into();
    let probe = take_file_list(&mut candidates);
    let why = unread(&names, platform);
    if candidates.is_empty() && probe.is_none() {
        return Step::Done(why.map_or(ShapesOffer::Other, ShapesOffer::Refused));
    }
    Step::Foreign(Box::new(Foreign { candidates, probe, deferred: None, listed: sorted(names), why, passed: None, phase: Phase::Loading { before } }))
}

/// The list of files among `candidates`, taken out to be read first: a list that holds a picture comes before the text and pictures beside it. A list is one of the kind of a
/// list of addresses or of files, under the system's own format or under a name of its own (GNOME's `x-special/gnome-copied-files`).
fn take_file_list(candidates: &mut VecDeque<Candidate>) -> Option<Candidate> {
    let at = candidates.iter().position(|candidate| matches!(candidate.kind, Kind::UriList | Kind::DropFiles))?;
    candidates.remove(at)
}

/// Whether what a list of files gave holds a picture: what the read of a list keeps as a picture of the paste.
fn holds_picture(external: &External) -> bool {
    matches!(&external.content, Content::Files(files) if !files.pictures.is_empty())
}

/// Why the Windows metafile handle could not be read, in words that hold none of its data: said only when no format is pasted.
fn handle_unread(why: Option<&ClipboardError>) -> String {
    const MIB: usize = 1024 * 1024;
    let what = Kind::Emf.word();
    match why {
        Some(ClipboardError::TooLarge { limit }) if *limit >= MIB => format!("the {what} is larger than the {} MiB a paste takes", limit / MIB),
        Some(ClipboardError::TooLarge { limit }) => format!("the {what} is larger than the {limit} bytes a paste takes"),
        Some(other) => format!("the {what} there could not be read: {other}"),
        None => format!("the {what} there could not be read"),
    }
}

/// What a read says of a clipboard that changed under it.
fn changed() -> ShapesOffer {
    ShapesOffer::Unreadable("it changed while it was read".to_owned())
}

/// The names, sorted, so that two listings are compared whatever their order.
pub(super) fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort_unstable();
    names
}

/// Why a read could not be made, as an offer: no clipboard to ask, or one that holds something it did not give.
pub(super) fn offer_of(why: ClipboardError) -> ShapesOffer {
    match why {
        ClipboardError::Unavailable(_) | ClipboardError::Unsupported(_) | ClipboardError::Closed => ShapesOffer::Unavailable,
        ClipboardError::TooLarge { limit } => ShapesOffer::Unreadable(format!("what it holds is larger than the {limit} bytes that are read")),
        other => ShapesOffer::Unreadable(other.to_string()),
    }
}

/// Whether `names`, what the clipboard lists, holds a name of `format`.
pub(super) fn listed(names: &[String], format: Option<Format>) -> bool {
    format.is_some_and(|format| {
        let own: Vec<&str> = match &format {
            Format::Custom(custom) => vec![custom.windows(), custom.mac(), custom.mime()],
            other => other.mime_names(),
        };
        names.iter().any(|name| own.contains(&name.as_str()))
    })
}

/// Reads what the clipboard of `client` holds, every step by `deadline`.
pub fn read_offer(client: &mut dyn Backend, trust_own: bool, deadline: Instant) -> ShapesOffer {
    read_offer_on(client, Platform::current(), trust_own, deadline)
}

/// [`read_offer`] of a clipboard whose names are `platform`'s. Past `deadline` nothing more is read, and nothing read is taken.
pub fn read_offer_on(client: &mut dyn Backend, platform: Platform, trust_own: bool, deadline: Instant) -> ShapesOffer {
    let mut read = OfferRead::on(platform, trust_own);
    for _ in 0..MAX_STEPS {
        let want = read.want();
        if read_time::passed(deadline) {
            return ShapesOffer::Unreadable("it did not answer in time".to_owned());
        }
        if let Want::Done(offer) = want {
            return offer;
        }
        match want {
            Want::Owns => read.owns(client.owns(deadline)),
            Want::Types => read.types(client.formats(deadline)),
            Want::Generation => read.generation(client.change_count()),
            Want::Load(format, cap) => read.loaded(client.read(&format, cap, deadline)),
            Want::Done(_) => {}
        }
    }
    ShapesOffer::Unreadable("the read did not end".to_owned())
}
