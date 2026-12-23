use super::support::{object_shape, page_file, shown, through, whole};

#[test]
fn an_embedded_object_of_a_diacraft_file_comes_back_through_an_odg_file() {
    let written = through(&page_file(&object_shape(8, 4, "rId1")), &["diacraft", "odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8)]);
}

#[test]
fn an_embedded_object_of_an_odg_file_saved_as_diacraft_comes_back_in_a_vsdx_file() {
    let written = through(&page_file(&object_shape(8, 4, "rId1")), &["odg", "diacraft"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8)]);
}
