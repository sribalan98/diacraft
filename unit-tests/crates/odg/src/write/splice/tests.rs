use super::*;

fn run(source: &str, build: impl FnOnce(&mut Splicer<'_>)) -> String {
    let mut s = Splicer::new(source.as_bytes());
    build(&mut s);
    let mut work = WriteWork::default();
    String::from_utf8(s.apply(&mut work, &Limits::default()).unwrap()).unwrap()
}

#[test]
fn a_partial_plan_is_never_returned_by_an_optional_splice() {
    let limits = Limits::default();
    let mut work = WriteWork::default();
    assert!(Splicer::new(b"abc").apply_if_changed(&mut work, &limits).unwrap().is_none());

    let mut splice = Splicer::new(b"abc");
    splice.remove(0, 1);
    crate::fault::arm_refuse_next_edit(true);
    splice.remove(1, 2);
    assert!(matches!(splice.apply_if_changed(&mut work, &limits), Err(WriteError::Limit { what: "memory for the edits to a part", max: 1 })));
    assert_eq!(work.bytes_copied, 0);
}

#[test]
fn edits_are_applied_in_the_order_of_their_place_and_the_rest_is_copied() {
    let out = run("0123456789", |s| {
        s.replace(6, 8, "XY".to_owned());
        s.remove(1, 3);
        s.insert(10, "!".to_owned());
        s.insert(0, "<".to_owned());
        s.insert(0, "<".to_owned());
    });
    assert_eq!(out, "<<0345XY89!");
}

/// A prefix is declared on a tag once, however many edits of the tag ask; the same prefix on another tag, and another prefix on the same one, are each declared.
#[test]
fn a_prefix_is_declared_on_a_start_tag_once_however_many_edits_ask_for_it() {
    let out = run("<a/><b/>", |s| {
        assert!(s.declare(0, 2, "p1", "urn:p"), "the first asks");
        assert!(!s.declare(0, 2, "p1", "urn:p"), "the second finds it made");
        assert!(s.declare(0, 2, "q1", "urn:q"), "another prefix on the same tag");
        assert!(s.declare(4, 6, "p1", "urn:p"), "the same prefix on another tag, a nested scope's own");
        assert!(!s.declare(4, 6, "p1", "urn:p"));
    });
    assert_eq!(out, "<a xmlns:p1=\"urn:p\" xmlns:q1=\"urn:q\"/><b xmlns:p1=\"urn:p\"/>");
}

#[test]
fn declarations_the_writer_made_as_text_are_found_in_it_and_merged_once_by_prefix() {
    let a = " xmlns:svg1=\"urn:s\" xmlns:draw1=\"urn:d\"";
    assert_eq!(declarations_of(a), Some(vec![("svg1", "urn:s"), ("draw1", "urn:d")]));
    assert_eq!(declarations_of(""), Some(Vec::new()));
    for bad in ["x", " xmlns:=\"u\"", " xmlns:p", " xmlns:p=\"u", " xmlns:p=\"u\"x", "xmlns:p=\"u\"", " xmlns:p=\"u&amp;\"", " xmlns:a b=\"u\""] {
        assert_eq!(declarations_of(bad), None, "{bad:?}");
    }
    assert_eq!(
        merged_declarations(a, " xmlns:svg1=\"urn:s\" xmlns:text1=\"urn:t\""),
        " xmlns:svg1=\"urn:s\" xmlns:draw1=\"urn:d\" xmlns:text1=\"urn:t\""
    );
    assert_eq!(merged_declarations("", a), a);
    assert_eq!(merged_declarations(a, ""), a);
    assert_eq!(merged_declarations(a, "junk"), format!("{a}junk"), "text that is no declarations is put as it is");
    let out = run("<a/>", |s| s.declare_text(0, 2, &format!("{a} xmlns:svg1=\"urn:s\"")));
    assert_eq!(out, "<a xmlns:svg1=\"urn:s\" xmlns:draw1=\"urn:d\"/>");
    let out = run("<a/>", |s| s.declare_text(0, 2, "junk"));
    assert_eq!(out, "<ajunk/>");
}

#[test]
fn an_insertion_that_is_first_goes_before_the_others_at_its_place() {
    let out = run("0123", |s| {
        s.insert(2, "a".to_owned());
        s.insert(2, "b".to_owned());
        s.insert_first(2, "F".to_owned());
        s.insert_first(2, "G".to_owned());
        s.insert(0, "<".to_owned());
    });
    assert_eq!(out, "<01FGab23", "the first ones in the order they were made, then the rest in theirs");
}

#[test]
fn a_unit_moves_with_the_edits_made_inside_it() {
    // Units `[a]` at 1..4 and `[b]` at 4..7: `[a]` goes after `[b]`, and an edit inside `[a]` goes with it.
    let out = run("<[a][b]>", |s| {
        s.replace(2, 3, "A".to_owned());
        s.move_unit((1, 4), 7);
    });
    assert_eq!(out, "<[b][A]>");
    // An edit at the edge of the unit is another place's: one at its end stays where the unit was, one at its start does as well.
    let out = run("<[a][b]>", |s| {
        s.insert(4, "!".to_owned());
        s.insert(1, "?".to_owned());
        s.move_unit((1, 4), 7);
    });
    assert_eq!(out, "<?![b][a]>");
    // A unit inside a unit that moves, moved as well.
    let out = run("<{[a][b]}[c]>", |s| {
        s.move_unit((2, 5), 8);
        s.move_unit((1, 9), 12);
    });
    assert_eq!(out, "<[c]{[b][a]}>");
}

/// A replacement that starts at a moved unit's first byte travels with it; a unit dropped takes the edits inside it with it, but for the units moved out of it.
#[test]
fn a_unit_moves_with_a_replacement_of_its_first_bytes_and_a_dropped_unit_lets_units_move_out_of_it() {
    let out = run("<[a][b]>", |s| {
        s.replace(1, 4, "{A}".to_owned());
        s.move_unit((1, 4), 7);
    });
    assert_eq!(out, "<[b]{A}>");
    let out = run("0123456789", |s| {
        s.replace(5, 6, "F".to_owned());
        s.remove(7, 8);
        s.move_unit((4, 6), 0);
        s.drop_unit((3, 9));
    });
    assert_eq!(out, "4F0129", "the unit 4..6 moved out with its edit, the rest of 3..9 and the edit of it went");
}

#[test]
fn overlapping_edits_and_edits_outside_the_part_are_refused() {
    let refused = |build: &dyn Fn(&mut Splicer<'_>)| {
        let mut s = Splicer::new(b"0123456789");
        build(&mut s);
        s.apply(&mut WriteWork::default(), &Limits::default()).is_err()
    };
    assert!(refused(&|s| {
        s.replace(1, 5, String::new());
        s.replace(3, 6, String::new());
    }));
    assert!(refused(&|s| {
        s.remove(1, 5);
        s.insert(3, "x".to_owned());
    }));
    assert!(refused(&|s| s.remove(8, 12)));
}

#[test]
fn the_edits_to_a_part_are_held_to_the_cap_at_exactly_the_cap() {
    let with = |cap: usize| {
        let mut s = Splicer::new(b"0123456789");
        s.replace(0, 1, "a".to_owned());
        s.replace(2, 3, "b".to_owned());
        s.insert(5, "c".to_owned());
        let mut work = WriteWork::default();
        let result = s.apply(&mut work, &Limits { max_write_edits: cap, ..Limits::default() });
        (result.map(|bytes| bytes.len()), work.edits)
    };
    assert_eq!(with(3), (Ok(11), 3), "three edits at a cap of three");
    assert!(matches!(with(2).0, Err(WriteError::Limit { max: 2, .. })));
    assert_eq!(with(2).1, 3, "the edits are counted whether the part is made or not");
}

#[test]
fn values_are_escaped_for_their_quote() {
    assert_eq!(escape_value("a&b<c\"d'e\nf", b'"'), "a&amp;b&lt;c&quot;d'e&#10;f");
    assert_eq!(escape_value("a\"b'c", b'\''), "a\"b&apos;c");
}

/// The bytes a value costs the memory a save holds are counted without making them: the count is the length of the text
/// [`escape_value`] makes, for every character it writes another way, in either quote, and for those that are one byte and those that are more.
#[test]
fn the_length_of_an_escaped_value_is_counted_as_it_is_made() {
    for text in ["", "plain", "a&b", "<<", "\"", "'", "\n", "\r", "\t", "a\r\nb", "M 1 2\n v 3\t&<\"'", "caf\u{e9} \u{4e2d}\u{1F600} \n"] {
        for quote in *b"\"'" {
            assert_eq!(escaped_len(text, quote), escape_value(text, quote).len() as u64, "{text:?} in {}", quote as char);
        }
    }
    // The quote that is not the value's own costs nothing more, and one line feed is five bytes, a tab four.
    assert_eq!(escaped_len("\"", b'\''), 1);
    assert_eq!(escaped_len("\"", b'"'), 6);
    assert_eq!(escaped_len("\n", b'"'), 5);
    assert_eq!(escaped_len("\t", b'"'), 4);
    assert_eq!(escaped_len(&"\n".repeat(1000), b'"'), 5000);
}
