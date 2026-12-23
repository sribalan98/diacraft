//! What a table within a budget of bytes keeps, and what it lets go.

use super::Kept;

/// A table with room for exactly `things` things of `bytes` each.
fn room_for(things: usize, bytes: usize) -> Kept<u32, u32> {
    Kept::within(things * (bytes + size_of::<(u32, super::Entry<u32>)>()))
}

#[test]
fn a_full_table_keeps_what_it_holds_and_the_next_frame_finds_it() {
    let mut table = room_for(10, 100);
    for key in 0..15 {
        table.keep(key, key * 2, 100);
    }
    for frame in 0..3 {
        table.begin_frame();
        let mut found = 0;
        for key in 0..15 {
            match table.get(&key) {
                Some(value) => {
                    assert_eq!(value, key * 2);
                    found += 1;
                }
                None => table.keep(key, key * 2, 100),
            }
        }
        assert_eq!(found, 10, "of fifteen things the ten there is room for, in frame {frame}");
        assert!(table.bytes <= table.most);
    }
}

#[test]
fn what_the_last_two_frames_did_not_ask_for_gives_its_room() {
    let mut table = room_for(10, 100);
    for key in 0..10 {
        table.keep(key, key, 100);
    }
    // The next frame draws another part of the page: the things of the last one stay, for a view that goes back.
    table.begin_frame();
    table.keep(100, 100, 100);
    assert_eq!((table.get(&100), table.get(&0)), (None, Some(0)));
    table.begin_frame();
    for key in 100..109 {
        table.keep(key, key, 100);
    }
    assert_eq!(table.get(&0), Some(0), "the frame before this one asked for it");
    assert_eq!(table.held.len(), 10);
    assert_eq!((100..109).filter_map(|key| table.get(&key)).count(), 9);
    assert_eq!((1..10).filter_map(|key| table.get(&key)).count(), 0, "neither of the last two frames asked for these");
}

#[test]
fn a_thing_kept_again_counts_once_and_an_empty_table_counts_nothing() {
    let mut table = room_for(3, 100);
    table.keep(1, 1, 100);
    let one = table.bytes;
    table.keep(1, 2, 100);
    assert_eq!((table.bytes, table.get(&1)), (one, Some(2)));
    table.clear();
    assert_eq!((table.bytes, table.get(&1)), (0, None));
}

#[test]
fn a_thing_larger_than_the_table_is_not_kept() {
    let mut table = room_for(2, 100);
    table.keep(1, 1, 100);
    table.keep(2, 2, 10_000);
    table.keep(3, 3, usize::MAX);
    assert_eq!((table.get(&1), table.get(&2), table.get(&3)), (Some(1), None, None));
}
