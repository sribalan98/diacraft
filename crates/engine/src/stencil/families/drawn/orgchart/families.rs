//! The twelve organization chart style families: DiaCraft's own designs as data, each built to its written recipe in `docs/design/decorative-sets/0.2.6/MANIFEST.md`
//! ("Org chart style families"). `draw/relayout/org_style.rs` makes the cells of a position from them.
//!
//! **Units.** A card is drawn on a nominal card of [`NOMINAL`] units; one unit of a card is the smaller of its width over the nominal width and its height over the nominal height (the user
//! cell `User.DiaCraftOrgUnit`), so a stripe of 4 units or a slot of 18 keeps its proportion when the card is resized. Reed Post's tall card has a nominal card of its own ([`TALL`]).
//! The specifications give no cells for a chart's style, so every rule here is ours (`docs/commands/diagrams.md`, "Org chart style families").

mod slot_kind;

pub(crate) use slot_kind::SlotKind;

use crate::draw::decor::Ink;

/// The nominal card of every family but a tall one: its width and height in units.
pub(crate) const NOMINAL: (f64, f64) = (84.0, 34.0);

/// The nominal card of a tall family: four wide to five high.
pub(crate) const TALL: (f64, f64) = (34.0, 42.5);

/// The most a family makes a card's name and title, in inches of paper: the recipe's "11 px live name/role text" at 96 px to the inch, 8.25 points. A card is never given larger words
/// for being larger than the nominal card.
pub(crate) const TEXT_MOST: f64 = 11.0 / 96.0;

/// The least a family fits the words down to where they do not stand whole in the card's text block, in inches of paper (5 points), and the steps between the two (a quarter point each).
pub(crate) const TEXT_LEAST: f64 = 5.0 / 72.0;
pub(crate) const TEXT_STEPS: u32 = 13;

const LEFT: At = At::units(0.0);
const WIDE: At = At::new(1.0, 0.0, 0.0);
const HIGH: At = At::new(0.0, 1.0, 0.0);
const MIDDLE: At = At::new(0.0, 0.5, 0.0);

/// The padding of a card's words, in units.
const PAD: f64 = 8.0;

