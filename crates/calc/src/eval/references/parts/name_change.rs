//! Changes to the two names a call can return (including its fallback to the other name).

use crate::functions::doc::cut_suffix;

use super::Names;

/// Changes to the two names a call can return (including its fallback to the other name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NameChange {
    pub(super) part: NameForms,
    pub(super) instance: NameForms,
    pub(super) membership: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NameForms {
    pub(super) local: bool,
    pub(super) universal: bool,
}

impl NameChange {
    pub(super) fn between(was: Option<&Names>, now: Option<&Names>) -> Self {
        fn selected(names: &Names) -> (&str, &str) {
            let [local, universal, _] = names;
            (local.as_deref().or(universal.as_deref()).unwrap_or(""), universal.as_deref().or(local.as_deref()).unwrap_or(""))
        }
        match (was.map(selected), now.map(selected)) {
            (Some((local, universal)), Some((next_local, next_universal))) => Self {
                part: NameForms { local: local != next_local, universal: universal != next_universal },
                instance: NameForms {
                    local: cut_suffix(local) != cut_suffix(next_local),
                    universal: cut_suffix(universal) != cut_suffix(next_universal),
                },
                membership: false,
            },
            _ => {
                let both = NameForms { local: true, universal: true };
                Self { part: both, instance: both, membership: true }
            }
        }
    }
}
