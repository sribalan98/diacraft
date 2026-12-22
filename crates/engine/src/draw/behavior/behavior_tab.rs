//! The Behavior dialog's Behavior tab as cells: what a shape reads of its selection highlighting, resize behavior, connector splitting, printing and group settings, and what the
//! tab writes (`shape.behavior`, `shape.set_behavior`).
//!
//! Each box is one [`Field`] with one cell of the shape's own. A box is **live** for the shapes it fits and refused for the others, in words: the group's boxes fit a group, the
//! resize and shape-splits boxes a two-dimensional shape, the connector box a connector or a line, and the rest every shape but a guide. A cell that already reads what is asked
//! is not written. Reading a cell that no sheet on the way holds gives the value the root style gives the shape, which is what the tab shows.

mod change;

pub use change::Change;

use diacraft_doc::{CellAddr, CellEdit, ShapeRef, ShapeType, SheetRef, Value};

use crate::draw::connector_split::{splits, splittable};
use crate::draw::obstacle::flags_of;
use crate::draw::read::Reader;
use crate::draw::{Problem, members::is_group};

macro_rules! words {
    ($ty:ident: $first:ident = $first_code:literal $first_word:literal $(, $variant:ident = $code:literal $word:literal)* $(,)?) => {
        impl $ty {
            /// Every choice, in the order of the dialog's list.
            pub const ALL: &[$ty] = &[$ty::$first $(, $ty::$variant)*];

            /// The cell's number for the choice.
            pub const fn code(self) -> u8 {
                match self {
                    $ty::$first => $first_code,
                    $($ty::$variant => $code),*
                }
            }

            /// The word a command takes for the choice.
            pub const fn word(self) -> &'static str {
                match self {
                    $ty::$first => $first_word,
                    $($ty::$variant => $word),*
                }
            }

            /// The choice a word names, in any case, with `-` or a space for `_`.
            pub fn from_word(word: &str) -> Option<$ty> {
                let word = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
                $ty::ALL.iter().copied().find(|choice| choice.word() == word)
            }

            /// The choice a cell's number says: the number rounded, and the first choice for a number none has.
            pub fn from_number(n: f64) -> $ty {
                let code = flags_of(n);
                $ty::ALL.iter().copied().find(|choice| choice.code() == code).unwrap_or($ty::$first)
            }
        }
    };
}

words!(Resize: Group = 0 "group", Reposition = 1 "reposition", Scale = 2 "scale");
words!(Select: GroupOnly = 0 "group_only", GroupFirst = 1 "group_first", MembersFirst = 2 "members_first");
words!(Content: Hide = 0 "hide", Behind = 1 "behind", Front = 2 "front");

/// What kind of shape a box is asked of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A guide: an aid and no shape; no box fits it.
    Guide,
    /// A connector or a line: a one-dimensional shape.
    Connector,
    /// A two-dimensional shape with no members.
    Box,
    /// A shape with members.
    Group,
}

/// `ResizeMode`: how a shape follows the resizing of the group it is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resize {
    /// 0: *Use group's setting*.
    Group,
    /// 1: *Reposition only*.
    Reposition,
    /// 2: *Scale with group*.
    Scale,
}

/// `SelectMode`: what a click on a group picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Select {
    /// 0: *Group only*.
    GroupOnly,
    /// 1: *Group first*.
    GroupFirst,
    /// 2: *Members first*.
    MembersFirst,
}

/// `DisplayMode`: where a group's own drawing stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    /// 0: *Hide*.
    Hide,
    /// 1: *Behind member shapes*.
    Behind,
    /// 2: *In front of member shapes*.
    Front,
}

/// A box of the tab, by the word its command key has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    ShowHandles,
    ShowControlHandles,
    ShowBox,
    InGroup,
    CanBeSplit,
    Splits,
    NonPrinting,
    JoinsGroups,
    Select,
    OwnContent,
    EditGroupText,
    SnapToMembers,
    TakesDrops,
}