pub(crate) static TIDE_LEDGER: Family = Family {
    id: "tide-ledger",
    name: "Tide Ledger",
    row: 1,
    column: 1,
    inks: &[Ink::Paper, Ink::Teal, Ink::Black, Ink::Rust, Ink::Mist, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Square,
    fill: CardFill::Banded(
        Bands::Down,
        &[stop(Ink::Teal, 0.0, 0.0), stop(Ink::Teal, 0.0, 4.0), stop(Ink::Paper, 0.0, 4.0), stop(Ink::Paper, 1.0, 0.0)],
    ),
    line: Some(Line { ink: Ink::Black, units: 2.0 }),
    outlined: true,
    slot: None,
    tick: None,
    words: Words { top_inset: 4.0, ..words(At::units(PAD), from_right(PAD), true, Ink::Black) },
    backing: None,
};

pub(crate) static SHELL_LOCKET: Family = Family {
    id: "shell-locket",
    name: "Shell Locket",
    row: 1,
    column: 2,
    inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Rounded(7.0),
    fill: CardFill::Solid(Ink::Paper),
    line: Some(Line { ink: Ink::Teal, units: 2.0 }),
    outlined: true,
    slot: Some(Slot { kind: SlotKind::Disk, filled: false, x: At::units(17.0), y: MIDDLE, half: 9.0, picture: 12.7 }),
    tick: None,
    words: words(At::units(32.0), from_right(PAD), false, Ink::Black),
    backing: None,
};

pub(crate) static REED_POST: Family = Family {
    id: "reed-post",
    name: "Reed Post",
    row: 1,
    column: 3,
    inks: &[Ink::Paper, Ink::Mist, Ink::Teal, Ink::Black, Ink::Rust, Ink::Ochre],
    tall: true,
    silhouette: Silhouette::Square,
    fill: CardFill::Banded(
        Bands::Across,
        &[stop(Ink::Teal, 0.0, 0.0), stop(Ink::Teal, 0.0, 3.0), stop(Ink::Mist, 0.0, 3.0), stop(Ink::Mist, 1.0, 0.0)],
    ),
    line: Some(Line { ink: Ink::Teal, units: 1.0 }),
    outlined: true,
    slot: None,
    tick: None,
    // The tall card is narrow: its words have the whole width inside the spine and the outline.
    words: words(At::units(4.0), from_right(1.0), false, Ink::Black),
    backing: None,
};

pub(crate) static FOLIO_STACK: Family = Family {
    id: "folio-stack",
    name: "Folio Stack",
    row: 1,
    column: 4,
    inks: &[Ink::Paper, Ink::Rust, Ink::Black, Ink::Mist, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Square,
    fill: CardFill::Solid(Ink::Paper),
    line: Some(Line { ink: Ink::Black, units: 1.5 }),
    outlined: true,
    slot: None,
    tick: None,
    words: words(At::units(PAD), from_right(PAD), true, Ink::Black),
    backing: Some(Backing { ink: Ink::Rust, x: 4.0, y: -4.0 }),
};

pub(crate) static HARBOR_CAPS: Family = Family {
    id: "harbor-caps",
    name: "Harbor Caps",
    row: 2,
    column: 1,
    inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Capsule,
    fill: CardFill::Solid(Ink::Teal),
    line: None,
    outlined: false,
    slot: None,
    tick: None,
    words: words(At::units(PAD), from_right(PAD), true, Ink::Paper),
    backing: None,
};

pub(crate) static PEBBLE_LEDGE: Family = Family {
    id: "pebble-ledge",
    name: "Pebble Ledge",
    row: 2,
    column: 2,
    inks: &[Ink::Paper, Ink::Black, Ink::Rust, Ink::Mist, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::RoundedTop(8.0),
    fill: CardFill::Banded(
        Bands::Down,
        &[stop(Ink::Paper, 0.0, 0.0), stop(Ink::Paper, 1.0, -3.0), stop(Ink::Black, 1.0, -3.0), stop(Ink::Black, 1.0, 0.0)],
    ),
    line: Some(Line { ink: Ink::Black, units: 1.0 }),
    outlined: true,
    slot: Some(Slot { kind: SlotKind::Square, filled: false, x: At::units(17.0), y: MIDDLE, half: 9.0, picture: 16.0 }),
    tick: None,
    words: Words { bottom: At::units(3.0), ..words(At::units(32.0), from_right(PAD), false, Ink::Black) },
    backing: None,
};

pub(crate) static KELP_CLIP: Family = Family {
    id: "kelp-clip",
    name: "Kelp Clip",
    row: 2,
    column: 3,
    inks: &[Ink::Paper, Ink::Mist, Ink::Teal, Ink::Black, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Chamfer(10.0),
    fill: CardFill::Solid(Ink::Mist),
    line: Some(Line { ink: Ink::Teal, units: 1.0 }),
    outlined: true,
    slot: None,
    tick: None,
    words: words(At::units(PAD), from_right(PAD), false, Ink::Black),
    backing: None,
};

pub(crate) static INK_LANTERN: Family = Family {
    id: "ink-lantern",
    name: "Ink Lantern",
    row: 2,
    column: 4,
    inks: &[Ink::Paper, Ink::Black, Ink::Mist, Ink::Teal, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Square,
    fill: CardFill::Solid(Ink::Black),
    line: Some(Line { ink: Ink::Teal, units: 3.0 }),
    outlined: false,
    slot: None,
    tick: Some(Tick { x: At::units(7.5), from: At::units(8.0), to: HIGH.minus(At::units(8.0)) }),
    words: words(At::units(12.0), from_right(12.0), true, Ink::Paper),
    backing: None,
};

pub(crate) static ESTUARY_PAIR: Family = Family {
    id: "estuary-pair",
    name: "Estuary Pair",
    row: 3,
    column: 1,
    inks: &[Ink::Paper, Ink::Teal, Ink::Black, Ink::Rust, Ink::Mist, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Square,
    fill: CardFill::Banded(
        Bands::Across,
        &[stop(Ink::Teal, 0.0, 0.0), stop(Ink::Teal, 0.25, 0.0), stop(Ink::Paper, 0.25, 0.0), stop(Ink::Paper, 1.0, 0.0)],
    ),
    line: Some(Line { ink: Ink::Paper, units: 9.0 }),
    outlined: false,
    slot: Some(Slot { kind: SlotKind::Disk, filled: true, x: At::new(0.125, 0.0, 0.0), y: MIDDLE, half: 9.0, picture: 14.0 }),
    tick: None,
    words: words(At::new(0.25, 0.0, PAD), from_right(PAD), false, Ink::Black),
    backing: None,
};

pub(crate) static WEATHERED_SAIL: Family = Family {
    id: "weathered-sail",
    name: "Weathered Sail",
    row: 3,
    column: 2,
    inks: &[Ink::Paper, Ink::Rust, Ink::Ochre, Ink::Black, Ink::Mist],
    tall: false,
    silhouette: Silhouette::Trapezoid(10.0),
    fill: CardFill::Solid(Ink::Paper),
    line: Some(Line { ink: Ink::Rust, units: 2.0 }),
    outlined: true,
    slot: None,
    tick: None,
    words: words(At::units(12.0), from_right(12.0), true, Ink::Black),
    backing: None,
};

pub(crate) static QUAY_BADGE: Family = Family {
    id: "quay-badge",
    name: "Quay Badge",
    row: 3,
    column: 3,
    inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Capsule,
    fill: CardFill::Solid(Ink::Paper),
    line: Some(Line { ink: Ink::Teal, units: 2.0 }),
    outlined: true,
    slot: Some(Slot { kind: SlotKind::Diamond, filled: false, x: At::units(17.0), y: MIDDLE, half: 9.0, picture: 9.0 }),
    tick: None,
    words: words(At::units(30.0), from_right(10.0), false, Ink::Black),
    backing: None,
};

pub(crate) static SALT_PILLAR: Family = Family {
    id: "salt-pillar",
    name: "Salt Pillar",
    row: 3,
    column: 4,
    inks: &[Ink::Paper, Ink::Black, Ink::Teal, Ink::Mist, Ink::Rust, Ink::Ochre],
    tall: false,
    silhouette: Silhouette::Square,
    fill: CardFill::Banded(
        Bands::Down,
        &[
            stop(Ink::Paper, 0.0, 0.0),
            stop(Ink::Paper, 1.0, -6.0),
            stop(Ink::Teal, 1.0, -6.0),
            stop(Ink::Teal, 1.0, -5.0),
            stop(Ink::Paper, 1.0, -5.0),
            stop(Ink::Paper, 1.0, -3.0),
            stop(Ink::Teal, 1.0, -3.0),
            stop(Ink::Teal, 1.0, -2.0),
            stop(Ink::Paper, 1.0, -2.0),
            stop(Ink::Paper, 1.0, 0.0),
        ],
    ),
    line: Some(Line { ink: Ink::Black, units: 1.0 }),
    outlined: true,
    // The slot stands in the middle of the room above the two rules.
    slot: Some(Slot { kind: SlotKind::Disk, filled: false, x: from_right(17.0), y: At::new(0.0, 0.5, 3.5), half: 9.0, picture: 12.7 }),
    tick: None,
    words: Words { bottom: At::units(7.0), ..words(At::units(PAD), from_right(30.0), false, Ink::Black) },
    backing: None,
};

/// The twelve families, in board order.
pub(crate) static FAMILIES: [&Family; 12] = [
    &TIDE_LEDGER,
    &SHELL_LOCKET,
    &REED_POST,
    &FOLIO_STACK,
    &HARBOR_CAPS,
    &PEBBLE_LEDGE,
    &KELP_CLIP,
    &INK_LANTERN,
    &ESTUARY_PAIR,
    &WEATHERED_SAIL,
    &QUAY_BADGE,
    &SALT_PILLAR,
];

/// A distance from the left edge or from the bottom edge of a card: shares of its width and its height, units, and shares of the radius of a capsule's ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub width: f64,
    pub height: f64,
    pub units: f64,
    pub round: f64,
}

/// The outline of a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Silhouette {
    /// Square corners.
    Square,
    /// All four corners rounded with a radius of this many units.
    Rounded(f64),
    /// The two upper corners rounded with a radius of this many units.
    RoundedTop(f64),
    /// A capsule: the ends are half circles of half the card's height.
    Capsule,
    /// The upper right corner cut off by this many units each way.
    Chamfer(f64),
    /// Narrower at the top: each upper corner this many units in.
    Trapezoid(f64),
}

/// The way the colour bands of a card run: across it from the left, or down it from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bands {
    Across,
    Down,
}

/// A colour stop of a banded fill, at a share of the card's extent along the bands plus a number of units. Two stops at one place make a hard edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stop {
    pub ink: Ink,
    pub share: f64,
    pub units: f64,
}

/// The inside of a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CardFill {
    Solid(Ink),
    Banded(Bands, &'static [Stop]),
}

/// The outline of the shape (the card's and the slot's and the tick's): one ink and one weight, as a shape has one of each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub ink: Ink,
    pub units: f64,
}

/// A portrait slot: where its middle stands, half its size, whether it is a filled disk (a ring of the shape's line as wide as the disk's radius) or an empty outline, and the side of the
/// square a picture is fitted in, its proportions kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub(crate) kind: SlotKind,
    pub filled: bool,
    pub x: At,
    pub y: At,
    pub half: f64,
    pub picture: f64,
}

