//! A page written as a scene: the elements its shapes become, with the reader's own element records.
//!
//! The caller says what each shape draws, in scene pixels (96 to the inch, y down from the page's top), back to front: a box element, a path, a connector, a picture, a text in a
//! container or on its own. [`Writer`] makes the element, holds the scene to the reader's budgets and, in [`Writer::finish`], gives the elements their ids, seeds and order keys. The
//! [`Scene`] it gives is written as a file, as clipboard text, or inside a picture ([`carrier`]).

pub mod carrier;

mod identity;
mod json;
mod look;
mod order;
mod place;
mod scene;
mod write_error;

pub use identity::{Group, Kept, Stream};
pub use json::SOURCE;
pub use look::{Ink, Look, corner_is_kept};
pub use place::{BoxKind, Place, is_a_dot, is_too_long};
pub use scene::Scene;
pub use write_error::WriteError;

use crate::model::price;
use crate::scene::{Binding, Corner, Element};
use crate::setting::Setting;
use crate::tables;
use crate::{ImportError, Limits};

/// An element of a [`Writer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Made(usize);

/// What every element of one shape has.
#[derive(Debug, Clone, Default)]
pub struct Of {
    /// Where its new ids and seeds are drawn from.
    pub stream: Stream,
    /// The groups it is in, the deepest first.
    pub groups: Vec<Group>,
    pub link: Option<String>,
    pub locked: bool,
    /// What a scene it was opened from said of the element.
    pub kept: Kept,
}

/// Where a text stands across its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Where a text stands down its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerticalAlign {
    Top,
    Middle,
    Bottom,
}

/// A text as it is laid out.
#[derive(Debug, Clone)]
pub struct Words {
    /// The lines as they are laid out, between line feeds.
    pub text: String,
    /// The text with only its own line breaks.
    pub original: String,
    /// The size of its letters, px.
    pub size: f64,
    /// The face the drawing names.
    pub face: String,
    pub align: Align,
    pub vertical: VerticalAlign,
    /// The height of a line in letter sizes; `None` for the family's own.
    pub line_height: Option<f64>,
    /// How wide the widest line is, px.
    pub width: f64,
    pub ink: Ink,
}

/// A picture as its part holds it.
#[derive(Debug, Clone, Copy)]
pub struct Picture<'a> {
    pub mime: &'static str,
    pub bytes: &'a [u8],
}

/// A picture that is among the files of its scene, by its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Filed(usize);

/// The part of a picture that shows: from its top left, in its own pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crop {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// The width and height of the whole picture, in its own pixels.
    pub natural: (f64, f64),
}

/// An element on its way, its references to others by their place.
struct Draft {
    element: Element,
    stream: Stream,
    kept: Kept,
    groups: Vec<Group>,
    container: Option<Made>,
    label: Option<Made>,
    /// The arrows that hold it, each once.
    arrows: Vec<Made>,
    ends: [Option<Made>; 2],
    autosize: bool,
    closed: bool,
    crop: Option<Crop>,
}

/// The elements of one scene, back to front.
pub struct Writer<'l> {
    limits: &'l Limits,
    drafts: Vec<Draft>,
    groups: Vec<Stream>,
    points: usize,
    /// The bytes of the texts, the links and the kept ids of its elements.
    letters: usize,
    files: json::Files,
    /// What the reader is charged for the elements it holds, so far ([`price::element`]).
    price: u64,
}

impl<'l> Writer<'l> {
    /// A scene that stays within the reader's `limits`.
    pub fn new(limits: &'l Limits) -> Self {
        Self { limits, drafts: Vec::new(), groups: Vec::new(), points: 0, letters: 0, files: json::Files::new(limits), price: price::DOCUMENT }
    }

    /// How many elements it holds.
    pub fn len(&self) -> usize {
        self.drafts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty()
    }

    /// A group whose id is drawn from `stream`.
    pub fn group(&mut self, stream: Stream) -> Group {
        self.groups.push(stream);
        Group(self.groups.len() - 1)
    }

    /// A rectangle, an ellipse or a diamond. `corner` is the radius of its corners, px.
    pub fn shape(&mut self, kind: BoxKind, place: Place, look: &Look, corner: Option<f64>, of: Of) -> Result<Made, WriteError> {
        let mut element = self.boxed(kind.name(), place)?;
        look.apply(&mut element);
        if let Some(radius) = corner.filter(|r| r.is_finite() && *r > 0.) {
            element.roundness = Setting::Object;
            element.corner = Corner { kind: Some(3.), value: Some(place::px(radius)) };
        }
        self.add(element, of)
    }

