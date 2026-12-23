//! Kani harness of the room of a save.

use super::{ADDRESS_SPACE_BYTES, PROCESS_BYTES, save_peak};

/// `save_peak`, the arithmetic of `check_save_peak`, for **every** number of bytes that the session holds and that the save holds beside it. The peak is those two and what the process holds, as a
/// sum that never wraps. **A save is refused exactly when its peak passes the most it may hold**, the address space less its sixty-fourth. A save that has its room is told that room to the byte: what
/// it holds beside the session, with what the process holds, and what its peak leaves of the most. A refused save is told its peak, or the largest number for a peak past it.
#[kani::proof]
fn a_save_is_told_its_room_to_the_byte_or_is_refused_with_its_peak_past_the_most_it_may_hold() {
    let (held, beside): (u64, u64) = (kani::any(), kani::any());
    let space = u128::from(ADDRESS_SPACE_BYTES);
    let most = space - space / 64;
    let beside_the_session = u128::from(beside) + u128::from(PROCESS_BYTES);
    let peak = u128::from(held) + beside_the_session;
    match save_peak(held, beside) {
        Ok(room) => {
            assert!(peak <= most, "a save with room has its peak within the most");
            assert!(u128::from(room.beside) == beside_the_session, "what the save holds beside the session, to the byte");
            assert!(u128::from(room.spare) == most - peak, "what the peak leaves of the most, to the byte");
            kani::cover!(room.spare == 0, "a save at the edge of what a save may hold");
        }
        Err(told) => {
            assert!(peak > most, "a refused save has its peak past the most");
            assert!(u128::from(told) == peak.min(u128::from(u64::MAX)), "a refused save is told its peak");
            kani::cover!(peak == most + 1, "a save refused for one byte");
            kani::cover!(peak > u128::from(u64::MAX), "a peak past the largest number");
        }
    }
}
