//! The Snap & Glue settings of a document, and where they are kept (`docs/commands/page.md`, "The settings").
//!
//! Each option the format documents is **the file's own**: a flag of `SnapSettings`, `GlueSettings` or `SnapExtensions`, or the boolean
//! `DynamicGridEnabled` (the flags are [`OPTIONS`]'s), and the isometric angles are its `SnapAngles` ([`Angles`]). A
//! change sets or clears its own flag and keeps every other bit as read; a word that is text is left alone and the change is refused; the
//! windows part's copies are never read or written. The Snap and Glue switches and the six strengths ([`Strength`])
//! are DiaCraft's own data, in its part (`PART_CHILD`). A default is the
//! documented one where a page gives one, else the flag most sample files set, a count flag by flag and not any one file's values:
//! [`blank_drawing`]'s words are `SnapSettings` 65847, `GlueSettings` 9, `SnapExtensions` 34 and `DynamicGridEnabled` 1.

mod strength;

pub use strength::Strength;

use std::sync::Arc;

use diacraft_doc::{Document, SnapWords};

use super::angles::Angles;

macro_rules! options {
    ($($field:ident = $name:literal, $home:expr, $flag:literal, $default:literal, $doc:literal;)*) => {
        /// The options of Snap & Glue the document holds, each a boolean, the six snap strengths in screen pixels ([`Strength`]) and the isometric angles ([`Angles`]).
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct SnapSettings {
            $(#[doc = $doc] pub $field: bool,)*
            /// How far each kind of target pulls, in screen pixels. DiaCraft's part.
            pub strength: Strength,
            /// The isometric angles (`SnapAngles`), which `ext_isometric` draws its lines at.
            pub angles: Angles,
        }

        /// Every option, in the order of the struct.
        pub const OPTIONS: &[OptionDef] = &[$(OptionDef { name: $name, home: $home, flag: $flag, default: $default },)*];

        const GETTERS: &[fn(&SnapSettings) -> bool] = &[$(|s| s.$field,)*];
        const SETTERS: &[fn(&mut SnapSettings, bool)] = &[$(|s, on| s.$field = on,)*];

        impl Default for SnapSettings {
            fn default() -> Self {
                SnapSettings { $($field: $default,)* strength: Strength::default(), angles: Angles::default() }
            }
        }

        impl SnapSettings {
            /// Every option off (the strengths are the defaults).
            pub fn none() -> SnapSettings {
                SnapSettings { $($field: false,)* strength: Strength::default(), angles: Angles::default() }
            }

            /// Every option on (the strengths are the defaults).
            pub fn all() -> SnapSettings {
                SnapSettings { $($field: true,)* strength: Strength::default(), angles: Angles::default() }
            }
        }
    };
}

options! {
    snap = "snap", Home::Part, 0, true, "The Snap switch (`SnapToggle`): off, nothing pulls a shape while it is drawn or moved. DiaCraft's part.";
    glue = "glue", Home::Part, 0, true, "The Glue switch (`GlueToggle`): off, a connector's end glues to nothing. DiaCraft's part.";
    ruler = "ruler", Home::Word(Word::Snap), 1, true, "Snap to the ruler's subdivisions: flag 1 of `SnapSettings`.";
    grid = "grid", Home::Word(Word::Snap), 2, true, "Snap to the grid: flag 2 of `SnapSettings`.";
    guides = "guides", Home::Word(Word::Snap), 4, true, "Snap to guides: flag 4 of `SnapSettings`.";
    snap_handles = "snap_handles", Home::Word(Word::Snap), 8, false, "Snap a shape to the handles of other shapes: flag 8 of `SnapSettings`.";
    snap_vertices = "snap_vertices", Home::Word(Word::Snap), 16, true, "Snap a shape to the vertices of other shapes: flag 16 of `SnapSettings`.";
    snap_connection_points = "snap_connection_points", Home::Word(Word::Snap), 32, true, "Snap a shape to the connection points of other shapes: flag 32 of `SnapSettings`.";
    snap_geometry = "snap_geometry", Home::Word(Word::Snap), 256, true, "Snap a shape to the outlines of other shapes, as drawn: flag 256 of `SnapSettings`.";
    alignment_box = "alignment_box", Home::Word(Word::Snap), 512, false, "Snap to the alignment boxes of other shapes (their edges and middles): flag 512 of `SnapSettings`.";
    snap_extensions = "snap_extensions", Home::Word(Word::Snap), 1024, false, "Snap to shape extensions: flag 1024 of `SnapSettings`. The options `ext_*` say which (`extend.rs`).";
    intersections = "intersections", Home::Word(Word::Snap), 65536, true, "Snap to the intersections of shape geometry: flag 65536 of `SnapSettings`.";
    glue_guides = "glue_guides", Home::Word(Word::Glue), 1, true, "Glue to guides: flag 1 of `GlueSettings`.";
    glue_handles = "glue_handles", Home::Word(Word::Glue), 2, false, "Glue a connector's end to shape handles: flag 2 of `GlueSettings`.";
    glue_vertices = "glue_vertices", Home::Word(Word::Glue), 4, false, "Glue a connector's end to shape vertices: flag 4 of `GlueSettings`.";
    glue_connection_points = "glue_connection_points", Home::Word(Word::Glue), 8, true, "Glue a connector's end to connection points: flag 8 of `GlueSettings`.";
    glue_geometry = "glue_geometry", Home::Word(Word::Glue), 32, false, "Glue a connector's end to a point on a shape's outline: flag 32 of `GlueSettings`.";
    ext_alignment_box = "ext_alignment_box", Home::Word(Word::Extensions), 1, false, "Extension line: alignment box extension. Flag 1 of `SnapExtensions`.";
    ext_centre_axes = "ext_centre_axes", Home::Word(Word::Extensions), 2, true, "Extension line: centre axes. Flag 2 of `SnapExtensions`.";
    ext_tangents = "ext_tangents", Home::Word(Word::Extensions), 4, false, "Extension line: tangents inside curves. Flag 4 of `SnapExtensions`.";
    ext_segment_ends = "ext_segment_ends", Home::Word(Word::Extensions), 8, false, "Extension line: segment end points. Flag 8 of `SnapExtensions`.";
    ext_segment_midpoints = "ext_segment_midpoints", Home::Word(Word::Extensions), 16, false, "Extension line: segment midpoints. Flag 16 of `SnapExtensions`.";
    ext_linear = "ext_linear", Home::Word(Word::Extensions), 32, true, "Extension line: linear extension. Flag 32 of `SnapExtensions`.";
    ext_curved = "ext_curved", Home::Word(Word::Extensions), 64, false, "Extension line: curved extension. Flag 64 of `SnapExtensions`.";
    ext_perpendicular_end = "ext_perpendicular_end", Home::Word(Word::Extensions), 128, false, "Extension line: perpendicular at an end point. Flag 128 of `SnapExtensions`.";
    ext_perpendicular_mid = "ext_perpendicular_mid", Home::Word(Word::Extensions), 256, false, "Extension line: perpendicular at a midpoint. Flag 256 of `SnapExtensions`.";
    ext_horizontal_end = "ext_horizontal_end", Home::Word(Word::Extensions), 512, false, "Extension line: horizontal line at an end point. Flag 512 of `SnapExtensions`.";
    ext_vertical_end = "ext_vertical_end", Home::Word(Word::Extensions), 1024, false, "Extension line: vertical line at an end point. Flag 1024 of `SnapExtensions`.";
    ext_ellipse_centres = "ext_ellipse_centres", Home::Word(Word::Extensions), 2048, false, "Extension line: ellipse centre points. Flag 2048 of `SnapExtensions`.";
    ext_isometric = "ext_isometric", Home::Word(Word::Extensions), 4096, false, "Extension line: isometric angle lines. Flag 4096 of `SnapExtensions`.";
    dynamic_grid = "dynamic_grid", Home::Word(Word::Dynamic), 1, true, "The dynamic grid: `DynamicGridEnabled`, a boolean.";
}

/// The most characters of a word that are read: a longer one is not a number a flag mask is.
const MAX_WORD_CHARS: usize = 32;

/// The child of DiaCraft's data that holds the switches, and the snap strengths (`Document::diacraft`). **The switches**
/// are ours until a page says otherwise: R55 reads the flag 32768 of both words as "snapping off" and "glue off", but no page says the dialog's own
/// Snap and Glue boxes (`Document.SnapEnabled` and `GlueEnabled`) are stored as that flag, which is kept as read and neither read as the switch nor
/// set or cleared. **The strengths**: `DocumentSettings` has no element for them (lists the children) and the
/// Learn pages put the values on the application's settings object, so no file format says where a drawing keeps them; they are the
/// document's settings, saved with the drawing as DiaCraft's own data, in a VSDX file's DiaCraft solution part and in the model's own data of a
/// `.diacraft` or `.odg` file, where the switches go. A file that has none reads the defaults.
pub(crate) const PART_CHILD: &str = "snap";

/// The most screen pixels a kind of target may pull from: the number box of the Advanced tab's range is 0 to 999.
pub const STRENGTH_MAX: u16 = 999;

/// The six snap strengths, in the order of the Advanced tab's sliders: Rulers, Grid, Guides, Points, Geometry and Extensions.
pub const STRENGTHS: [StrengthDef; 6] = [
    StrengthDef { name: "strength_ruler", label: "Rulers", pulls: "the ruler's subdivisions", default: 4 },
    StrengthDef { name: "strength_grid", label: "Grid", pulls: "the grid's lines", default: 5 },
    StrengthDef { name: "strength_guides", label: "Guides", pulls: "guides", default: 10 },
    StrengthDef { name: "strength_points", label: "Points", pulls: "connection points, vertices and handles", default: 10 },
    StrengthDef { name: "strength_geometry", label: "Geometry", pulls: "the outlines of shapes and where they cross", default: 8 },
    StrengthDef {
        name: "strength_extensions",
        label: "Extensions",
        pulls: "the dynamic grid's alignment lines, margins, spacings and sizes, and shape extension lines",
        default: 13,
    },
];

/// One snap strength: its name (the key of `snap.set` and `snap.settings`, and the attribute of DiaCraft's part), the dialog's label, what it pulls, and its default.
#[derive(Clone, Copy, Debug)]
pub struct StrengthDef {
    pub name: &'static str,
    /// The label of the slider on the Advanced tab.
    pub label: &'static str,
    /// What the slider governs, in words.
    pub pulls: &'static str,
    /// The default, in screen pixels.
    pub default: u16,
}

/// One of the four words of `DocumentSettings` that hold options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// `SnapSettings`.
    Snap,
    /// `GlueSettings`.
    Glue,
    /// `SnapExtensions`.
    Extensions,
    /// `DynamicGridEnabled`, a boolean.
    Dynamic,
}

