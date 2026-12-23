use super::*;

#[test]
fn the_threads_of_a_read_are_held_to_the_few_that_keep_up_and_to_the_address_space_that_is_left() {
    let t = THREAD_COST_BYTES;
    assert_eq!(beside(31, None, None, 1 << 40), READ_THREADS_MOST, "no limit: as many as are useful");
    assert_eq!(beside(3, None, None, 0), 3);
    assert_eq!(beside(0, None, None, 0), 1, "no thread asked for is the thread of the caller");
    assert_eq!(
        beside(31, Some(3_072_000_000), Some(250_000_000), 2_600_000_000),
        1,
        "a read that may hold the budget of the VSDX reader leaves no room under 3 GB"
    );
    assert_eq!(beside(31, Some(3_072_000_000), Some(250_000_000), 1_200_000_000), 2, "room for one worker beside the caller's thread");
    assert_eq!(beside(31, Some(3_072_000_000), Some(100_000_000), 0), 2, "under 3 GB even a read of nothing has room for one worker");
    assert_eq!(beside(31, Some(16 << 30), Some(100_000_000), 0), 8, "room for seven");
    assert_eq!(beside(31, Some(8 * 3 * t), Some(0), 0), 4);
    assert_eq!(beside(31, Some(8 * t - 1), Some(0), 0), 1);
    assert_eq!(beside(31, Some(1 << 30), None, 0), 1, "a limit and no figure for what is in use: no thread");
    assert_eq!(beside(31, Some(100), Some(200), 0), 1, "in use past the limit: no thread");
}

#[test]
fn a_frame_and_a_save_are_held_by_the_rule_of_a_read_and_only_a_read_to_a_few_threads() {
    let t = THREAD_COST_BYTES;
    assert_eq!(fit(31, None, None, 1 << 40), 31, "no limit: every thread asked for");
    assert_eq!(fit(64, None, None, 0), 64);
    assert_eq!(fit(31, Some(3_072_000_000), Some(250_000_000), 400_000_000), 2, "under 3 GB beside a frame's 400 MB: one worker");
    assert_eq!(fit(31, Some(16_384_000_000), Some(250_000_000), 400_000_000), 10);
    assert_eq!(fit(31, Some(8 * 3 * t), Some(0), 0), 4, "as a read, past the few a read puts to work");
    assert_eq!(fit(31, Some(8 * t - 1), Some(0), 0), 1);
    assert_eq!(fit(31, Some(1 << 30), None, 0), 1, "a limit and no figure for what is in use: no thread");
    assert_eq!(fit(31, Some(u64::MAX), Some(0), 0), 31, "never more than were wanted, and no overflow");
    assert_eq!(fit(1, Some(u64::MAX), Some(0), 0), 1, "one is the thread of the caller");
    for (limit, used, room) in
        [(None, None, 0), (Some(3_072_000_000), Some(250_000_000), 0), (Some(16 << 30), Some(100_000_000), 1 << 30), (Some(8 * 3 * t), Some(0), 0)]
    {
        assert_eq!(
            beside(31, limit, used, room),
            fit(31, limit, used, room).min(READ_THREADS_MOST),
            "a read is the rule held to {READ_THREADS_MOST}"
        );
    }
    // In this process (no address-space limit), the count is the one asked for, held to the range.
    if par::address_space_limit().is_none() {
        assert_eq!(threads_fit(31, u64::MAX), 31);
        assert_eq!(threads_fit(0, 0), 1);
        assert_eq!(threads_fit(500, 0), par::MAX_THREADS);
    }
}

#[test]
fn the_address_space_in_use_is_read_from_the_text_of_the_systems_status() {
    assert_eq!(size_in("Name:\tx\nVmPeak:\t  5000 kB\nVmSize:\t  4096 kB\nVmLck:\t0 kB\n"), Some(4_194_304));
    assert_eq!(size_in("VmSize: many kB"), None);
    assert_eq!(size_in("Name: x"), None);
    assert_eq!(size_in("VmSize: 18446744073709551615 kB"), None);
}
