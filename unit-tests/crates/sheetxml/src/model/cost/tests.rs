use super::*;

/// A node of the map that holds the cells of one place: eleven keys and eleven values, and a parent pointer and two counts (the standard library's layout),
/// as the allocator hands it out.
const CELLS_LEAF_BYTES: u64 =
    chunk(((11 * (std::mem::size_of::<diacraft_doc::CellName>() + std::mem::size_of::<diacraft_doc::Cell>()) + 12).div_ceil(8)) * 8) as u64;

/// An inner node of that map: a leaf and twelve edges.
const CELLS_INNER_BYTES: u64 =
    chunk(((11 * (std::mem::size_of::<diacraft_doc::CellName>() + std::mem::size_of::<diacraft_doc::Cell>()) + 12).div_ceil(8)) * 8 + 12 * 8) as u64;

#[test]
fn the_figures_a_reader_charges_at_least_are_the_tables() {
    assert_eq!((element_bytes(el::PAGE), element_bytes(el::SHEET)), (PAGE_ELEMENT_BYTES, SHEET_ELEMENT_BYTES));
}

#[test]
fn the_allocators_chunk_is_the_request_and_eight_rounded_up_to_sixteen_and_never_under_thirty_two() {
    for (request, chunk_of) in [(0usize, 32usize), (1, 32), (8, 32), (24, 32), (25, 48), (40, 48), (41, 64), (1160, 1168), (1256, 1264)] {
        assert_eq!(chunk(request), chunk_of, "a request of {request} bytes");
    }
}

#[test]
fn the_law_is_the_request_an_eighth_of_it_and_twenty_four_rounded_up_to_sixteen() {
    for (request, held) in [(0usize, 32usize), (8, 48), (16, 48), (24, 64), (25, 64), (1160, 1344), (1256, 1440)] {
        assert_eq!(law_bytes(request), held, "a request of {request} bytes");
    }
    for n in 0..5_000 {
        let held = law_bytes(n);
        assert!(held >= n + n / 8 + 24 && held < n + n / 8 + 40 && held.is_multiple_of(16), "{n}: {held}");
    }
    // The decoder's nodes of cells are at the law, never under glibc's chunk of them.
    const { assert!(MODEL_CELLS_LEAF_BYTES >= CELLS_LEAF_BYTES && MODEL_CELLS_INNER_BYTES >= CELLS_INNER_BYTES) };
    assert_eq!(cells_bytes(1), MODEL_CELLS_LEAF_BYTES);
    assert!(law_bytes(usize::MAX) > 0, "a size that cannot be held does not wrap");
}

#[test]
fn text_is_charged_nine_eighths_of_its_length_rounded_up() {
    for (len, charged) in [(0usize, 0u64), (1, 2), (7, 8), (8, 9), (9, 11), (16, 18), (17, 20), (1024, 1152), (10_240, 11_520)] {
        assert_eq!(text_bytes(len), charged, "{len} bytes");
    }
    for len in 0..5_000usize {
        let charged = text_bytes(len);
        let at_least = (len as u64 * 9).div_ceil(8);
        assert_eq!(charged, at_least, "{len}: nine eighths, rounded up");
    }
    assert_eq!(text_bytes(usize::MAX), u64::MAX, "a length that cannot be held does not wrap");
}

#[test]
fn a_formulas_tree_holds_its_strings_and_names_again_and_never_more_than_its_text() {
    let tree = |text: &str| tree_text_bytes(&diacraft_formula::parse(text));
    // One string: its tree holds the string (the quotes are the source's), and a quote written twice is one.
    assert_eq!(tree("\"abcdef\""), 6);
    assert_eq!(tree("\"a\"\"b\""), 3);
    // Names of references, calls and their qualifiers, an index by name, a GUID and a currency code.
    assert_eq!(tree("Width*0.5"), 5);
    assert_eq!(tree("Prop.Cost.Value"), 13);
    assert_eq!(tree("Sheet.5!Width+IF(TRUE,\"xy\",3)"), "Sheet".len() + "5".len() + "Width".len() + "IF".len() + "xy".len());
    assert_eq!(tree("Pages[Site]!PinX"), "Pages".len() + "Site".len() + "PinX".len());
    assert_eq!(tree("USE({01234567-89AB-CDEF-0123-456789ABCDEF})"), "USE".len() + 38);
    assert_eq!(tree("12.5USD"), 3);
    // Numbers, colours and operators hold no string, and a text that does not parse holds none.
    assert_eq!(tree("1+2*#FF0000-30%"), 0);
    assert_eq!(tree("\"never closed"), 0);
    for text in ["\"abcdef\"", "Sheet.5!Width+IF(TRUE,\"xy\",3)", "LISTSHEETREF(2)!Width", "a+b+c+d"] {
        assert!(tree(text) <= text.len(), "{text}");
    }
}

#[test]
fn a_vector_holds_room_for_four_after_its_first_push_and_twice_as_much_each_time_it_is_full() {
    assert_eq!(vec_bytes(0, 56), 0);
    for n in 1..=4 {
        assert_eq!(vec_bytes(n, 56), chunk(4 * 56) as u64, "{n} entries");
    }
    assert_eq!(vec_bytes(5, 56), chunk(8 * 56) as u64);
    assert_eq!(vec_bytes(8, 56), chunk(8 * 56) as u64);
    assert_eq!(vec_bytes(9, 56), chunk(16 * 56) as u64);
    assert_eq!(vec_bytes(1_000_000, 8), chunk(1_048_576 * 8) as u64);
    // A count that cannot be held does not wrap.
    assert!(vec_bytes(usize::MAX, 56) > 0);
    assert!(vec_bytes(usize::MAX / 2 + 1, usize::MAX) > 0);
}

#[test]
fn a_push_adds_the_growth_of_the_vector_and_the_header_at_the_first() {
    assert_eq!(push_bytes(0, 64), vec_bytes(1, 64) + LIST_HEADER_BYTES);
    assert_eq!(LIST_HEADER_BYTES, chunk(16 + 24) as u64);
    for have in 1..40 {
        assert_eq!(push_bytes(have, 64), vec_bytes(have + 1, 64) - vec_bytes(have, 64), "{have} entries");
    }
    assert_eq!(push_bytes(3, 64), 0, "the fourth fits");
    assert_eq!(push_bytes(4, 64), chunk(8 * 64) as u64 - chunk(4 * 64) as u64, "the fifth doubles it");
}
