//! The follow rules' test hook for tests: the rule a test has the session run after the program's own.

use diacraft_doc::Document;

/// What a test has set for the follow rules.
#[derive(Clone, Copy, Default)]
pub(crate) struct FollowHook {
    pub(crate) double: Option<FollowDouble>,
    /// Whether the test's rule says that it put the drawing back (`Followed::put_back`).
    pub(crate) put_back: bool,
}

/// What a test makes the follow rules say or refuse (`Session::set_follow_double`), after the program's own rules have run.
pub type FollowDouble = fn(&mut Document, &Document) -> std::result::Result<Vec<String>, String>;

/// What the rule of a test says of `after`, the copy an edit made of `before`: its words and whether it put the drawing back, or its refusal. `None` with no rule.
pub(crate) fn said(hook: FollowHook, after: &mut Document, before: &Document) -> Option<std::result::Result<(Vec<String>, bool), String>> {
    let double = hook.double?;
    Some(double(after, before).map(|notes| (notes, hook.put_back)))
}
