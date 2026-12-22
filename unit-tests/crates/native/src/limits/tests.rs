use diacraft_container::zip::{ArchiveWriter, Method};

use super::*;

/// A package of `entries` stored entries of one byte each, and a comment of `comment` bytes after its end record.
fn archive(entries: usize, comment: usize) -> Vec<u8> {
    let mut w = ArchiveWriter::new();
    for i in 0..entries {
        w.add(&format!("e{i}"), b"x", Method::Stored).unwrap();
    }
    let mut bytes = w.finish().unwrap();
    if comment > 0 {
        // The comment's length is the last two bytes of the end record, which stood at the end of the file.
        let at = bytes.len() - 2;
        bytes[at..].copy_from_slice(&u16::try_from(comment).unwrap().to_le_bytes());
        bytes.extend(std::iter::repeat_n(b'c', comment));
    }
    bytes
}

#[test]
fn the_directory_is_charged_by_the_rows_the_container_counts_and_by_the_file_without_one() {
    let container = diacraft_container::Limits::default();
    let small = archive(5, 0);
    assert!(directory_bytes(&small, &container) < 20_000, "five entries: {}", directory_bytes(&small, &container));
    // The same count in a file of 5 MB of stored bytes: the rows are still five.
    let mut w = ArchiveWriter::new();
    w.add("big", &vec![7u8; 5 << 20], Method::Stored).unwrap();
    for i in 0..4 {
        w.add(&format!("e{i}"), b"x", Method::Stored).unwrap();
    }
    let big = w.finish().unwrap();
    assert!(directory_bytes(&big, &container) < 20_000, "{}", directory_bytes(&big, &container));
    // A count that lies (60,000 in a file that cannot hold them) is refused by the container, and the charge is the most a file of that size could hold.
    let mut lying = archive(2, 0);
    let at = lying.len() - 22 + 10;
    lying[at..at + 2].copy_from_slice(&60_000u16.to_le_bytes());
    assert!(directory_bytes(&lying, &container) < directory_bytes(&vec![0u8; 5 << 20], &container) / 100);
    // No record: the most the file could hold, which for a file of 5 MB is more than a hundred thousand rows.
    let none = directory_bytes(&vec![0u8; 5 << 20], &container);
    assert!(none > 10 << 20, "{none}");
    // More entries cost more, and the cost is the rows' (32 bytes and an entry each, and the names).
    let (ten, fifty) = (directory_bytes(&archive(10, 0), &container), directory_bytes(&archive(50, 0), &container));
    assert!(fifty > 4 * ten && fifty < 6 * ten, "{ten} and {fifty}");
    // The least the rows come to: 32 bytes of range and flag, and the entry, for each.
    assert!(ten > 10 * (32 + std::mem::size_of::<Entry>() as u64), "{ten}");
}