/// What a shape reads of the tab's boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Values {
    pub show_handles: bool,
    pub show_control_handles: bool,
    pub show_box: bool,
    pub in_group: Resize,
    pub can_be_split: bool,
    pub splits: bool,
    pub non_printing: bool,
    pub joins_groups: bool,
    pub select: Select,
    pub own_content: Content,
    pub edit_group_text: bool,
    pub snap_to_members: bool,
    pub takes_drops: bool,
}

/// A cell and what a write gives it.
type Write = (SheetRef, CellAddr, CellEdit);

impl Field {
    /// Every box, in the order the tab lists them.
    pub const ALL: [Field; 13] = [
        Field::ShowHandles,
        Field::ShowControlHandles,
        Field::ShowBox,
        Field::InGroup,
        Field::CanBeSplit,
        Field::Splits,
        Field::NonPrinting,
        Field::JoinsGroups,
        Field::Select,
        Field::OwnContent,
        Field::EditGroupText,
        Field::SnapToMembers,
        Field::TakesDrops,
    ];

    /// The key of the box in `shape.behavior` and `shape.set_behavior`.
    pub const fn word(self) -> &'static str {
        match self {
            Field::ShowHandles => "show_handles",
            Field::ShowControlHandles => "show_control_handles",
            Field::ShowBox => "show_box",
            Field::InGroup => "in_group",
            Field::CanBeSplit => "can_be_split",
            Field::Splits => "splits",
            Field::NonPrinting => "non_printing",
            Field::JoinsGroups => "joins_groups",
            Field::Select => "select",
            Field::OwnContent => "own_content",
            Field::EditGroupText => "edit_group_text",
            Field::SnapToMembers => "snap_to_members",
            Field::TakesDrops => "takes_drops",
        }
    }

    /// Whether the box fits a shape of this kind.
    pub const fn fits(self, kind: Kind) -> bool {
        match (self, kind) {
            (_, Kind::Guide) => false,
            (Field::InGroup | Field::Splits, kind) => matches!(kind, Kind::Box | Kind::Group),
            (Field::CanBeSplit, kind) => matches!(kind, Kind::Connector),
            (Field::Select | Field::OwnContent | Field::EditGroupText | Field::SnapToMembers | Field::TakesDrops, kind) => {
                matches!(kind, Kind::Group)
            }
            _ => true,
        }
    }

    /// What the box is for, in the words of a refusal.
    const fn is_for(self) -> &'static str {
        match self {
            Field::InGroup | Field::Splits => "a two-dimensional shape",
            Field::CanBeSplit => "a connector or a line",
            Field::Select | Field::OwnContent | Field::EditGroupText | Field::SnapToMembers | Field::TakesDrops => "a group",
            _ => "a shape that is no guide",
        }
    }
}

/// The kind of the shape at `at`.
pub(in crate::draw) fn kind_of(reader: &Reader<'_>, at: &ShapeRef) -> Kind {
    let Some(shape) = reader.doc().shape(at) else { return Kind::Guide };
    if shape.kind == ShapeType::Guide {
        Kind::Guide
    } else if reader.is_one_d(&SheetRef::Shape(at.clone())) {
        Kind::Connector
    } else if is_group(shape) {
        Kind::Group
    } else {
        Kind::Box
    }
}

/// What a cell reads: its number where some sheet on the way holds it, else `unheld`.
fn held_or(reader: &Reader<'_>, sheet: &SheetRef, name: &str, unheld: f64) -> f64 {
    if reader.is_set(sheet, &CellAddr::direct(name)) { reader.number(sheet, name) } else { unheld }
}

/// A cell that is a box ticked when it is not 0, `unheld` where nothing holds it.
fn ticked(reader: &Reader<'_>, sheet: &SheetRef, name: &str, unheld: bool) -> bool {
    held_or(reader, sheet, name, f64::from(u8::from(unheld))) != 0.0
}

