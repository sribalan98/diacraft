//! The marks in the `Menu` text of an action row, and the label without them.
//!
//! * `%` first: the item goes to the bottom of the menu.
//! * `_` first, or after the `%`: a separator goes above the item, as a true `BeginGroup` puts one.
//! * `&` before a letter or a digit: that character is the item's access key. One is read; `&&` shows `&`, and any other `&` shows as it is.

/// The character of a label that chooses its item while the menu is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccessKey {
    pub key: char,
    /// Its place in the label, in characters.
    pub at: usize,
}

/// What the text of a row says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Marked {
    pub label: String,
    pub at_bottom: bool,
    pub separator: bool,
    pub access: Option<AccessKey>,
}

/// Reads the marks of `menu`.
pub(super) fn read(menu: &str) -> Marked {
    let (at_bottom, rest) = menu.strip_prefix('%').map_or((false, menu), |rest| (true, rest));
    let (separator, rest) = rest.strip_prefix('_').map_or((false, rest), |rest| (true, rest));
    let mut out = Marked { at_bottom, separator, ..Marked::default() };
    let mut chars = rest.chars().peekable();
    let mut at = 0_usize;
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.peek().copied() {
                Some('&') => {
                    chars.next();
                }
                Some(key) if out.access.is_none() && key.is_alphanumeric() => {
                    out.access = Some(AccessKey { key, at });
                    continue;
                }
                _ => {}
            }
        }
        out.label.push(c);
        at = at.saturating_add(1);
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/label/tests.rs"]
mod tests;