/// Where an option is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// DiaCraft's own part: the switches.
    Part,
    /// A flag of this word (the whole word for `DynamicGridEnabled`).
    Word(Word),
}

/// An option: its name (the key of `snap.set` and `snap.settings`), where it is kept, its flag, and its default.
#[derive(Clone, Copy, Debug)]
pub struct OptionDef {
    pub name: &'static str,
    pub home: Home,
    /// The flag of the option in its word; 0 for a switch, and unused for the boolean word.
    pub flag: i64,
    pub default: bool,
}

/// What a word holds, as far as a setting can read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// The word is not there, or is empty.
    Absent,
    /// A whole number of any size an `i64` holds (a negative one, or one past 32 bits, keeps every bit it holds).
    Number(i64),
    /// `true`, `false`, `1` or `0`: the literals of an `xsd:boolean`.
    Boolean(bool),
    /// Text that is none of those, or too long: kept as read, and never changed.
    Unreadable,
}

/// What a word becomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WordChange {
    /// It already says it.
    Same,
    /// This text, with every other bit as it was.
    Write(Arc<str>),
    /// The word is text that is not a whole number (or a boolean), and is not written over.
    Refuse,
}

impl Word {
    /// The four, in the order files write them.
    pub const ALL: [Word; 4] = [Word::Glue, Word::Snap, Word::Extensions, Word::Dynamic];

