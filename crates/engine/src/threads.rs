//! How many threads the engine's heavy work may use: a save's ([`save_threads`]) and an open's (`open_threads`), the count a frame takes too
//! (`docs/architecture.md`, "Threads" and "Threads of an open").
//!
//! The count is `diacraft_container::par::default_threads`: the cores less one (one is left to the window), between 1 and 64, or `DIACRAFT_THREADS`
//! (`docs/development.md`); 1 makes no thread, and the web build always has 1. A file saved is the same bytes at any count. Under an address-space
//! limit (`ulimit -v`) a save is held by the rule a frame and an open are held by ([`save_threads_within`],
//! `diacraft_container::spare::threads_fit`): the threads whose cost, 192 MiB each, fits in an eighth of what the limit leaves, which is none for a
//! drawing near the edge of what a save may hold.
//!
//! [`Replaced`] keeps what a thread-local held while another value is entered into it.

mod replaced;

pub(crate) use replaced::Replaced;

use diacraft_container::{par, spare};

/// The most threads a save may use: [`diacraft_container::par::default_threads`], read when a save begins.
pub fn save_threads() -> usize {
    par::default_threads()
}

/// The threads a save that may hold `room` bytes beside what the process has mapped may use: [`save_threads`], held to what a limit on the process's address space leaves room for
/// ([`diacraft_container::spare::threads_fit`]).
pub fn save_threads_within(room: u64) -> usize {
    spare::threads_fit(save_threads(), room)
}

/// How many threads the engine's opens may use.
///
/// The engine chooses the count and each reader takes it in its limits (`diacraft_vsdx::Limits::threads`, `diacraft_odg::Limits::threads`, `diacraft_native::Limits::threads`): by default the
/// cores of the machine less one (a core is left to the window), at least one and at most 64; the environment variable `DIACRAFT_THREADS` sets it, for tests and measurement (`1` is the
/// single-threaded read, which makes no thread). **A file opened is the same document, report and refusal at any count.** On the web build the count is always 1: no thread is made. Each reader holds
/// the count to the few threads that keep up with the one that builds the model (`diacraft_container::spare::READ_THREADS_MOST`) and to the address space the process has left beside the memory the
/// read may hold, so that a process under an address-space limit (`ulimit -v`) uses fewer threads or none and never aborts for them.
///
/// The threads an open may use: `diacraft_container::par::default_threads`, read when an open begins.
pub(crate) fn open_threads() -> usize {
    diacraft_container::par::default_threads()
}
