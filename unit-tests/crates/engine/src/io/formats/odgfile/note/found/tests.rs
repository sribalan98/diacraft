use super::*;

#[test]
fn the_words_count_each_kind_and_say_one_and_many() {
    let found = Found { cross_shape_formulas: 1, shape_data: 2, ..Found::default() };
    assert_eq!(parts(&found), "1 shape with a formula that reads another shape, 2 shapes with data rows");
    let one = Found { shape_data: 1, ..Found::default() };
    assert_eq!(parts(&one), "1 shape with data rows");
    assert_eq!(note(&Found::default()), None, "nothing found, no note");
    let note = note(&found).unwrap();
    assert_eq!(note["class"], CLASS);
    assert!(note["words"].as_str().unwrap().contains("renumbers shape ids, glue points and style names, and recomputes connector routes"), "{note}");
    assert_eq!((note["cross_shape_formulas"].as_u64(), note["shape_data"].as_u64()), (Some(1), Some(2)));
    assert!(note.get("master_links").is_none(), "a master link is no trigger: {note}");
    let stopped = Found { shape_data: 1, stopped: true, ..Found::default() };
    assert!(self::note(&stopped).unwrap()["words"].as_str().unwrap().contains("perhaps more"));
}

/// Each kind alone is enough for there to be a note, and a kind that is not there is not said (the survivors of the mutation run: a count of zero said as "0 shapes").
#[test]
fn each_kind_alone_makes_a_note_and_says_only_itself() {
    for (found, words) in [
        (Found { cross_shape_formulas: 1, ..Found::default() }, "1 shape with a formula that reads another shape"),
        (Found { shape_data: 2, ..Found::default() }, "2 shapes with data rows"),
    ] {
        assert!(found.any(), "{found:?}");
        assert_eq!(parts(&found), words);
        let said = note(&found).unwrap();
        assert!(said["words"].as_str().unwrap().contains(&format!("drop: {words}. ")), "{said}");
    }
    assert!(!Found::default().any());
}