    /// A path through `points`: closed, and filled when the look has a fill, when the last is the first; a path with two ends is never filled.
    pub fn line(&mut self, points: &[[f64; 2]], look: &Look, of: Of) -> Result<Made, WriteError> {
        let closed = points.len() > 2 && points.first() == points.last();
        let look = if closed { *look } else { Look { fill: None, ..*look } };
        let mut element = self.linear("line", points)?;
        look.apply(&mut element);
        let made = self.add(element, of)?;
        if let Some(draft) = self.drafts.get_mut(made.0) {
            draft.closed = closed && points.len() >= 4;
        }
        Ok(made)
    }

    /// A connector's route, with what draws its two ends.
    pub fn arrow(&mut self, points: &[[f64; 2]], look: &Look, heads: [Option<&'static str>; 2], of: Of) -> Result<Made, WriteError> {
        let mut element = self.linear("arrow", points)?;
        Look { fill: None, ..*look }.apply(&mut element);
        let [start, end] = heads.map(|head| head.map_or(Setting::Null, |name| Setting::Text(name.to_owned())));
        (element.start_arrow, element.end_arrow) = (start, end);
        self.add(element, of)
    }

    /// Takes a picture among the files, each distinct one once. `None` for a picture past what the reader takes of one, or of all of them together. All its bytes are looked at: a picture that
    /// many elements show is given once.
    pub fn file(&mut self, picture: &Picture<'_>) -> Result<Option<Filed>, WriteError> {
        Ok(self.files.add(picture)?.map(Filed))
    }

    /// A picture in its box, `flipped` across and down, with the part of it that shows.
    pub fn image(&mut self, place: Place, file: Filed, flipped: (bool, bool), crop: Option<Crop>, of: Of) -> Result<Made, WriteError> {
        let mut element = self.boxed("image", place)?;
        Look::default().apply(&mut element);
        element.file = self.files.id(file.0);
        let sign = |flip: bool| if flip { -1. } else { 1. };
        element.scale = vec![Some(sign(flipped.0)), Some(sign(flipped.1))];
        let made = self.add(element, of)?;
        if let Some(draft) = self.drafts.get_mut(made.0) {
            draft.crop = crop;
        }
        Ok(made)
    }

    /// A text that belongs to nothing, its box in the middle of `centre`, turned by `angle`.
    pub fn free_text(&mut self, words: &Words, centre: [f64; 2], angle: f64, of: Of) -> Result<Made, WriteError> {
        let (mut element, [width, height]) = self.words(words)?;
        let place = Place { x: centre[0] - width / 2., y: centre[1] - height / 2., width, height, angle };
        self.put(&mut element, place)?;
        let made = self.add(element, of)?;
        if let Some(draft) = self.drafts.get_mut(made.0) {
            draft.autosize = true;
        }
        Ok(made)
    }

    /// The text of the box element `container`, where the source editor puts a text of that size and those alignments in it.
    pub fn text_in(&mut self, container: Made, words: &Words, of: Of) -> Result<Made, WriteError> {
        let (mut element, size) = self.words(words)?;
        let held = self.drafts.get(container.0).map(|draft| &draft.element);
        let place = held.map(|held| place::inside(held, size, words.align, words.vertical)).unwrap_or_default();
        self.put(&mut element, place)?;
        self.bound(container, element, of)
    }

    /// The text of the arrow `container`, its middle at `at`, the share `share` of the way along it.
    pub fn text_on(&mut self, container: Made, words: &Words, at: [f64; 2], share: f64, of: Of) -> Result<Made, WriteError> {
        let (mut element, [width, height]) = self.words(words)?;
        self.put(&mut element, Place { x: at[0] - width / 2., y: at[1] - height / 2., width, height, angle: 0. })?;
        element.label_position = Some(share.clamp(0., 1.)).filter(|share| share.is_finite());
        self.bound(container, element, of)
    }

    fn bound(&mut self, container: Made, element: Element, of: Of) -> Result<Made, WriteError> {
        let groups = self.drafts.get(container.0).map(|draft| draft.groups.clone()).unwrap_or_default();
        let made = self.add(element, Of { groups, ..of })?;
        if let Some(draft) = self.drafts.get_mut(made.0) {
            draft.container = Some(container);
        }
        if let Some(draft) = self.drafts.get_mut(container.0) {
            draft.label = Some(made);
        }
        Ok(made)
    }

    /// Hold an end of `arrow` to `target`: at its place in the target's box (`inside`), or outside the target, aimed at that place. Both ends of an arrow are bound before the next arrow's.
    pub fn bind(&mut self, arrow: Made, begin: bool, target: Made, inside: bool) {
        let Some((points, [x, y])) = self.drafts.get(arrow.0).map(|draft| (&draft.element.points, [draft.element.x, draft.element.y])) else {
            return;
        };
        let Some([dx, dy]) = (if begin { points.first() } else { points.last() }).copied() else { return };
        let Some(held) = self.drafts.get_mut(target.0) else { return };
        let binding = Binding {
            // The target's id is given when every id is known.
            target: String::new(),
            focus: Some(0.),
            gap: Some(place::gap(&held.element)),
            fixed_point: Some(place::fixed_point(&held.element, [x + dx, y + dy]).map(Some)),
            mode: Some(if inside { "inside" } else { "orbit" }.to_owned()),
        };
        // An arrow that holds one shape at both ends is listed once: its two ends are bound one after the other.
        if held.arrows.last() != Some(&arrow) {
            held.arrows.push(arrow);
        }
        let Some(draft) = self.drafts.get_mut(arrow.0) else { return };
        let [start, end] = &mut draft.ends;
        if begin {
            (*start, draft.element.start_binding) = (Some(target), Some(binding));
        } else {
            (*end, draft.element.end_binding) = (Some(target), Some(binding));
        }
    }

    /// A text element with its size, at no place yet.
    fn words(&self, words: &Words) -> Result<(Element, [f64; 2]), WriteError> {
        for text in [&words.text, &words.original] {
            if text.len() > self.limits.max_label_bytes.min(1 << 20) {
                return Err(WriteError::complex(format!("a text of it is longer than {} bytes", grouped(self.limits.max_label_bytes.min(1 << 20)))));
            }
        }
        let family = family_of(&words.face).0;
        let line_height = words.line_height.map_or(family.line_height, |n| place::within(n, tables::LINE_HEIGHTS, family.line_height));
        let size = place::px(place::within(words.size, tables::SIZES, tables::USUAL_SIZE));
        let lines = words.text.split('\n').count().max(1) as f64;
        let name = |word: &str| Setting::Text(word.to_owned());
        let mut element = Element {
            kind: "text".to_owned(),
            text: Some(words.text.clone()),
            original_text: Some(words.original.clone()),
            font_size: Setting::Number(size),
            font_family: Setting::Number(f64::from(family.number)),
            line_height: Setting::Number(place::px(line_height)),
            text_align: name(match words.align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
            }),
            vertical_align: name(match words.vertical {
                VerticalAlign::Top => "top",
                VerticalAlign::Middle => "middle",
                VerticalAlign::Bottom => "bottom",
            }),
            ..Default::default()
        };
        Look { line: Some(words.ink), ..Look::default() }.apply(&mut element);
        // As wide as the text is in the size that is written.
        let grown = if words.size > 0. { size / words.size } else { 1. };
        Ok((element, [place::px_up(words.width * grown), place::px(lines * size * line_height)]))
    }

