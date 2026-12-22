//! The style sheets of a drawing: `style` elements and `style` attributes, and which declarations reach an element.
//!
//! **Copied and changed from `storytold/vectorcraft` (MIT or Apache-2.0), commit `690864d4`, `crates/svg/src/import/css.rs`**: the split of
//! declarations at the semicolons outside quotes and brackets, the removal of comments, the walk of rules and at-rules, the selector parser
//! for types, classes, ids and attributes with descendant and child combinators, the memoised match and the index of rules by the compound
//! on the right. Changed here: no `:not()`, the interaction states select nothing, every selector the engine does not support is reported
//! and not silently dropped, every match is charged to a budget, and the rules count against a cap (`docs/provenance.md`).
//!
//! Precedence: `!important`, then the `style` attribute, then the selector's specificity, then the order in the sheet. A presentation
//! attribute applies only when no declaration sets the property.

mod budget;
mod compound;
mod selector;
mod sheet;

pub(super) use budget::Budget;
use compound::Compound;
use selector::Selector;
pub(super) use sheet::{Sheet, declarations};

use diacraft_container::xml::{El, Node};

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// The text of a `style` element, when it holds CSS.
pub(super) fn sheet_text(el: &El) -> Option<String> {
    if el.attr("type").is_some_and(|t| !t.trim().is_empty() && !t.trim().eq_ignore_ascii_case("text/css")) {
        return None;
    }
    Some(
        el.children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) | Node::CData(t) => Some(t.as_str()),
                _ => None,
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/css/tests.rs"]
mod tests;