/// What the shape at `at` reads of every box of the tab.
pub(in crate::draw) fn read(reader: &Reader<'_>, at: &ShapeRef) -> Values {
    let sheet = SheetRef::Shape(at.clone());
    let sheet = &sheet;
    Values {
        show_handles: !ticked(reader, sheet, "NoObjHandles", false),
        show_control_handles: !ticked(reader, sheet, "NoCtlHandles", false),
        show_box: !ticked(reader, sheet, "NoAlignBox", false),
        in_group: Resize::from_number(held_or(reader, sheet, "ResizeMode", 0.0)),
        can_be_split: splittable(reader, sheet),
        splits: splits(reader, sheet),
        non_printing: ticked(reader, sheet, "NonPrinting", false),
        joins_groups: ticked(reader, sheet, "IsDropSource", false),
        select: Select::from_number(held_or(reader, sheet, "SelectMode", 1.0)),
        own_content: Content::from_number(held_or(reader, sheet, "DisplayMode", 2.0)),
        edit_group_text: ticked(reader, sheet, "IsTextEditTarget", true),
        snap_to_members: ticked(reader, sheet, "IsSnapTarget", true),
        takes_drops: ticked(reader, sheet, "IsDropTarget", false),
    }
}

fn number_write(sheet: &SheetRef, name: &str, value: u8) -> Write {
    (sheet.clone(), CellAddr::direct(name), CellEdit::Value(Value::from_text(&value.to_string())))
}

/// The refusal of a box asked of a shape it does not fit.
pub(in crate::draw) fn refuse(id: u32, kind: Kind, field: Field) -> Problem {
    let what = match kind {
        Kind::Guide => return Problem::bad(format!("shape {id} is a guide: it is an aid, and none of the boxes of the Behavior tab fits it")),
        Kind::Connector => "a connector or a line",
        Kind::Box => "a two-dimensional shape with no members",
        Kind::Group => "a group",
    };
    Problem::bad(format!("shape {id} is {what}: `{}` is for {}", field.word(), field.is_for()))
}

/// The writes that bring the cells of the shape at `at` to what `change` asks, leaving out each that reads it already. The caller has checked that every box fits.
pub(in crate::draw) fn plan(reader: &Reader<'_>, at: &ShapeRef, change: &Change, writes: &mut Vec<Write>) {
    let now = read(reader, at);
    let sheet = SheetRef::Shape(at.clone());
    // A box that is ticked when its cell is 0.
    let mut unticked = |name: &str, ask: Option<bool>, held: bool| {
        if let Some(on) = ask.filter(|on| *on != held) {
            writes.push(number_write(&sheet, name, u8::from(!on)));
        }
    };
    unticked("NoObjHandles", change.show_handles, now.show_handles);
    unticked("NoCtlHandles", change.show_control_handles, now.show_control_handles);
    unticked("NoAlignBox", change.show_box, now.show_box);
    // A box that is ticked when its cell is 1.
    let mut ticked_boxes = |name: &str, ask: Option<bool>, held: bool| {
        if let Some(on) = ask.filter(|on| *on != held) {
            writes.push(number_write(&sheet, name, u8::from(on)));
        }
    };
    ticked_boxes("ShapeSplittable", change.can_be_split, now.can_be_split);
    ticked_boxes("ShapeSplit", change.splits, now.splits);
    ticked_boxes("NonPrinting", change.non_printing, now.non_printing);
    ticked_boxes("IsDropSource", change.joins_groups, now.joins_groups);
    ticked_boxes("IsTextEditTarget", change.edit_group_text, now.edit_group_text);
    ticked_boxes("IsSnapTarget", change.snap_to_members, now.snap_to_members);
    ticked_boxes("IsDropTarget", change.takes_drops, now.takes_drops);
    if let Some(mode) = change.in_group.filter(|mode| *mode != now.in_group) {
        writes.push(number_write(&sheet, "ResizeMode", mode.code()));
    }
    if let Some(mode) = change.select.filter(|mode| *mode != now.select) {
        writes.push(number_write(&sheet, "SelectMode", mode.code()));
    }
    if let Some(mode) = change.own_content.filter(|mode| *mode != now.own_content) {
        writes.push(number_write(&sheet, "DisplayMode", mode.code()));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/behavior_tab/tests.rs"]
mod tests;
