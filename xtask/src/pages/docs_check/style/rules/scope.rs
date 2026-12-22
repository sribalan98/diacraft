//! Which rules hold on a page, and its limits.

use crate::pages::docs_check::style::kind;
use crate::pages::docs_check::style::kind::{Kind, Limits};

/// The page made from the release notes: its history and its words are those of the notes.
const RELEASE_NOTES: &str = "help/topics/generated/whats-new.md";
/// The pages whose `Feature` cells name the rows of the parity checklist, word for word.
const FEATURE_PAGES: &[&str] = &["docs/parity-checklist.md", "docs/parity-evidence.md"];

/// Which rules hold on a page, and its limits.
#[derive(Debug, Clone, Copy)]
pub(super) struct Scope {
    pub(super) limits: Limits,
    pub(super) status: bool,
    pub(super) crate_readme: bool,
    pub(super) ids: bool,
    pub(super) history: bool,
    pub(super) since: bool,
    pub(super) time_words: bool,
    pub(super) nesting: bool,
    /// Whether a `Feature` cell that is a feature name of the checklist may hold a time word: the name is the inventory's.
    pub(super) feature_names: bool,
}

impl Scope {
    pub(super) fn of(path: &str) -> Scope {
        let kind = kind::kind_of(path);
        let notes = path == RELEASE_NOTES;
        let plain = matches!(kind, Kind::Plain | Kind::HelpTopic);
        Scope {
            limits: kind.limits(),
            status: kind == Kind::Status,
            crate_readme: kind::is_crate_readme(path),
            ids: plain || matches!(kind, Kind::Reference | Kind::Status),
            history: !notes,
            since: !notes && kind != Kind::LowLevel,
            time_words: !notes && matches!(kind, Kind::Reference | Kind::Status | Kind::LowLevel),
            nesting: plain,
            feature_names: FEATURE_PAGES.contains(&path),
        }
    }
}
