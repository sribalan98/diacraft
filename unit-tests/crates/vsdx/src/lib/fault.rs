//! Faults a test asks for: a part of the work ahead that holds a mark makes the thread that parses it panic, so that a failure of a thread is seen to be an error and not a panic of the read.
//! Compiled only into test builds: shipped code has no way to make a thread panic.

#[expect(clippy::panic, reason = "the fault a test asks for")]
pub(crate) fn strike_ahead_parse(bytes: &[u8]) {
    const MARK: &[u8] = b"<!--panic-in-ahead-->";
    if bytes.windows(MARK.len()).any(|window| window == MARK) {
        panic!("a part that holds the mark that makes the thread that parses it panic");
    }
}

#[expect(clippy::panic, reason = "the fault a test asks for")]
pub(crate) fn strike_rewrite(root: &str) {
    if root == "Panics" {
        panic!("a part of a test that panics");
    }
}
