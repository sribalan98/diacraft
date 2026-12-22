use super::*;

#[test]
fn the_total_of_the_work_is_the_sum_of_its_units_and_saturates() {
    let work = ReadWork {
        sniff_bytes: 1,
        xml_bytes: 2,
        xml_events: 3,
        base64_chars: 4,
        inflated: 5,
        uri_bytes: 6,
        clean_bytes: 7,
        pages: 8,
        tree_nodes: 9,
        cells: 10,
        json_bytes: 11,
        style_bytes: 12,
        style_pieces: 13,
        label_steps: 14,
        model_cells: 15,
        model_items: 16,
        name_tries: 17,
        image_bytes: 18,
    };
    assert_eq!(work.total(), 171);
    let big = ReadWork { inflated: u64::MAX, pages: 5, ..ReadWork::default() };
    assert_eq!(big.total(), u64::MAX);
}