    fn boxed(&self, kind: &str, place: Place) -> Result<Element, WriteError> {
        let mut element = Element { kind: kind.to_owned(), ..Default::default() };
        self.put(&mut element, place)?;
        Ok(element)
    }

    fn put(&self, element: &mut Element, place: Place) -> Result<(), WriteError> {
        let place = place.written();
        self.in_range(&[place.x, place.y, place.width, place.height, place.angle])?;
        (element.x, element.y, element.width, element.height, element.angle) = (place.x, place.y, place.width, place.height, place.angle);
        Ok(())
    }

    fn linear(&mut self, kind: &str, points: &[[f64; 2]]) -> Result<Element, WriteError> {
        let cap = self.limits.max_points_each.min(20_000);
        if points.len() > cap {
            return Err(WriteError::complex(format!("a line of it has more than {} points", grouped(cap))));
        }
        let all = self.limits.max_points_total.min(1_000_000);
        self.points = self.points.saturating_add(points.len());
        if self.points > all {
            return Err(WriteError::complex(format!("its lines have more than {} points together", grouped(all))));
        }
        let path = place::path(points).ok_or_else(WriteError::number)?;
        self.in_range(path.points.as_flattened())?;
        self.in_range(&[path.x, path.y, path.width, path.height])?;
        Ok(Element { kind: kind.to_owned(), x: path.x, y: path.y, width: path.width, height: path.height, points: path.points, ..Default::default() })
    }

    fn in_range(&self, numbers: &[f64]) -> Result<(), WriteError> {
        let most = self.limits.max_coord.min(1_000_000.);
        if !numbers.iter().all(|n| n.is_finite()) {
            return Err(WriteError::number());
        }
        if numbers.iter().any(|n| n.abs() > most) {
            return Err(WriteError::complex(format!("a shape of it stands more than {} pixels away", grouped(most as usize))));
        }
        Ok(())
    }

