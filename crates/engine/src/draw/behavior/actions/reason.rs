//! Why an item cannot be chosen.

/// Why an item cannot be chosen. The words name the kind of call and no text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The row has no `Action` formula: what the item does is not known.
    NoCommand,
    /// The `Disabled` cell is true.
    Disabled,
    /// The `ReadOnly` cell is true.
    ReadOnly,
    /// A `DOCMD` of an id DiaCraft has no command for.
    UnknownCommand(u32),
    /// A `DOCMD` whose argument is not a whole number written out.
    CommandNotWrittenOut,
    /// A call that runs an add-on or speaks to one.
    AddOn,
    /// A call that runs a macro.
    Macro,
    /// A function that acts and that DiaCraft does not run from a menu: its name, one of ours and not the file's spelling.
    NotFromAMenu(&'static str),
    /// A formula that calls nothing that acts, or that does not parse.
    NoEffect,
    /// The formulas of the menu have more parts than are looked at.
    TooLong,
}

impl Reason {
    /// The words of a refusal and of the greyed row's tip.
    pub fn words(self) -> String {
        match self {
            Reason::NoCommand => "what it does is not yet known: the item has no command to run".to_owned(),
            Reason::Disabled => "the item is disabled".to_owned(),
            Reason::ReadOnly => "the item is read only".to_owned(),
            Reason::UnknownCommand(id) => format!("this item calls DOCMD({id}), and DiaCraft has no command for that number"),
            Reason::CommandNotWrittenOut => "this item calls DOCMD, and DiaCraft does not run it without a whole number written out in it".to_owned(),
            Reason::AddOn => "this item runs an add-on, and DiaCraft runs no add-ons".to_owned(),
            Reason::Macro => "this item runs a macro, and DiaCraft runs no macros".to_owned(),
            Reason::NotFromAMenu(function) => format!("this item calls {function}, which DiaCraft does not run from a menu"),
            Reason::NoEffect => "DiaCraft does not run its formula, which sets no cell".to_owned(),
            Reason::TooLong => "DiaCraft does not run its formula: the formulas of this menu are too long to read".to_owned(),
        }
    }
}
