//! A group: its controls in order, its label under them, and whether it has a launcher at its lower right.

use super::{Ctl, Slot};
use crate::window::i18n::{RIBBON_GROUP, ribbon_label_in};
use crate::window::icons::Icon;

#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub id: &'static str,
    pub label: &'static str,
    /// The map or an image confirms [`Group::label`].
    pub confirmed: bool,
    pub slots: &'static [Slot],
    /// The dialog launcher at the group's lower right, with the control it stands for.
    pub launcher: Option<Ctl>,
    /// The icon of the single button the group folds into when the window is narrow.
    pub icon: Icon,
    /// The KeyTip of that single button (`""`: none).
    pub key: &'static str,
}

impl Group {
    /// The KeyTip of the group when it is folded.
    pub(super) const fn k(mut self, key: &'static str) -> Group {
        self.key = key;
        self
    }

    pub(super) const fn launch(mut self, c: Ctl) -> Group {
        self.launcher = Some(c);
        self
    }

    /// The group's name in the window's language: the row for a group's name where a catalog has one, else the ribbon's row.
    pub(crate) fn caption(&self) -> &'static str {
        ribbon_label_in(RIBBON_GROUP, self.label)
    }

    /// Every control of the group (its launcher too), menus opened out.
    pub fn walk(&self, f: &mut impl FnMut(&Ctl)) {
        for slot in self.slots {
            match slot {
                Slot::Big(c) | Slot::Gallery(c) => c.walk(f),
                Slot::Stack(cs) => cs.iter().for_each(|c| c.walk(f)),
                Slot::Rows(rows) => rows.iter().flat_map(|r| r.iter()).for_each(|c| c.walk(f)),
            }
        }
        if let Some(l) = &self.launcher {
            l.walk(f);
        }
    }

    /// The group's top-level controls in order, not the ones inside menus.
    pub fn top_level(&self) -> Vec<&Ctl> {
        let mut out = Vec::new();
        for slot in self.slots {
            match slot {
                Slot::Big(c) | Slot::Gallery(c) => out.push(c),
                Slot::Stack(cs) => out.extend(cs.iter()),
                Slot::Rows(rows) => out.extend(rows.iter().flat_map(|r| r.iter())),
            }
        }
        out
    }
}
