//! A built-in stencil whose master could not be had, and why.

use std::fmt;

use super::Why;

/// A built-in stencil whose master could not be had, and why. What it displays is what a person reads, the stencil's title first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unavailable {
    /// The stencil's id.
    pub stencil: &'static str,
    /// The stencil's title.
    pub title: &'static str,
    pub why: Why,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // What went wrong while the file was fetched is told as "could not be loaded", the rest as "could not be opened".
        match &self.why {
            Why::NotLoaded => return write!(f, "{} is not loaded yet.", self.title),
            Why::Server(status) => return write!(f, "{} could not be loaded: the server answered {status}.", self.title),
            Why::Network => {
                return write!(f, "{} could not be loaded: the network is not reachable. Check the connection and try again.", self.title);
            }
            _ => {}
        }
        write!(f, "{} could not be opened: ", self.title)?;
        match &self.why {
            Why::NoFolder(dir) => {
                write!(f, "the stencil files are not installed (looked in `{}`). Reinstall DiaCraft to repair it.", dir.display())
            }
            Why::NoFile(dir) => write!(f, "its file is missing from `{}`. Reinstall DiaCraft to repair it.", dir.display()),
            Why::WrongFile => f.write_str("its file is from another version of DiaCraft, or damaged. Reinstall DiaCraft to repair it."),
            Why::Memory => f.write_str("there is not enough memory for it. Close a stencil or a drawing and try again."),
            Why::Unreadable(words) => f.write_str(words),
            Why::NoLoader => f.write_str("this copy of DiaCraft cannot load stencil files."),
            Why::OtherVersion => f.write_str("its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft."),
            Why::NotLoaded | Why::Server(_) | Why::Network => Ok(()),
        }
    }
}

impl std::error::Error for Unavailable {}
