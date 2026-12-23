use diacraft_doc::SectionKey;

use super::*;
use crate::limits::Limits;

/// The attributes of a tier 2 that holds `cells` cells.
fn heavy(cells: usize) -> Vec<(String, String)> {
    let mut t = Tier2 { id: Some(1), ..Tier2::default() };
    for k in 0..cells {
        t.cells.insert(CellName::new(&format!("C{k}")), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("v")));
    }
    encode(&t).ok().flatten().unwrap_or_default()
}

/// The bytes of a fragment are charged before it is parsed, in the writer's decode too: the reader of a style charges the
/// bytes of each attribute it reads, so a read of a drawing never shows the charge of the fragment, but the writer's decode has no such read before it: a value of
/// 400,000 bytes (white space after the root, which parses) costs the items they stand for, and a budget under them refuses it.
#[test]
fn the_bytes_of_a_fragment_are_charged_by_the_writers_decode() {
    let mut pairs = heavy(1);
    let plain = decode_free(&Limits::default(), u64::MAX, &pairs).map(|(_, took)| took).unwrap_or_else(|e| panic!("{e}"));
    for (local, value) in pairs.iter_mut() {
        if local == names::CELLS {
            value.push_str(&" ".repeat(400_000));
        }
    }
    let padded = decode_free(&Limits::default(), u64::MAX, &pairs).map(|(_, took)| took).unwrap_or_else(|e| panic!("{e}"));
    assert!(padded >= plain + 400_000 / 64 - 8, "400,000 bytes cost {} items, fewer than the 6,250 they stand for", padded - plain);
    // A budget that holds the fragment without them and not with them refuses it.
    assert!(matches!(decode_free(&Limits::default(), plain + 100, &pairs), Err(OdgError::Limit { .. })));
}

/// The writer's decode of what a style carries is given what is left of one budget for all the decodes of a save, and says what it took
/// (a read of each style with a budget of its own would let a save of many styles pass any cap).
#[test]
fn a_decode_is_given_what_is_left_of_the_saves_budget_and_says_what_it_took() {
    let pairs = heavy(100);
    let limits = Limits::default();
    let (t, took) = match decode_free(&limits, u64::MAX, &pairs) {
        Ok(done) => done,
        Err(e) => panic!("{e}"),
    };
    assert_eq!(t.cells.len(), 100);
    assert!(took >= 100, "{took}");
    // The room it is given is its budget: one item fewer than it takes refuses it, exactly what it takes reads it.
    assert!(matches!(decode_free(&limits, took - 1, &pairs), Err(OdgError::Limit { .. })), "one item fewer than it takes");
    assert!(decode_free(&limits, took, &pairs).is_ok(), "exactly the items it takes");
    // Nothing left is nothing read, and the room is never more than the limits' own.
    assert!(decode_free(&limits, 0, &pairs).is_err());
    let small = Limits { max_items: 10, ..Limits::default() };
    assert!(decode_free(&small, u64::MAX, &pairs).is_err());
}

/// `n` sections `S0` to `S{n-1}`, each valued `value` by its one cell.
fn sections(n: usize, value: f64) -> Vec<Arc<Section>> {
    (0..n)
        .map(|k| {
            let mut s = Section::new(&format!("S{k}"), None);
            s.cells.insert(CellName::new("V"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(value).unwrap()));
            Arc::new(s)
        })
        .collect()
}