    fn add(&mut self, mut element: Element, of: Of) -> Result<Made, WriteError> {
        let most = self.limits.max_elements.min(100_000);
        if self.drafts.len() >= most {
            return Err(WriteError::complex(format!("it has more than {} elements", grouped(most))));
        }
        let depth = self.limits.max_group_depth.min(64);
        if of.groups.len() > depth {
            return Err(WriteError::complex(format!("its groups are more than {depth} deep")));
        }
        element.locked = of.locked;
        element.link = of.link.filter(|link| link.len() <= self.limits.max_label_bytes.min(1 << 20));
        // One text of a master is the text of each of its shapes: the scene is refused here, and not when all of them are held.
        let texts = [&element.link, &element.text, &element.original_text, &of.kept.id];
        let letters = texts.iter().filter_map(|text| text.as_ref().map(String::len)).fold(self.letters, usize::saturating_add);
        let most = self.limits.max_file_bytes.min(64 << 20);
        if letters > most {
            return Err(WriteError::large(format!("its text is longer than {} bytes", grouped(most))));
        }
        // The reader's price of each element is kept as it is added: a page past what the reader has memory for is refused here, and not when all of it is held.
        let price = self.price.saturating_add(price::element(&element, self.limits).map_err(WriteError::read)?);
        if price > self.limits.live_bytes() {
            return Err(WriteError::read(ImportError::live_memory()));
        }
        (self.letters, self.price) = (letters, price);
        self.drafts.try_reserve(1).map_err(|_| WriteError::memory())?;
        self.drafts.push(Draft {
            element,
            stream: of.stream,
            kept: of.kept,
            groups: of.groups,
            container: None,
            label: None,
            arrows: Vec::new(),
            ends: [None; 2],
            autosize: false,
            closed: false,
            crop: None,
        });
        Ok(Made(self.drafts.len() - 1))
    }

    /// The scene, its elements named: the ids and seeds kept from a scene the drawing was opened from where they can be given back, new ones for the rest. `now` is the
    /// time it is written at, milliseconds since 1970.
    pub fn finish(self, now: i64) -> Result<Scene, WriteError> {
        let Writer { limits, drafts, groups, files, .. } = self;
        let named = identity::name(&drafts, &groups, limits.max_id_bytes.min(256));
        let id = |made: Option<Made>| made.and_then(|made| named.elements.get(made.0)).map(|known| known.id.clone());
        let mut written = Vec::new();
        written.try_reserve_exact(drafts.len()).map_err(|_| WriteError::memory())?;
        for (at, draft) in drafts.iter().enumerate() {
            let known = named.elements.get(at).ok_or_else(WriteError::memory)?;
            let arrows = draft.arrows.iter().map(|arrow| (id(Some(*arrow)), "arrow"));
            let bound = draft.label.iter().map(|label| (id(Some(*label)), "text")).chain(arrows);
            written.push(json::Written {
                id: known.id.clone(),
                seed: known.seed,
                nonce: known.nonce,
                index: order::key(at).ok_or_else(|| WriteError::complex("it has too many elements".to_owned()))?,
                groups: draft.groups.iter().filter_map(|group| named.groups.get(group.0).cloned()).collect(),
                bound: bound.filter_map(|(id, kind)| Some((id?, kind))).collect(),
                container: id(draft.container),
                ends: draft.ends.map(id),
                autosize: draft.autosize,
                closed: draft.closed,
                crop: draft.crop,
            });
        }
        let elements = drafts.into_iter().map(|draft| draft.element).zip(written).collect();
        Ok(Scene { elements, files, now, most: limits.max_file_bytes.min(64 << 20), limits: limits.clone() })
    }
}

/// The number of the family that a text of the face `face` is written in, and whether it is the face's own.
fn family_of(face: &str) -> (&'static tables::Family, bool) {
    let called = |name: &str| tables::FAMILIES.iter().find(|family| family.name.eq_ignore_ascii_case(name.trim()));
    match called(face) {
        Some(family) => (family, true),
        None => (tables::OTHERWISE_FAMILY, false),
    }
}

/// The name of the family a text of the face `face` is written in: the face's own, or the one in its place.
pub fn family_name(face: &str) -> &'static str {
    family_of(face).0.name
}

/// Whether a scene has a family for the face `face`.
pub fn has_family(face: &str) -> bool {
    family_of(face).1
}

/// What draws the line end `end` of a drawing (`BeginArrow`, `EndArrow`), `None` for none, and whether that is only the nearest kind.
pub fn arrowhead(end: f64) -> (Option<&'static str>, bool) {
    tables::head_for(end)
}

/// A count with commas between its thousands, as a person reads it.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/scenejson/src/write/tests.rs"]
mod tests;
