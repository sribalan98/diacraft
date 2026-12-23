use super::support::{object_shape, page_file, shown, through, whole};

#[test]
fn two_shapes_that_share_one_embedded_object_both_show_it_after_an_odg_file() {
    let shapes = format!("{}{}", object_shape(8, 2, "rId1"), object_shape(9, 6, "rId1"));
    let written = through(&page_file(&shapes), &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8), whole("Page-1", 9)]);
}

#[test]
fn two_shapes_that_share_one_embedded_object_both_show_it_after_an_odg_file_and_a_diacraft_file() {
    let shapes = format!("{}{}", object_shape(8, 2, "rId1"), object_shape(9, 6, "rId1"));
    let written = through(&page_file(&shapes), &["odg", "diacraft"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8), whole("Page-1", 9)]);
}