/// An overlay puts each section over the one of its key, or last, takes out the sections that are gone by their keys, and finds them with an index and a set
/// and not with a search for each: the order of the sheet's sections is what a search for each would have made of it.
#[test]
fn an_overlay_replaces_the_section_of_a_key_puts_the_others_last_and_takes_out_what_is_gone() {
    let mut sheet = Sheet { sections: sections(5, 1.0), ..Sheet::default() };
    let put = vec![sections(1, 9.0).remove(0), Arc::new(Section::new("New", None)), Arc::new(Section::new("Geometry", Some(2))), {
        let mut s = Section::new("S3", None);
        s.cells.insert(CellName::new("V"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(7.0).unwrap()));
        Arc::new(s)
    }];
    let gone =
        vec![Gone::Section(SectionKey::new("S1", None)), Gone::Section(SectionKey::new("S4", None)), Gone::Section(SectionKey::new("Nothing", None))];
    assert!(overlay(&mut sheet, Cells::new(), put, &gone).is_ok());
    let names: Vec<(&str, Option<u32>)> = sheet.sections.iter().map(|s| (s.name.as_str(), s.ix)).collect();
    assert_eq!(names, [("S0", None), ("S2", None), ("S3", None), ("New", None), ("Geometry", Some(2))]);
    let value =
        |at: usize| sheet.sections.get(at).and_then(|s| s.cells.get("V")).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert_eq!((value(0), value(1), value(2)), (Some(9.0), Some(1.0), Some(7.0)), "S0 and S3 are replaced where they stand, S2 is as it was");
    // A key put twice is put twice: a sheet may hold two sections of one key, and the data carries them together.
    let mut sheet = Sheet::default();
    let twice = vec![Arc::new(Section::new("A", None)), Arc::new(Section::new("A", None))];
    assert!(overlay(&mut sheet, Cells::new(), twice, &[]).is_ok());
    assert_eq!(sheet.sections.len(), 2);
    // A key that is twice in the sheet: the first is the one that is replaced, and a removal takes out both.
    let mut sheet = Sheet { sections: vec![Arc::new(Section::new("D", None)), Arc::new(Section::new("D", None))], ..Sheet::default() };
    assert!(overlay(&mut sheet, Cells::new(), vec![sections(1, 1.0).remove(0)], &[]).is_ok());
    assert_eq!(sheet.sections.len(), 3, "S0 is new");
    assert!(overlay(&mut sheet, Cells::new(), Vec::new(), &[Gone::Section(SectionKey::new("D", None))]).is_ok());
    assert_eq!(sheet.sections.len(), 1);
    // A sheet at the model's cap takes no new section, and still replaces one it has.
    let mut full = Sheet { sections: sections(diacraft_doc::MAX_SECTIONS_PER_SHEET, 1.0), ..Sheet::default() };
    assert!(overlay(&mut full, Cells::new(), sections(1, 2.0), &[]).is_ok());
    assert!(matches!(overlay(&mut full, Cells::new(), vec![Arc::new(Section::new("Over", None))], &[]), Err(OdgError::TooComplex { .. })));
}

/// A style is read with a section's attribute for each section a sheet may hold, and sixteen for the fixed names.
#[test]
fn a_style_is_read_with_an_attribute_and_a_fingerprint_for_each_section_and_thirty_two_more() {
    assert_eq!(MOST_ATTRIBUTES, 2 * 8_192 + 32);
    assert_eq!(diacraft_doc::MAX_SECTIONS_PER_SHEET, 8_192);
}

fn bare(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(), children }
}

/// A marker is an element of one of four names with an `IX` and nothing else: the three that mark a place hold nothing, and the field holds plain text.
#[test]
fn a_marker_is_one_of_four_names_with_an_index_and_nothing_else() {
    let text = || vec![Node::Text("abc".to_owned())];
    let other = || vec![Node::El(bare("x", &[], Vec::new()))];
    assert_eq!(marker_of(&bare("cp", &[("IX", "3")], Vec::new())), Some(TextPart::Cp(3)));
    assert_eq!(marker_of(&bare("pp", &[("IX", "4")], Vec::new())), Some(TextPart::Pp(4)));
    assert_eq!(marker_of(&bare("tp", &[("IX", "5")], Vec::new())), Some(TextPart::Tp(5)));
    assert_eq!(marker_of(&bare("fld", &[("IX", "2")], text())), Some(TextPart::Fld { ix: 2, text: Arc::from("abc") }));
    assert_eq!(marker_of(&bare("fld", &[("IX", "2")], Vec::new())), Some(TextPart::Fld { ix: 2, text: Arc::from("") }));
    // A marker of a place holds nothing, and a field holds text alone.
    for name in ["cp", "pp", "tp"] {
        assert_eq!(marker_of(&bare(name, &[("IX", "1")], text())), None, "{name} with text");
        assert_eq!(marker_of(&bare(name, &[("IX", "1")], other())), None, "{name} with an element");
    }
    assert_eq!(marker_of(&bare("fld", &[("IX", "1")], other())), None, "a field with an element");
    // Nor is any other name, any other attribute, a second attribute, or an index that is not canonical.
    assert_eq!(marker_of(&bare("zz", &[("IX", "1")], Vec::new())), None);
    for name in ["cp", "pp", "tp", "fld"] {
        assert_eq!(marker_of(&bare(name, &[("Z", "1")], Vec::new())), None, "{name} with another attribute");
        assert_eq!(marker_of(&bare(name, &[("IX", "1"), ("Z", "1")], Vec::new())), None, "{name} with two");
        assert_eq!(marker_of(&bare(name, &[("IX", "01")], Vec::new())), None, "{name} with an index that is not canonical");
        assert_eq!(marker_of(&bare(name, &[], Vec::new())), None, "{name} with none");
    }
}

