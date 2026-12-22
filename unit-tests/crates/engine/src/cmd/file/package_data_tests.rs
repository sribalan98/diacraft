/// A save that cannot read the file it stands on again says so in words and writes nothing: a file that does not read, and a room that is not there. A drawing that stands on no
/// `.odg` is not asked for any.
#[test]
fn a_file_that_cannot_be_read_again_refuses_the_save_in_words_and_a_drawing_of_no_odg_asks_for_nothing() {
    use crate::file::OpenFile;
    use crate::odgfile::{OdgState, file_package_data, no_room_words};
    let odg =
        |bytes: &[u8]| OpenFile::new(std::path::Path::new("a.odg"), bytes.to_vec()).with_odg(OdgState::new(diacraft_odg::ShapeIndex::default()));
    let words = file_package_data(&odg(b"not a package")).unwrap_err();
    assert!(words.starts_with("the drawing could not be saved: the file it was opened from cannot be read again: "), "{words}");
    assert!(words.len() < 400);
    assert!(matches!(file_package_data(&OpenFile::new(std::path::Path::new("a.vsdx"), b"x".to_vec())), Ok(None)), "a file that is no `.odg`");
    assert!(no_room_words(1_000, 1_000).is_none() && no_room_words(0, 0).is_none(), "what fits is read");
    let words = no_room_words(3 << 30, 1 << 30).expect("three gigabytes in one");
    assert!(words.contains("3072 MiB") && words.contains("1024 MiB") && words.ends_with("Nothing was written"), "{words}");
    assert!(no_room_words(u64::MAX, 0).is_some() && no_room_words(1, 0).is_some());
}
