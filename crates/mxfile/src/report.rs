//! What the reader says beside the drawing: the form of the file, how many pages it held, each warning class with a
//! count and up to [`MAX_CASES`](crate::limits::MAX_CASES) named cases, the connectors the engine is to route, and the work the read did, counted in the units each loop walks.
//!
//! **Every loop charges the read's work before it runs**: [`Reading::charge`] adds the units to a [`ReadWork`] and to one budget, [`Limits::max_read_work`](crate::limits::Limits::max_read_work), and
//! refuses in words, as `drawio_too_complex`, the charge that would pass it. A unit is what the loop walks (a byte, a character, an event, a page), not a stand-in such as a
//! call, and the counts are always on, so that a test holds a read to a count and not to a time, and a refusal says what it cost as a read does.

mod cap;
mod form;
mod read_work;
mod reading;

pub use form::Form;
pub use read_work::ReadWork;
pub use reading::{Reading, Unit};

pub(crate) use cap::Cap;
use std::collections::BTreeMap;

use crate::error::shown;

/// The classes of warning the model's mapping notes (M-WARN); each task that maps a construct adds its own here. The classes of the file and the
/// cells are in `decode::warn` and `cells::warn`, the style's in `style::warn` and the labels' in `html::warn`.
pub mod warn {
    /// A shape of one of draw.io's libraries that the reader marks to be drawn as one of DiaCraft's masters: the engine's step after the read makes it the master's instance (S-R50), and
    /// counts it back as a stand-in when it cannot (S-R56). The 20 most frequent keys with their counts (S-R54).
    pub const LIBRARY_SHAPE_DRAWN: &str = "drawio_library_shape_drawn";
    /// A shape that is drawn as a rectangle because the model has no outline for its name, the 20 most frequent names with their counts (S-R13).
    pub const SHAPE_APPROXIMATED: &str = "drawio_shape_approximated";
    /// A swimlane whose body had a colour of its own, which is lost unless it is the header's.
    pub const SWIMLANE_FILL_DROPPED: &str = "drawio_swimlane_fill_dropped";
    /// A cell that turns on an effect the model draws plain: `glass`, `sketch`, `comic` or `rough`, counted once for each it turns on.
    pub const EFFECT_DROPPED: &str = "drawio_effect_dropped";
    /// A shape drawn from an inline stencil that sets colours, line styles, text, pictures or other shapes of its own inside, which are lost (M-STENCIL).
    pub const STENCIL_STYLE_DROPPED: &str = "drawio_stencil_style_dropped";
    /// A shape drawn from an inline stencil whose filled figures lie partly over one another, which leaves the area they share unfilled (M-STENCIL).
    pub const STENCIL_OVERLAP: &str = "drawio_stencil_overlap";
    /// A shape whose inline stencil is past the budget of its XML or of the model, drawn as a rectangle (S-R16).
    pub const STENCIL_TOO_LARGE: &str = "drawio_stencil_too_large";
    /// A collapsed container, opened expanded.
    pub const CONTAINER_EXPANDED: &str = "drawio_container_expanded";
    /// A mark at the end of a connector that the model draws as something near (a filled diamond, a dash, a cross and the rest), counted for each end that shows one.
    pub const ARROW_APPROXIMATED: &str = "drawio_arrow_approximated";
    /// A connector end that names no shape (a cell that is none, one the page does not have, a connector, or nothing): free at its point, or at a place a guess gives it.
    pub const END_UNRESOLVED: &str = "drawio_end_unresolved";
    /// A connector with `jumpStyle`: the line jump is lost (Q-M7).
    pub const JUMP_DROPPED: &str = "drawio_jump_dropped";
    /// A label of a connector placed at its anchor as plain values, since the page already has as many tied to a connector as it holds.
    pub const LABEL_NOT_TIED: &str = "drawio_label_not_tied";
    /// A fixed end of a connector on a shape that holds as many connection points as a section holds rows, glued to the whole shape instead.
    pub const TOO_MANY_CONNECTIONS: &str = "drawio_too_many_connections";
    /// A picture named by an address that is not a data address: it is not fetched, and the shape is a placeholder.
    pub const PICTURE_NOT_EMBEDDED: &str = "drawio_picture_not_embedded";
    /// A data picture past the cap of one, of all the pictures of the file, or of the pixels a picture may have: a placeholder (S-R37).
    pub const PICTURE_TOO_LARGE: &str = "drawio_picture_too_large";
    /// A data picture of no kind DiaCraft keeps, or that does not decode, or whose first bytes are not its type's: a placeholder (S-R37).
    pub const PICTURE_UNREADABLE: &str = "drawio_picture_unreadable";
    /// A page's colour that is not kept: the page has a background page of its own, or no page can be added for it.
    pub const PAGE_COLOUR_DROPPED: &str = "drawio_page_colour_dropped";
    /// A page's background that is a picture, not a page: nothing is fetched and it is lost.
    pub const PAGE_PICTURE_DROPPED: &str = "drawio_page_picture_dropped";
    /// A background page link that names no page of the file, the page itself, or a chain that loops: no background page.
    pub const BACKGROUND_LINK_DROPPED: &str = "drawio_background_link_dropped";
}