/// A removal list is read up to four tokens for each attribute the style may hold, each an item of the read's budget, and no more.
#[test]
fn a_list_of_removals_is_read_to_a_cap_and_charged_for_what_it_reads() {
    let most = 4 * MOST_ATTRIBUTES;
    let pairs = vec![(names::GONE.to_owned(), "c.A ".repeat(most + 50))];
    let limits = Limits::default();
    let (t, took) = match decode_free(&limits, u64::MAX, &pairs) {
        Ok(done) => done,
        Err(e) => panic!("{e}"),
    };
    assert_eq!(t.gone.len(), most, "the tokens past the cap are not read");
    assert_eq!(took, most as u64, "an item for each token read");
    let few = vec![(names::GONE.to_owned(), "c.A c.B".to_owned())];
    assert_eq!(decode_free(&limits, u64::MAX, &few).map(|(t, took)| (t.gone.len(), took)).ok(), Some((2, 2)));
}

pub(super) fn glue(begin: bool, to_sheet: u32) -> Glue {
    Glue {
        begin,
        to_sheet,
        to_part: Some(101),
        from_part: Some(if begin { 9 } else { 12 }),
        to_cell: "Connections.X2".to_owned(),
        at: (1_000_000, 2_000_000),
    }
}

/// Carried glue is a token for each end, which reads back as the same row of the page.
#[test]
fn carried_glue_round_trips_as_one_token_for_each_end() {
    let t = Tier2 { connects: vec![glue(true, 5), glue(false, 6)], ..Tier2::default() };
    let attrs = encode(&t).unwrap().unwrap();
    let (_, text) = attrs.iter().find(|(name, _)| name == names::CONNECTS).expect("the attribute");
    assert_eq!(text, "b5:101:9:Connections_2EX2:1000000:2000000 e6:101:12:Connections_2EX2:1000000:2000000");
    let (back, _) = decode_free(&Limits::default(), 1_000, &attrs).unwrap();
    assert_eq!(back.connects, t.connects);
    assert!(!back.holds_nothing_but_id(), "glue is a thing a style carries");
    // The row it reads as is the engine's own form.
    let row = glue(true, 5).connect(9);
    assert_eq!((row.from_sheet, row.to_sheet, row.from_cell.as_deref(), row.to_cell.as_deref()), (9, 5, Some("BeginX"), Some("Connections.X2")));
}

/// **The two names a style's data carries are charged by their bytes**, as its fragments are: a style is decoded again for each shape that names it, and each copy of a name is a
/// string of its own in the model, so that a name of 400,000 bytes which costs one item is a file of a few kilobytes that fills the memory.
#[test]
fn a_name_in_the_data_of_a_style_is_charged_by_its_bytes() {
    let pairs = heavy(1);
    let took = |pairs: &[(String, String)]| decode_free(&Limits::default(), u64::MAX, pairs).map(|(_, took)| took).unwrap_or_else(|e| panic!("{e}"));
    let plain = took(&pairs);
    for local in [names::NAME, names::NAME_U] {
        let mut named = pairs.clone();
        named.push((local.to_owned(), "n".repeat(400_000)));
        let long = took(&named);
        assert!(long >= plain + 400_000 / 64 - 8, "`{local}`: 400,000 bytes cost {} items, fewer than the 6,250 they stand for", long - plain);
    }
}

/// A list of glue or removals that is white space is walked to its end by each shape that takes the style, so the walk is charged.
#[test]
fn a_list_of_white_space_is_charged_for_what_is_walked() {
    for name in [names::CONNECTS, names::GONE] {
        let pairs = vec![(name.to_owned(), " ".repeat(64_000))];
        let took = decode_free(&Limits::default(), u64::MAX, &pairs).map(|(_, took)| took).unwrap_or_else(|e| panic!("{e}"));
        assert!(took >= 1_000, "{name}: 64,000 bytes walked cost {took} items");
    }
}
