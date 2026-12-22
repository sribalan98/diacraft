//! The X11 clipboard: our own selection owner, so that an item offers several formats, makes each when it is asked for and sends large ones in pieces
//! (`INCR`). The protocol ([`X11Clipboard`]) runs over the requests of [`port::XPort`], which `display` makes of an X server and a test makes of
//! a server of its own, so that the protocol is checked on every system.

pub mod port;

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
mod display;
mod owner;

pub use owner::{Timing, X11Clipboard};

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
pub use display::{Display, open};