/// A short upright stroke at a side of a card, from `from` up to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub x: At,
    pub from: At,
    pub to: At,
}

/// Where the words stand: from `left` to `right`, from `bottom` up to `top_inset` units below the top, left aligned or centred, in an ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Words {
    pub left: At,
    pub right: At,
    pub bottom: At,
    pub top_inset: f64,
    pub centred: bool,
    pub ink: Ink,
}

/// A sheet behind the card: its ink and its offset in units, right and down being positive and negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backing {
    pub ink: Ink,
    pub x: f64,
    pub y: f64,
}

/// One family.
#[derive(Debug, PartialEq)]
pub struct Family {
    /// The id the command takes.
    pub id: &'static str,
    pub name: &'static str,
    /// The cell of the board `families`, counted from 1 from the top left.
    pub row: u8,
    pub column: u8,
    /// The inks of the recipe, in the recipe's order.
    pub inks: &'static [Ink],
    /// Whether the card is made taller than wide.
    pub tall: bool,
    pub silhouette: Silhouette,
    pub(crate) fill: CardFill,
    /// The shape's line; `None` for no line at all.
    pub line: Option<Line>,
    /// Whether the card's own outline is drawn (the slot and the tick use the line whether it is or not).
    pub outlined: bool,
    pub slot: Option<Slot>,
    pub tick: Option<Tick>,
    pub words: Words,
    pub backing: Option<Backing>,
}