    /// The element's name.
    pub fn element(self) -> &'static str {
        match self {
            Word::Snap => "SnapSettings",
            Word::Glue => "GlueSettings",
            Word::Extensions => "SnapExtensions",
            Word::Dynamic => "DynamicGridEnabled",
        }
    }

    fn text(self, words: &SnapWords) -> Option<&str> {
        match self {
            Word::Snap => words.snap.as_deref(),
            Word::Glue => words.glue.as_deref(),
            Word::Extensions => words.extensions.as_deref(),
            Word::Dynamic => words.dynamic_grid.as_deref(),
        }
    }

    fn put(self, words: &mut SnapWords, text: String) {
        let text = Some(Arc::<str>::from(text));
        match self {
            Word::Snap => words.snap = text,
            Word::Glue => words.glue = text,
            Word::Extensions => words.extensions = text,
            Word::Dynamic => words.dynamic_grid = text,
        }
    }
}

impl Word {
    fn held(self, words: &SnapWords) -> Held {
        let Some(text) = self.text(words).map(str::trim).filter(|t| !t.is_empty()) else { return Held::Absent };
        if text.chars().count() > MAX_WORD_CHARS {
            return Held::Unreadable;
        }
        if self == Word::Dynamic {
            return match text {
                "true" | "1" => Held::Boolean(true),
                "false" | "0" => Held::Boolean(false),
                _ => Held::Unreadable,
            };
        }
        text.parse::<i64>().map_or(Held::Unreadable, Held::Number)
    }
}

