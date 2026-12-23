//! One item of a data graphic.

use super::super::settings;
use super::{ColoringMethod, ItemType, Operator, Position, Rule};

/// The rules an Icon Set item holds: exactly five.
pub const RULES: usize = 5;

/// One item of a data graphic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemType,
    /// A Shape Data field by its label in braces (`{Cost}`), or a ShapeSheet expression.
    pub field: String,
    /// The style's name. Empty for Color by Value.
    pub style: String,
    /// The settings of the style, by name, in the order they are listed.
    pub details: Vec<(String, String)>,
    /// The five rules of an icon set; empty for the other types.
    pub rules: Vec<Rule>,
    /// How Color by Value picks a colour.
    pub coloring: ColoringMethod,
    /// The rows of Color assignments; empty for the other types.
    pub assignments: Vec<Assignment>,
    /// The rows of the coloring method the item does not use, kept with it: a range item's unique-value rows or a unique-value item's ranges, as the second table of the
    /// reference's text. Empty for the other types.
    pub other_assignments: Vec<Assignment>,
    /// Whether the item takes the definition's default position and not its own.
    pub use_default_position: bool,
    /// The item's own position, used when [`Item::use_default_position`] is off. Color by Value has none.
    pub position: Position,
    /// Text the application does not use.
    pub tag: String,
    /// The item's number in its definition (`visDGItemID`), 1 and up; 0 for an item that is in no definition yet. [`put`](crate::draw::data_graphic::definition::put) gives it.
    pub number: u32,
}

/// What a colour assignment is for: a value, or the values from a bottom to a top. A range whose bottom is above its top is kept as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Matches {
    Value(String),
    Range { from: String, to: String },
}

/// One row of Color assignments. A colour is `#rrggbb`, a colour of the theme (`theme:accent2`, `theme:accent2:40`) or, as a file of the reference app holds one of Color by Value's,
/// the THEME of an RGB colour (`Theme(RGB(191, 64, 64))`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub matches: Matches,
    /// The fill; **empty is no colour**: a range row as offered, which the shape works out from the drawing's theme by the row's place, or a unique-value row read from a file
    /// with the fill `u`, which colours nothing.
    pub fill: String,
    /// `None` is Use Default: the shape's own text colour.
    pub text_color: Option<String>,
}

impl Item {
    /// A new item of `kind` on `field`: the type's default style and details, for an icon set the rules that style starts with, and the default position.
    pub fn new(kind: ItemType, field: &str) -> Item {
        let style = kind.default_style().to_owned();
        let details = default_details(kind, &style).into_iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
        let rules = if kind == ItemType::IconSet { initial_rules(&style) } else { Vec::new() };
        Item {
            kind,
            field: field.to_owned(),
            style,
            details,
            rules,
            coloring: ColoringMethod::Unique,
            assignments: Vec::new(),
            other_assignments: Vec::new(),
            use_default_position: true,
            position: Position::default(),
            tag: String::new(),
            number: 0,
        }
    }

    /// Whether the two items say the same, whatever their numbers. The own position of an item that uses the default says nothing.
    pub fn same_content(&self, other: &Item) -> bool {
        let said =
            |item: &Item| Item { number: 0, position: if item.use_default_position { Position::default() } else { item.position }, ..item.clone() };
        said(self) == said(other)
    }

    /// The type number of the item: a Text item with a Heading style is a Heading, 6.
    pub fn type_number(&self) -> u8 {
        match self.kind {
            ItemType::IconSet => 2,
            ItemType::Text if self.style.starts_with("Heading ") => 6,
            ItemType::Text => 3,
            ItemType::DataBar => 4,
            ItemType::ColorByValue => 5,
        }
    }

    /// Where the item goes in a definition whose default position is `default`.
    pub fn place(&self, default: Position) -> Position {
        if self.use_default_position { default } else { self.position }
    }

    /// An item whose own position equals the default takes the default, and the position of an item that uses it is the default.
    pub(super) fn follow_default(&mut self, default: Position) {
        if self.kind == ItemType::ColorByValue || self.position == default {
            self.use_default_position = true;
        }
        if self.use_default_position {
            self.position = default;
        }
    }
}

/// The details a style starts with, in the order they are saved. A style whose details are not known yet starts with none.
pub fn default_details(kind: ItemType, style: &str) -> Vec<(&'static str, &'static str)> {
    settings::table(kind, style).iter().map(|d| (d.caption, d.default)).collect()
}

/// How many of its five rules the icon set `style` uses and shows, as many as the reference shows for it, as a measurement of 2026-12-11 read all eighteen sets: Icon set 1 three,
/// Icon set 2 and 4 two, Lights four, and every other set five.
pub fn rule_rows(style: &str) -> usize {
    match style {
        "Icon set 1" => 3,
        "Icon set 2" | "Icon set 4" => 2,
        "Lights" => 4,
        _ => RULES,
    }
}

/// The five rules a new item of the icon set `style` has: each rule the set uses is `equals` with no value, as the same measurement read them, and a rule past those is not used.
pub fn initial_rules(style: &str) -> Vec<Rule> {
    let rows = rule_rows(style);
    (0..RULES).map(|n| Rule { operator: if n < rows { Operator::Equals } else { Operator::NotUsed }, first: None, second: None }).collect()
}
