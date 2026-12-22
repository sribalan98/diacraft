//! What a fingerprint is of: one tier-2 item, by the attribute that carries it (`fp-` and the key).

use super::names;
use diacraft_doc::SectionKey;

/// The prefix of the attribute that holds an item's fingerprint: `fp-` and the item's key.
pub(crate) const PREFIX: &str = "fp-";

const TEXT: &str = "text";

const FORMAT: &str = "format";

const VSDX: &str = "vsdx";

const FOREIGN: &str = "foreign";

const NAME: &str = "name";

const MASTER: &str = "master";

const CELL: &str = "c-";

/// What a fingerprint is of: one tier-2 item, by the attribute that carries it (`fp-` and the key).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    /// The shape's text (`text`, and the removal of `text`).
    Text,
    /// The formatting of the shape's text as its markup says it (`fp-format`): what [`format_fp`] makes of the runs' and paragraphs' rows. **It judges the same item
    /// as [`Key::Text`]**, the carried text, and is written beside it where the writer knows the formatting its markup says: an item with `fp-text` only (as a save into a file leaves a text it changed) is judged by the characters alone.
    Format,
    /// The shape's names (`name`, `name-u`, and their removals).
    Name,
    /// The shape's VSDX data that no ODF attribute says (`vsdx`): it sits beside the shape's identity, its name and its outline ([`vsdx_fp`]).
    Vsdx,
    /// The shape's foreign data beyond its picture (`foreign`): it sits beside the picture the markup shows ([`picture_fp`]).
    Foreign,
    /// The shape's links to a master (`master`, `master-shape`).
    Master,
    /// One section (`s-<name>[-<ix>]` and the removal of the section): the outline of the shape.
    Section(SectionKey),
    /// One cell (`c-<name>` and the removal of the cell).
    Cell(String),
}

impl Key {
    /// The attribute's local name: `fp-text`, `fp-name`, `fp-master`, `fp-s-Geometry-0`, `fp-c-EndArrow`.
    pub(crate) fn attr(&self) -> String {
        match self {
            Key::Text => format!("{PREFIX}{TEXT}"),
            Key::Format => format!("{PREFIX}{FORMAT}"),
            Key::Vsdx => format!("{PREFIX}{VSDX}"),
            Key::Foreign => format!("{PREFIX}{FOREIGN}"),
            Key::Name => format!("{PREFIX}{NAME}"),
            Key::Master => format!("{PREFIX}{MASTER}"),
            Key::Section(key) => format!("{PREFIX}{}", names::section_attr(key)),
            Key::Cell(name) => format!("{PREFIX}{CELL}{}", names::escape(name)),
        }
    }

    /// The key an attribute's local name stands for, or `None` for a name that is no key of this build's (a newer build's, kept as it is).
    pub(crate) fn parse(local: &str) -> Option<Key> {
        let rest = local.strip_prefix(PREFIX)?;
        match rest {
            TEXT => Some(Key::Text),
            FORMAT => Some(Key::Format),
            VSDX => Some(Key::Vsdx),
            FOREIGN => Some(Key::Foreign),
            NAME => Some(Key::Name),
            MASTER => Some(Key::Master),
            _ => {
                if let Some(name) = rest.strip_prefix(CELL) {
                    return names::unescape(name).filter(|n| !n.is_empty()).map(Key::Cell);
                }
                names::section_of_attr(rest).map(Key::Section)
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/key/tests.rs"]
mod tests;