#[test]
fn the_pools_are_the_opens_own_until_the_memory_is_short_and_then_each_is_shrunk_in_proportion() {
    let bytes = archive(3, 0);
    let len = bytes.len() as u64;
    let dir = directory_bytes(&bytes, &diacraft_container::Limits::default());
    // What is taken out of the room before the pools are shared: the document part's tree up to what no pool counts, at the pool of a room that holds them all.
    let tree = document_tree_bytes(OPEN_TREE_ITEMS);
    let open = Budget::for_open(&diacraft_container::Limits::default());
    let wanted = OPEN_TREE_ITEMS * TREE_ITEM_BYTES + 2 * OPEN_PART_BYTES + open.blob_bytes + open.bytes;
    // Room for all four pools exactly: they are the open's own.
    let whole = pools(&Limits { max_memory: len + dir + tree + wanted, ..Limits::default() }, &bytes).unwrap();
    assert_eq!(
        (whole.tree_items, whole.part_bytes, whole.blob_bytes, whole.model_bytes),
        (OPEN_TREE_ITEMS, OPEN_PART_BYTES, open.blob_bytes, open.bytes)
    );
    assert_eq!(whole.items, open.items);
    // One byte less, and the file and the directory are what is taken first: every pool is its share of the room.
    let short = pools(&Limits { max_memory: len + dir + tree + wanted - 1, ..Limits::default() }, &bytes).unwrap();
    assert!(
        short.tree_items < OPEN_TREE_ITEMS
            && short.blob_bytes < open.blob_bytes
            && short.model_bytes < open.bytes
            && short.part_bytes < OPEN_PART_BYTES
    );
    // Without the directory taken the memory would have been enough: it is taken.
    let no_dir = pools(&Limits { max_memory: len + wanted, ..Limits::default() }, &bytes).unwrap();
    assert!(no_dir.blob_bytes < open.blob_bytes, "the directory is part of what is taken first");
    // Half the room: each pool is half of the open's, to the byte (a share is the pool's size times the room over what the pools want).
    let room = wanted / 2;
    let half = pools(&Limits { max_memory: len + dir + tree + room, ..Limits::default() }, &bytes).unwrap();
    let share = |pool: u64| u64::try_from(u128::from(pool) * u128::from(room) / u128::from(wanted)).unwrap();
    assert_eq!(half.tree_items, share(OPEN_TREE_ITEMS));
    assert_eq!(half.part_bytes, share(OPEN_PART_BYTES));
    assert_eq!(half.blob_bytes, share(open.blob_bytes));
    assert_eq!(half.model_bytes, share(open.bytes));
    // The pools sum to the room (each rounded down) and not more.
    assert!(half.tree_items * TREE_ITEM_BYTES + 2 * half.part_bytes + half.blob_bytes + half.model_bytes <= room);
    // No room at all, or none beside the file and the directory: refused in words.
    for memory in [0, len, len + dir] {
        let error = pools(&Limits { max_memory: memory, ..Limits::default() }, &bytes).unwrap_err();
        assert_eq!(error.class(), "too_large", "{memory}");
        assert!(error.to_string().contains("memory"), "{error}");
    }
    assert!(pools(&Limits { max_memory: len + dir + 1, ..Limits::default() }, &bytes).is_ok());
    // The caps of the container narrow the pools before the memory does.
    let mut small = Limits::default();
    small.container.xml.max_nodes = 1_000;
    small.container.max_part_bytes = 10_000;
    let pools_small = pools(&small, &bytes).unwrap();
    assert_eq!((pools_small.tree_items, pools_small.part_bytes), (1_000, 10_000));
}

/// [`MAX_MEMORY`] counts the document part's tree beside the four pools ([`OPEN_WORST_BYTES`]), so `pools` takes the tree out of the room before it
/// shares the rest. With the whole room shared out among the four, a read short of memory would hold the tree (41 MB) **beside** a budget already
/// spent: up to `max_memory` and 41 MB more. What a read holds is counted here from the pools themselves (the file, the directory, the four pools and
/// the tree the pool of items allows), at the crate's default and at every budget below it that leaves any room, and is never more than the memory
/// the read was given.
#[test]
fn a_read_holds_no_more_than_the_memory_it_is_given_the_document_parts_tree_beside_the_pools_included() {
    let bytes = archive(3, 0);
    let taken = bytes.len() as u64 + directory_bytes(&bytes, &diacraft_container::Limits::default());
    let mut short = 0;
    for memory in [
        MAX_MEMORY,
        MAX_MEMORY - 1,
        // The budget of a process that holds a drawing already, and of a small machine.
        2_600_000_000,
        2_000_000_000,
        1 << 30,
        600 << 20,
        300 << 20,
        100 << 20,
        50 << 20,
        10 << 20,
    ] {
        let limits = Limits { max_memory: memory, ..Limits::default() };
        let Ok(p) = pools(&limits, &bytes) else { continue };
        let tree = p.tree_items.min(OPEN_DOCUMENT_FREE_ITEMS) * TREE_ITEM_BYTES;
        let held = taken + p.tree_items * TREE_ITEM_BYTES + 2 * p.part_bytes + p.blob_bytes + p.model_bytes + tree;
        assert!(held <= memory, "a read of {memory} bytes holds {held}, {} more", held - memory);
        assert_eq!(limits.read_peak(&bytes).unwrap(), held, "{memory}: the figure the engine asks for is the sum");
        if p.tree_items < OPEN_TREE_ITEMS {
            short += 1;
        }
    }
    assert!(short >= 5, "the budgets that are short of memory, where the pools were shared out of all of it: {short}");
    // At the default the pools are the open's own and the tree is beside them, within the memory.
    let default = Limits::default();
    let own = pools(&default, &bytes).unwrap();
    assert_eq!(own.tree_items, OPEN_TREE_ITEMS);
    assert!(default.read_peak(&bytes).unwrap() <= MAX_MEMORY);
    // No room beside the file, the directory and the tree: refused, as a read refuses it, and no peak is made of it.
    let none = Limits { max_memory: taken, ..Limits::default() };
    assert_eq!(none.read_peak(&bytes).unwrap_err().class(), "too_large");
}

