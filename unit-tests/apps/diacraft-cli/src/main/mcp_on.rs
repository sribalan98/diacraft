//! `mcp_on`: the server on the streams given, with no roots, for the tests of `main`.

use std::io::{BufRead, Write};

use super::args::{FontChoice, Mode};
use super::prefs::Person;
use super::{Failure, mcp_with_roots};

/// All of `mcp` on the streams given: picks the backend (the default mode looks at `default_addr`), says which on standard
/// error, and serves `input` to `output` until `input` ends. A test drives it against a fake app, with no real port.
///
/// **The faces are read only for a session of this process**, and before it runs a command: a session in the running app (`--connect`, or the
/// default mode that found it) has the app's faces and reads nothing here, and the default mode reads them once it has chosen the headless
/// session, not while it is still looking for the app. (Only the tests call it, with no roots; the program calls [`mcp_with_roots`].)
pub(super) fn mcp_on(mode: Mode, default_addr: &str, fonts: FontChoice, input: impl BufRead, output: impl Write) -> Result<(), Failure> {
    mcp_with_roots(mode, default_addr, fonts, None, &mut Person::default(), input, output)
}