impl SnapSettings {
    /// The index of the option called `name`.
    pub fn index_of(name: &str) -> Option<usize> {
        OPTIONS.iter().position(|o| o.name == name)
    }

    /// The option at `index` of [`OPTIONS`]; off for an index that is none.
    pub fn get(&self, index: usize) -> bool {
        GETTERS.get(index).is_some_and(|get| get(self))
    }

    /// Sets the option at `index` of [`OPTIONS`].
    pub fn put(&mut self, index: usize, on: bool) {
        if let Some(set) = SETTERS.get(index) {
            set(self, on);
        }
    }

    /// The settings a document holds: the defaults, then what DiaCraft's part holds (the switches and the strengths), then the options of every word the document
    /// holds as a number (or boolean).
    pub fn of(doc: &Document) -> SnapSettings {
        let mut settings = SnapSettings::default();
        if let Some(child) = doc.diacraft_child(PART_CHILD) {
            for (name, value) in child.attrs.iter() {
                let switch = SnapSettings::index_of(name).filter(|i| OPTIONS.get(*i).is_some_and(|o| o.home == Home::Part));
                if let (Some(index), Some(on)) = (switch, part_value(value)) {
                    settings.put(index, on);
                } else if let (Some(index), Some(pixels)) = (Strength::index_of(name), strength_pixels(value)) {
                    settings.strength.put(index, pixels);
                }
            }
        }
        settings.read_words(&doc.snap_words());
        settings
    }

    fn read_words(&mut self, words: &SnapWords) {
        self.angles = Angles::of_words(&words.angles);
        for word in Word::ALL {
            let held = word.held(words);
            for (index, option) in OPTIONS.iter().enumerate() {
                if option.home != Home::Word(word) {
                    continue;
                }
                match held {
                    Held::Number(n) => self.put(index, n & option.flag != 0),
                    Held::Boolean(b) => self.put(index, b),
                    Held::Absent | Held::Unreadable => {}
                }
            }
        }
    }

    /// The word `word` as these settings put it, starting from `base` (the bits the file holds, or 0 for a word made new): each of its options' flags is set
    /// or cleared and every other bit is `base`'s.
    fn fold(&self, word: Word, base: i64) -> i64 {
        let mut value = base;
        for (index, option) in OPTIONS.iter().enumerate() {
            if option.home == Home::Word(word) {
                value = if self.get(index) { value | option.flag } else { value & !option.flag };
            }
        }
        value
    }

    /// What the word `word` becomes for these settings, for a document whose words are `now`.
    fn word_change(&self, word: Word, now: &SnapWords) -> WordChange {
        match (word, word.held(now)) {
            (_, Held::Unreadable) => WordChange::Refuse,
            (Word::Dynamic, Held::Boolean(b)) if b == self.dynamic_grid => WordChange::Same,
            (Word::Dynamic, _) => WordChange::Write(Arc::from(if self.dynamic_grid { "1" } else { "0" })),
            (_, Held::Number(n)) => {
                let value = self.fold(word, n);
                if value == n { WordChange::Same } else { WordChange::Write(Arc::from(value.to_string())) }
            }
            (_, Held::Absent | Held::Boolean(_)) => WordChange::Write(Arc::from(self.fold(word, 0).to_string())),
        }
    }

