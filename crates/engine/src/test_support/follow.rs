//! The follow rules' test hook as shipped: no test rule runs after the program's own.

use diacraft_doc::Document;

/// What a test has set for the follow rules: nothing in the program.
#[derive(Clone, Copy, Default)]
pub(crate) struct FollowHook;

/// What the rule of a test says of `after`, the copy an edit made of `before`, once the program's own rules have run: nothing in the program.
pub(crate) fn said(_hook: FollowHook, _after: &mut Document, _before: &Document) -> Option<std::result::Result<(Vec<String>, bool), String>> {
    None
}