/// The longest a case of a warning is, in characters, escaped and cut.
pub const CASE_CHARS: usize = 120;

/// The longest a page's name is in a sentence or a case, in characters.
pub const NAME_CHARS: usize = 64;

/// A warning class as the report holds it: how many times it happened, and the first named cases.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Noted {
    /// Every time it happened, past the cases kept.
    pub count: u64,
    /// The first cases, at most `max_cases`, each escaped and cut ([`shown`]).
    pub cases: Vec<String>,
    /// For a class that tells its count by a part of the names it counts, the parts with the most, most first, each escaped and cut, with its count: the stand-ins by the library
    /// of their names (`mxgraph.cisco19`, S-R54). Empty for any other class.
    pub parts: Vec<(String, u64)>,
}

/// Where the own label of a connector sits along its route, in inches, so that the engine puts it back there after it routes the connector.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    /// The fraction of the route's length, 0 to 1.
    pub t: f64,
    /// The distance from the route, positive **to the left** of the direction of travel, as `POINTALONGPATH`'s own offset is (draw.io's `y` over 100: its positive `y` is the left of the way).
    pub d: f64,
    /// The offset added after, in inches.
    pub offset: (f64, f64),
}

/// A connector the engine is to route at import: a right-angle connector with no waypoints and both ends placed. Made by the connector pass, one for each such connector in the order of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct ToRoute {
    /// The page, by its position in the drawing (from 0, which is not the model's page `id`).
    pub page: u32,
    /// The connector's shape id on that page.
    pub id: u32,
    /// Where its own label sits, if it has one.
    pub label: Option<Anchor>,
}

/// A label cell of a connector whose own `rotation` is a turn: the engine tests it against the line of the connector the finished drawing shows, once, and lays
/// along it a label that is within 3 degrees. The reader has given it the turn as the file says, which a label further off keeps.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelTurn {
    /// The page, by its position in the drawing (from 0, which is not the model's page `id`).
    pub page: u32,
    /// The connector's shape id on that page.
    pub connector: u32,
    /// The shape of a label that is a text shape of its own, or `None` for the connector's text.
    pub label: Option<u32>,
    /// The cell's `rotation` as read: degrees clockwise on the page, no whole number of turns.
    pub rotation: f64,
    /// Where the label sits along the route.
    pub anchor: Anchor,
    /// Whether a label shape is tied to the route by formula (one past the page's tied labels is placed as values).
    pub tied: bool,
}

/// A connector with an end on another connector. The list is in the order the ends were placed: a connector ends only on connectors that are listed before it or on
/// ones that end on none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnConnector {
    /// The page, by its position in the drawing (from 0, which is not the model's page `id`).
    pub page: u32,
    /// The connector's shape id on that page.
    pub id: u32,
    /// The ids of the connectors its begin and its end are on.
    pub targets: [Option<u32>; 2],
}

/// What a read tells beside the drawing it makes.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// How the file stored its drawing.
    pub form: Form,
    /// How many pages the drawing has.
    pub pages: u32,
    /// Each warning class (M-WARN) with its count and cases.
    pub warnings: BTreeMap<&'static str, Noted>,
    /// The connectors the engine is to route.
    pub to_route: Vec<ToRoute>,
    /// The connectors that end on connectors, for the engine to route after those they end on.
    pub on_connectors: Vec<OnConnector>,
    /// The turned labels of connectors, for the engine to lay along their lines.
    pub label_turns: Vec<LabelTurn>,
    /// What the read cost.
    pub work: ReadWork,
    /// The bytes the model holds of what was read.
    pub model_bytes: u64,
    /// What each page of the drawing says of its units, one entry a page, in the drawing's page order.
    pub page_units: Vec<PageUnits>,
}

/// What the file says of one page's measurement units, for the engine, which decides them (`drawiofile::show_in`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PageUnits {
    /// The code of DiaCraft's units attribute, one of [`crate::file::PAGE_UNIT_CODES`]; `None` when the page has none or its value is no code.
    pub units: Option<&'static str>,
    /// The paper: `pageWidth` and `pageHeight` in px as the file gives them, when it gives both and both were read with no repair. A page the mapping adds (the colour page)
    /// has the entry of the first page that takes it as its background page.
    pub paper: Option<(f64, f64)>,
}

impl Report {
    fn new() -> Report {
        Report {
            form: Form::Plain,
            pages: 0,
            warnings: BTreeMap::new(),
            to_route: Vec::new(),
            on_connectors: Vec::new(),
            label_turns: Vec::new(),
            work: ReadWork::default(),
            model_bytes: 0,
            page_units: Vec::new(),
        }
    }
}

/// A case of a warning that names a page and a subject: `<page>: <subject>`, the page's name escaped and cut to [`NAME_CHARS`], the subject escaped and cut to what is left of
/// [`CASE_CHARS`], so that the whole is never longer than that. Nothing in it is ever longer than the text it names.
pub(crate) fn page_case(page: &str, subject: &str) -> String {
    let prefix = shown(page, NAME_CHARS);
    let room = CASE_CHARS.saturating_sub(prefix.chars().count() + 2);
    format!("{prefix}: {}", shown(subject, room))
}
