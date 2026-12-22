//! One row of a master's `Actions` section.

use crate::draw::actions::Behaviour;
use crate::stencil::look::Flag;

/// One row of a master's `Actions` section.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ActionRow {
    /// The row's name, which formulas read it by.
    pub row: &'static str,
    /// The text of the menu item as the source gives it: a leading `%` puts it at the bottom.
    pub menu: &'static str,
    /// The `Action` formula when what the item does is known; `None` for an item whose effect is not known, which has no formula.
    pub action: Option<&'static str>,
    /// The `Invisible` cell: the item is left off the menu.
    pub invisible: Flag,
    /// The `Disabled` cell: the item is shown greyed.
    pub disabled: Flag,
    /// The `Checked` cell as the master starts: a constant 1, a tick by the item.
    pub checked: bool,
    /// What DiaCraft's own code does for the row, where the master declares it (`draw::actions`): application code that no file names. The cells above are written as they
    /// say whether or not a row declares one.
    pub does: Option<Behaviour>,
}

impl ActionRow {
    /// A row that is shown, with no formula yet.
    pub(crate) const fn new(row: &'static str, menu: &'static str) -> ActionRow {
        ActionRow { row, menu, action: None, invisible: Flag::Off, disabled: Flag::Off, checked: false, does: None }
    }

    /// The row with the effect of DiaCraft's own `behaviour`; a row so declared holds an `Action` formula only where [`ActionRow::runs`] gives one.
    pub(crate) const fn does(self, behaviour: Behaviour) -> ActionRow {
        ActionRow { does: Some(behaviour), ..self }
    }

    /// The row ticked (`Checked` 1) as the master starts.
    pub(crate) const fn checked(self) -> ActionRow {
        ActionRow { checked: true, ..self }
    }

    /// The row with the `Action` formula `formula`.
    pub(crate) const fn runs(self, formula: &'static str) -> ActionRow {
        ActionRow { action: Some(formula), ..self }
    }

    /// The row left off the menu (`Invisible` 1).
    pub(crate) const fn hidden(self) -> ActionRow {
        ActionRow { invisible: Flag::On, ..self }
    }

    /// The row left off the menu while `formula` is true.
    pub(crate) const fn hidden_when(self, formula: &'static str) -> ActionRow {
        ActionRow { invisible: Flag::Formula(formula), ..self }
    }

    /// The row greyed (`Disabled` 1).
    pub(crate) const fn disabled(self) -> ActionRow {
        ActionRow { disabled: Flag::On, ..self }
    }

    /// The row greyed while `formula` is true.
    pub(crate) const fn disabled_when(self, formula: &'static str) -> ActionRow {
        ActionRow { disabled: Flag::Formula(formula), ..self }
    }
}
