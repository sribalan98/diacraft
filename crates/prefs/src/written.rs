//! A write through `craft-atomic` whose file is in place counts as written.
//!
//! `craft-atomic` reports a write whose new file is in place but whose folder could not be flushed after it (some network shares and mounted
//! file systems refuse the flush) as an error, which [`craft_atomic::written_but_not_flushed`] tells apart from a write that did not happen.
//! The file holds the new bytes, so DiaCraft takes such a write as done: a save says it saved, as it always has.

/// `result`, the outcome of a `craft-atomic` write, with a write whose file is in place but whose folder could not be flushed afterwards
/// taken as written. Every other error stays an error.
pub fn written(result: std::io::Result<()>) -> std::io::Result<()> {
    match result {
        Err(e) if craft_atomic::written_but_not_flushed(&e) => Ok(()),
        other => other,
    }
}