#[test]
fn the_save_budget_is_what_the_process_leaves_less_the_codecs_room() {
    let free = Limits::for_save(0).unwrap();
    // The tree in hand is a child of a part, which may be more than a tree of an open: room is taken for the most it may have.
    assert_eq!(free.max_memory, MAX_MEMORY - (save_child_items(0) * TREE_ITEM_BYTES + SECTION_STREAM_BYTES + OPEN_PART_BYTES));
    assert!(save_child_items(0) > save_tree_items(0));
    let held = 3u64 << 29;
    let tight = Limits::for_save(held).unwrap();
    assert_eq!(tight.max_memory, MAX_MEMORY - held - (save_child_items(held) * TREE_ITEM_BYTES + SECTION_STREAM_BYTES + OPEN_PART_BYTES));
    assert_eq!(tight.container.xml.max_nodes as u64, save_tree_items(held));
    assert_eq!(Limits::for_save(u64::MAX).unwrap_err().class(), "too_large");
    // Where the tree fits and the package has no room: refused as well.
    let almost = MAX_MEMORY - 1_000;
    assert!(Limits::for_save(almost).is_err());
}

/// A package of `entries` stored entries of one byte each.
fn many(entries: usize) -> Vec<u8> {
    let mut w = ArchiveWriter::new();
    for i in 0..entries {
        w.add(&format!("e{i}"), b"x", Method::Stored).unwrap();
    }
    w.finish().unwrap()
}

#[test]
fn a_second_end_record_in_the_comment_does_not_lower_the_charge_of_a_directory_of_fifty_thousand_rows() {
    // The automated scan's finding: a rule for where the end record stands that is not the container's can be given a signature in the comment, ahead of the real directory, that
    // counts three rows. The charge is made from the count the container reads the file by, and covers all 50,000.
    let container = diacraft_container::Limits::default();
    let clean = many(50_000);
    let charged = directory_bytes(&clean, &container);
    assert!(charged > 10 << 20, "50,000 rows: {charged}");
    // A comment that holds the signature of an end record that counts three rows, and does not end where the file does.
    let mut fake = vec![0x50, 0x4B, 0x05, 0x06, 0, 0, 0, 0, 3, 0, 3, 0, 46, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF];
    fake.extend_from_slice(b" the rest of the comment");
    let mut with_comment = clean.clone();
    let at = with_comment.len() - 2;
    with_comment[at..].copy_from_slice(&u16::try_from(fake.len()).unwrap().to_le_bytes());
    with_comment.extend_from_slice(&fake);
    assert_eq!(diacraft_container::zip::Archive::read(&with_comment, &container).unwrap().entries().len(), 50_000, "the container reads all of them");
    let covered = |bytes: &[u8]| {
        let got = directory_bytes(bytes, &container);
        // The file is longer by the comment, and the names are in the file: the charge is the clean file's and a little more, never a charge for three rows.
        assert!(got >= charged && got < charged + 400_000, "{got} against {charged}");
    };
    covered(&with_comment);
    // The same in a file whose real record is behind a long comment of fake ones.
    let mut crowded = clean.clone();
    let at = crowded.len() - 2;
    let comment: Vec<u8> = fake.iter().copied().cycle().take(60_000).collect();
    crowded[at..].copy_from_slice(&u16::try_from(comment.len()).unwrap().to_le_bytes());
    crowded.extend_from_slice(&comment);
    covered(&crowded);
    // A read of such a file through `pools` takes the directory out of the room as the container counts it: 5 MB beside the file is not room for the directory of 50,000 rows.
    let limits = Limits { max_memory: crowded.len() as u64 + 5_000_000, ..Limits::default() };
    assert!(pools(&limits, &crowded).is_err(), "no room is left for the pools beside the file and its directory");
}
