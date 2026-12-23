//! What an item of a data graphic is.

use super::super::settings;

/// The 24 Text styles of the reference, and DiaCraft's Sail Tag.
const TEXT_STYLES: [&str; 25] = [
    "Bubble callout",
    "Circle callout",
    "Currency callout",
    "Date callout",
    "Dollar callout",
    "Email callout",
    "Euro callout",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Icon callout 1",
    "Icon callout 2",
    "Icon callout 3",
    "Icon callout 4",
    "Location callout",
    "Mobile callout",
    "Oval callout",
    "Phone callout",
    "Text callout",
    "Text callout 2",
    "Text callout 3",
    "Time callout",
    "Triangle callout",
    "Value label",
    "Sail Tag",
];

/// The 13 Data Bar styles of the reference, and DiaCraft's four that draw a number.
const BAR_STYLES: [&str; 17] = [
    "Data bar 1",
    "Data bar 2",
    "Data bar 3",
    "Data bar 4",
    "Multi-bar graph",
    "People rating",
    "Progress bar",
    "Progress circle",
    "Speedometer",
    "Stacked bar 1",
    "Stacked bar 2",
    "Star rating",
    "Thermometer",
    "Estuary Gauge",
    "Ink Reservoir",
    "Tidal Orbit",
    "Harbor Dial",
];

/// What an item of a data graphic is. A Heading is a Text item with one of the Heading styles, and its type number in a file is 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemType {
    Text,
    DataBar,
    IconSet,
    ColorByValue,
}

impl ItemType {
    /// The four types, in the order the dialog offers them.
    pub const ALL: [ItemType; 4] = [ItemType::Text, ItemType::DataBar, ItemType::IconSet, ItemType::ColorByValue];

    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            ItemType::Text => "text",
            ItemType::DataBar => "data_bar",
            ItemType::IconSet => "icon_set",
            ItemType::ColorByValue => "color_by_value",
        }
    }

    /// The caption of Displayed as.
    pub fn caption(self) -> &'static str {
        match self {
            ItemType::Text => "Text",
            ItemType::DataBar => "Data Bar",
            ItemType::IconSet => "Icon Set",
            ItemType::ColorByValue => "Color by Value",
        }
    }

    pub fn parse(word: &str) -> Option<ItemType> {
        ItemType::ALL.into_iter().find(|t| t.word() == word)
    }

    /// The styles of the type, in the order they are offered: the reference's names and after them DiaCraft's own. Color by Value has none.
    pub fn styles(self) -> &'static [&'static str] {
        match self {
            ItemType::Text => &TEXT_STYLES,
            ItemType::DataBar => &BAR_STYLES,
            ItemType::IconSet => &super::ICON_STYLES,
            ItemType::ColorByValue => &[],
        }
    }

    /// The style an item takes when none is named: Text callout and Progress bar, and the first icon set (ours: no default is documented). Empty for Color by Value.
    pub fn default_style(self) -> &'static str {
        match self {
            ItemType::Text => "Text callout",
            ItemType::DataBar => "Progress bar",
            ItemType::IconSet => "Boxes",
            ItemType::ColorByValue => "",
        }
    }
}

/// The choices of the setting called `name` of an item of `kind`; none for one that takes what is typed.
pub fn detail_choices(kind: ItemType, name: &str) -> &'static [&'static str] {
    settings::of_caption(kind, name).map_or(&[], |d| d.choices)
}
