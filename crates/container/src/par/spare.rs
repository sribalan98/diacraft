//! How many threads a piece of work may use **beside what it may hold**: **the one rule** by which a read, a save
//! (`diacraft_engine::threads`) and a frame (`diacraft_render::Parallel::usable_threads`) hold their threads to the address space
//! ([`threads_fit`]).
//!
//! A process under an address-space limit (`ulimit -v`, which the memory tests set, and which a container may set) spends from what it
//! may map the address space each thread takes, and a process that cannot map what it asks for **aborts**, and not only in the work that
//! made the threads: the save that follows a read or a frame needs the space their threads left mapped. So work is held to the threads
//! whose cost (`THREAD_COST_BYTES`) fits in an eighth of what the limit leaves beside the process's own and the work's whole budget.
//! Where the process has no limit, or the system does not say (only Linux does), every thread asked for is used.

use crate::par;

/// The most threads a read puts to work whatever it is asked for: the read builds its model on one thread, and the others (inflating the package, parsing the parts ahead) keep up with it, which a few do.
pub const READ_THREADS_MOST: usize = 8;

/// What a thread that works for a read, a save or a frame takes of the address space for good: its stack, its arena and the heaps the arena grows to hold what it makes (192 MiB; 66 to 150 MiB was
/// measured for a read). The allocator makes an arena for each thread that allocates (66 MiB on Linux), and keeps the heaps that arena grows after the thread is gone: a thread that parses trees
/// of a few megabytes at a time left 66 to 150 MiB mapped for the rest of the process's life. At 80 MiB a thread, a frame drawn on threads for the thumbnail of an `.odg` of 50,000 shapes, taking
/// half of what the limit left, aborted the save that followed it.
pub(crate) const THREAD_COST_BYTES: u64 = 192 << 20;

/// The memory a read is taken to hold at the most when its limits do not say (the budget of the VSDX reader, 2.6 GB).
pub const READ_ROOM_BYTES: u64 = 2_600_000_000;

/// The address space this process has mapped now, in bytes: `None` where the system does not say.
pub(crate) fn address_space_used() -> Option<u64> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    size_in(&std::fs::read_to_string("/proc/self/status").ok()?)
}

/// `VmSize` of the text of `/proc/self/status`, in bytes.
fn size_in(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmSize:"))?;
    let kib: u64 = line.split_whitespace().next()?.parse().ok()?;
    kib.checked_mul(1024)
}

/// How many of the `wanted` threads (held to 1 to [`par::MAX_THREADS`]) a piece of work that may hold `room` bytes may use: all of them where the process has no address-space limit, and where it
/// has one, the threads (`THREAD_COST_BYTES` each, the thread of the caller counted for nothing) that fit in an eighth of what is left of the limit beside the address space in use now and `room`;
/// one (no thread is made) when none fits, or when the figures are not known. **A read, a save and a frame are each held by it**, each passing what it may hold.
pub fn threads_fit(wanted: usize, room: u64) -> usize {
    fit(wanted.clamp(1, par::MAX_THREADS), par::address_space_limit(), address_space_used(), room)
}

/// How many of the `wanted` threads a read that may hold `room` bytes may use, whatever its caller asks (never more than [`READ_THREADS_MOST`]): [`threads_fit`] of them.
pub fn threads_beside(wanted: usize, room: u64) -> usize {
    beside(wanted, par::address_space_limit(), address_space_used(), room)
}

pub(crate) fn beside(wanted: usize, limit: Option<u64>, used: Option<u64>, room: u64) -> usize {
    fit(wanted.clamp(1, READ_THREADS_MOST), limit, used, room)
}

/// `wanted` (at least 1) held to the threads whose cost fits in an eighth of what `limit` leaves beside `used` and `room`.
pub(crate) fn fit(wanted: usize, limit: Option<u64>, used: Option<u64>, room: u64) -> usize {
    match limit {
        None => wanted,
        Some(limit) => {
            let Some(used) = used else { return 1 };
            let fit = usize::try_from(limit.saturating_sub(used).saturating_sub(room) / 8 / THREAD_COST_BYTES).unwrap_or(usize::MAX);
            wanted.min(fit.saturating_add(1))
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/par/spare/tests.rs"]
mod tests;