impl At {
    pub const fn new(width: f64, height: f64, units: f64) -> At {
        At { width, height, units, round: 0.0 }
    }

    pub const fn units(units: f64) -> At {
        At::new(0.0, 0.0, units)
    }

    /// A share of the radius of the card's round ends.
    pub const fn round(round: f64) -> At {
        At { width: 0.0, height: 0.0, units: 0.0, round }
    }

    pub const fn plus(self, other: At) -> At {
        At { width: self.width + other.width, height: self.height + other.height, units: self.units + other.units, round: self.round + other.round }
    }

    pub const fn minus(self, other: At) -> At {
        At { width: self.width - other.width, height: self.height - other.height, units: self.units - other.units, round: self.round - other.round }
    }
}

const fn stop(ink: Ink, share: f64, units: f64) -> Stop {
    Stop { ink, share, units }
}

const fn words(left: At, right: At, centred: bool, ink: Ink) -> Words {
    Words { left, right, bottom: LEFT, top_inset: 0.0, centred, ink }
}

const fn from_right(units: f64) -> At {
    WIDE.minus(At::units(units))
}

/// The family of the id `id`.
pub(crate) fn family(id: &str) -> Option<&'static Family> {
    FAMILIES.iter().copied().find(|f| f.id == id)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/orgchart/families/tests.rs"]
mod tests;