    /// The four words for a drawing that has none: every flag these settings give, in the form a file saved by the reference app writes it.
    pub fn words(&self) -> SnapWords {
        let mut words = SnapWords::default();
        for word in Word::ALL {
            let text = if word == Word::Dynamic { (if self.dynamic_grid { "1" } else { "0" }).to_owned() } else { self.fold(word, 0).to_string() };
            word.put(&mut words, text);
        }
        words.angles = self.angles.words();
        words
    }

    /// The attributes DiaCraft's part should hold for these settings: the two switches (1 or 0) when either is off, and the strengths that are not
    /// the defaults (`strength_ruler` to `strength_extensions`). None when there is nothing to hold. Any other attribute of the child is not
    /// read (an option of a word among them: nothing is owed to an older DiaCraft before 1.0.0), nor is a strength that is not a whole number from 0
    /// to 999 (the default stands), and the next change of any option writes the child again without them.
    fn part_attrs(&self) -> Vec<(&'static str, String)> {
        let value = |on: bool| (if on { "1" } else { "0" }).to_owned();
        let mut attrs = Vec::new();
        if !(self.snap && self.glue) {
            attrs.push(("snap", value(self.snap)));
            attrs.push(("glue", value(self.glue)));
        }
        // The snap strengths that are not the defaults, in the order of the Advanced tab.
        for (i, def) in STRENGTHS.iter().enumerate() {
            let pixels = self.strength.get(i);
            if pixels != def.default {
                attrs.push((def.name, pixels.to_string()));
            }
        }
        attrs
    }

    /// Makes the document hold these settings. **Each word whose options changed is changed in its flags and its flags alone**; a word no option of which changed
    /// is not touched, even when it is not there. The switches go into DiaCraft's part (or out of it when both are on), and the part's child is written again
    /// with those two attributes (and the strengths that are not the defaults) only when it differs from them. → `false`, and nothing written, for a word that
    /// is text and not a number (or a boolean) when one of its options changes, for new angles where the file's list holds something else than angles, and for a document with data of another version in its part when a switch changes.
    pub fn apply(&self, doc: &mut Document) -> bool {
        let was = SnapSettings::of(doc);
        if was == *self {
            return true;
        }
        let now = doc.snap_words();
        let wanted = self.part_attrs();
        let held: Vec<(String, String)> =
            doc.diacraft_child(PART_CHILD).map(|c| c.attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()).unwrap_or_default();
        let clean = held.len() == wanted.len() && held.iter().zip(&wanted).all(|((k, v), (wk, wv))| k == wk && v == wv);
        let mut next = now.clone();
        for word in Word::ALL {
            let changed = OPTIONS.iter().enumerate().any(|(i, o)| o.home == Home::Word(word) && was.get(i) != self.get(i));
            if !changed {
                continue;
            }
            match self.word_change(word, &now) {
                WordChange::Same => {}
                WordChange::Write(text) => word.put(&mut next, text.to_string()),
                WordChange::Refuse => return false,
            }
        }
        if was.angles != self.angles {
            if !doc.takes_snap_angles() {
                return false;
            }
            next.angles = self.angles.words();
        }
        if !clean {
            let wrote = if wanted.is_empty() {
                doc.set_diacraft_child(PART_CHILD, None)
            } else {
                let attrs: Vec<(&str, &str)> = wanted.iter().map(|(k, v)| (*k, v.as_str())).collect();
                doc.set_diacraft_child(PART_CHILD, Some(attrs.as_slice()))
            };
            if !wrote {
                return false;
            }
        }
        if next != now {
            doc.set_snap_words(&next);
        }
        true
    }
}

/// The pixels a text says: a whole number of decimal digits, from 0 to [`STRENGTH_MAX`] (no sign, no blanks, no fraction). `None` for any other text.
pub fn strength_pixels(text: &str) -> Option<u16> {
    if text.is_empty() || text.len() > 3 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u16>().ok().filter(|n| *n <= STRENGTH_MAX)
}

/// The value of an attribute of the part: `1` or `0`.
fn part_value(text: &str) -> Option<bool> {
    match text {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// A new drawing: the blank document, with the four words of `DocumentSettings` a file saved by the reference app holds, at the defaults of [`SnapSettings`].
pub fn blank_drawing() -> Document {
    let mut doc = Document::new_blank();
    doc.set_snap_words(&SnapSettings::default().words());
    doc
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/settings/fixtures.rs"]
mod fixtures;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/settings/tests.rs"]
mod tests;
