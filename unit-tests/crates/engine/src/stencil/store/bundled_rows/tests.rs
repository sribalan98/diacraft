use super::*;

#[test]
fn the_bundled_stencils_have_their_ids_titles_and_folders() {
    let ids: Vec<&str> = rows().iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", "residential-electrical-clipart"]
    );
    let titles: Vec<&str> = rows().iter().take(5).map(|b| b.title).collect();
    assert_eq!(titles, ["Flowers", "Field and Fibre Crops", "Kitchen Garden", "Vegetables", "Fruit"]);
    assert_eq!(rows().iter().take(5).map(|b| b.masters).collect::<Vec<_>>(), [13, 16, 92, 103, 26]);
    for row in rows() {
        assert_eq!(find(&format!("  {}  ", row.id.to_uppercase())).map(|b| b.id), Some(row.id));
        assert!(!crate::stencil::stencils().iter().any(|s| s.id == row.id || s.name == row.title), "{}: its id and title are its own", row.id);
        // Nor a title a built-in family keeps for a stencil of its own.
        assert!([row.id, row.title].iter().all(|key| crate::stencil::find_stencil(key).is_none()), "{}: no built-in stencil is meant by it", row.id);
        assert_eq!(rows().iter().filter(|other| other.title == row.title).count(), 1, "{}", row.id);
    }
    assert!(find("no-such").is_none() && find(&"x".repeat(MAX_ID_BYTES + 1)).is_none());
}

#[test]
fn every_bundled_row_is_the_file_the_generator_holds_with_the_masters_the_row_says() {
    use crate::stencil::files::BUNDLED_SOURCES;
    assert_eq!(rows().iter().map(|r| r.id).collect::<Vec<_>>(), BUNDLED_SOURCES.iter().map(|s| s.id).collect::<Vec<_>>());
    for (row, source) in rows().iter().zip(BUNDLED_SOURCES.iter()) {
        let read = crate::nativefile::read_native(source.bytes, &diacraft_native::Limits::default()).unwrap();
        assert_eq!(read.opened.kind, diacraft_native::Kind::Stencil, "{}", row.id);
        assert_eq!(read.doc.masters.len(), row.masters, "{}: the index says how many masters its file holds", row.id);
        assert_eq!((row.title, row.folder.id), (source.title, source.folder.id), "{}", row.id);
    }
}
