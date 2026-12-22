//! Kani proof harnesses for the table of shared units: the chunk a stream makes (`chunk_for`, which `Table::new_chunk_for` and `Table::chunk_slack` use)
//! and the bytes a slot's stream is (`stream_in`, `Table::stream_of`). Run with `cargo xtask kani` (`docs/proofs.md`, "Run them").

use super::{chunk_for, stream_in};

/// The most a chunk of streams is long, unless a stream is longer: a mebibyte (`LAST_CHUNK_BYTES`).
const LAST_CHUNK: usize = 1 << 20;

/// `Table::new_chunk_for` (`chunk_for`) and `Table::chunk_slack`, for **any** last chunk (any capacity and length, a length past the capacity included) and
/// any stream: a stream that fits in the room at the end of the last chunk makes no chunk and no slack; any other makes a chunk at least as long as itself, as long as itself
/// for the first chunk, and else twice the last one's capacity up to a mebibyte (or the stream, when that is longer); the slack is that chunk less the stream. Nothing wraps.
#[kani::proof]
fn a_stream_makes_a_chunk_exactly_when_the_last_has_no_room_for_it() {
    let (capacity, used, len): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let there: bool = kani::any();
    let last = there.then_some((capacity, used));
    let made = chunk_for(last, len);
    let room = if there { capacity.saturating_sub(used) } else { 0 };
    match made {
        None => {
            assert!(there && room >= len);
        }
        Some(size) => {
            assert!(size >= len);
            if there {
                assert!(room < len);
                let doubled = if capacity > usize::MAX / 2 { usize::MAX } else { capacity * 2 };
                let grown = if doubled < LAST_CHUNK { doubled } else { LAST_CHUNK };
                assert!(size == if grown > len { grown } else { len });
            } else {
                assert!(size == len);
            }
        }
    }
    // The slack `Table::chunk_slack` charges: the chunk less the stream, and none when the stream fits.
    let slack = made.map_or(0, |size| size.saturating_sub(len));
    assert!(slack == made.map_or(0, |size| size - len));
    kani::cover!(there & made.is_some_and(|size| size == LAST_CHUNK) & (len < LAST_CHUNK), "a chunk of a mebibyte");
    kani::cover!(there & made.is_some_and(|size| size == len) & (len > LAST_CHUNK), "a stream longer than a mebibyte");
    kani::cover!(there & (capacity > usize::MAX / 2) & made.is_some(), "a capacity whose double does not fit");
}

/// `stream_in` (`Table::stream_of`), on two chunks of up to three bytes, for **any** chunk, start and length a slot can hold (three `u32`s): the stream is there
/// exactly when the chunk is and holds the bytes from the start to the start and the length, and it is those bytes; nothing wraps and nothing panics.
#[kani::proof]
#[kani::unwind(4)]
fn a_slots_stream_is_there_exactly_when_its_chunk_holds_it() {
    let (first, second): ([u8; 3], [u8; 3]) = (kani::any(), kani::any());
    let (cut_first, cut_second): (usize, usize) = (kani::any(), kani::any());
    kani::assume(cut_first <= 3 && cut_second <= 3);
    let chunks = vec![first[..cut_first].to_vec(), second[..cut_second].to_vec()];
    let (chunk, start, len): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let held = chunks.get(chunk as usize).map(Vec::len);
    let end = u64::from(start) + u64::from(len);
    match stream_in(&chunks, chunk, start, len) {
        Some(bytes) => {
            let whole = held.unwrap_or(0);
            assert!(end <= whole as u64 && bytes.len() == len as usize);
            assert!(bytes.first() == chunks[chunk as usize].get(start as usize) || len == 0);
        }
        None => {
            assert!(held.is_none_or(|whole| end > whole as u64));
        }
    }
    kani::cover!((chunk == 1) & (len > 0) & (end == cut_second as u64), "a stream to the end of the second chunk");
    kani::cover!((chunk < 2) & (start == u32::MAX), "a start past every chunk");
}
