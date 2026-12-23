use super::support::{object_shape, page_file_shown_by, shown, through, whole};

/// A metafile as small as the format allows: its header record and its end record.
fn metafile() -> Vec<u8> {
    // EMR_HEADER: type, size, bounds, frame, signature " EMF", version, size of the file, records, handles, description, palette, device and millimetres.
    let header = [1u32, 88, 0, 0, 1000, 1000, 0, 0, 2540, 2540, 0x464D_4520, 0x0001_0000, 108, 2, 1, 0, 0, 0, 1000, 1000, 254, 254];
    // EMR_EOF: type, size, no palette entries, their offset, the size again.
    let end = [14u32, 20, 0, 16, 20];
    header.iter().chain(&end).flat_map(|word| word.to_le_bytes()).collect()
}

#[test]
fn an_embedded_object_that_a_metafile_stands_in_for_comes_back_through_an_odg_file() {
    let start = page_file_shown_by(&object_shape(8, 4, "rId1"), "emf", "image/x-emf", metafile());
    let written = through(&start, &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8)]);
}
