use super::*;

/// Bytes that deflate to about their own size.
pub(super) fn noise(len: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as u8
        })
        .collect()
}

/// The reader's rule at its edge: an entry of `MAX_RATIO` times what it is compressed to is read, one byte more is not (and nothing overflows).
#[test]
fn the_ratio_the_reader_reads_is_the_one_the_writer_keeps_to_at_its_edge() {
    let ratio = usize::try_from(MAX_RATIO).unwrap_or(usize::MAX);
    for compressed in [1usize, 2, 17, 1_000, 65_536] {
        assert!(readable_ratio(ratio * compressed, compressed), "exactly {MAX_RATIO} times {compressed}");
        assert!(!readable_ratio(ratio * compressed + 1, compressed), "one byte more than {MAX_RATIO} times {compressed}");
        assert!(readable_ratio(compressed, compressed), "stored: a ratio of one");
    }
    assert!(readable_ratio(0, 0), "nothing from nothing");
    assert!(!readable_ratio(1, 0), "something from nothing is no ratio");
    assert!(readable_ratio(usize::MAX, usize::MAX));
    assert!(!readable_ratio(usize::MAX, 1));
}

#[test]
fn an_output_past_the_room_is_refused_as_it_grows_and_one_within_it_is_given() {
    let data = noise(4_000);
    let whole = deflate(&data).map(|d| d.len()).unwrap_or(0);
    assert!(whole > 3_000, "noise does not deflate: {whole}");
    assert_eq!(deflate_within(&data, whole).map(|d| d.len()).ok(), Some(whole), "room for exactly the output");
    assert_eq!(deflate_within(&data, whole - 1).err().map(|e| e.class()), Some("package_too_large"), "one byte less");
    assert_eq!(deflate_within(&data, 100).err().map(|e| e.class()), Some("package_too_large"));
    // The sink's growth is the eighth of what it holds, and a write's own size when that is more.
    let mut sink = Sink::new(usize::MAX);
    assert_eq!(sink.write(&[1; 100]).ok(), Some(100));
    assert!(sink.out.capacity() >= 100 && sink.out.capacity() < 200, "{}", sink.out.capacity());
    assert_eq!(sink.write(&[2; 10]).ok(), Some(10));
    assert_eq!(sink.out.len(), 110);
    // Exactly the eighth of the 100 it held (12), by `try_reserve_exact`: the doubling a `Vec` makes by itself would hold 200.
    assert_eq!(sink.out.capacity(), 112);
    // A write that fits in what is free grows nothing; the first that does not grows it by the eighth of what it holds (14 of 112).
    assert_eq!(sink.write(&[3; 2]).ok(), Some(2));
    assert_eq!(sink.out.capacity(), 112, "a write that fits reserves nothing");
    assert_eq!(sink.write(&[4; 1]).ok(), Some(1));
    assert_eq!(sink.out.capacity(), 112 + 14);
    // And a write bigger than the eighth grows it by its own size.
    assert_eq!(sink.write(&[5; 100]).ok(), Some(100));
    assert_eq!(sink.out.len(), 213);
    assert_eq!(sink.out.capacity(), 213);
    assert_eq!(sink.stopped.get(), Stopped::No);
}

#[test]
fn a_worker_that_panics_is_an_error_in_the_place_of_its_entry_and_nothing_after_it_is_written() {
    // The compressor of one entry panics on a worker; the writer says so as an error of its own (zip_corrupt, in words), the entry before it is written, and no thread of
    // the process is left behind (the scope joined them, or this test would not end).
    let big = noise(200_000);
    let items = [
        Add { name: "a.bin", data: &big, how: Pack::Smallest },
        Add { name: "b.bin", data: &big, how: Pack::Smallest },
        Add { name: "c.bin", data: &big, how: Pack::Smallest },
        Add { name: "d.bin", data: &big, how: Pack::Smallest },
    ];
    crate::fault::arm_pack_panic(Some("b.bin"));
    for threads in [2, 7, 31] {
        let mut writer = ArchiveWriter::new();
        let error = writer.add_many(&items, Workers::new(threads)).err();
        assert!(
            matches!(&error, Some(ContainerError::ZipCorrupt { detail }) if detail.contains("could not be compressed")),
            "{threads} threads: {error:?}"
        );
        assert_eq!(writer.len(), 1, "{threads} threads: the entry before it is written and none after it");
    }
    crate::fault::arm_pack_panic(None);
}
