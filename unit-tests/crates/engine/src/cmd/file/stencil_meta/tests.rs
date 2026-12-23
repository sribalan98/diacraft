use super::*;

const NEW_FILE: Save<'static> = Save { new_file: true, rewrites: true, held: None };

fn master(id: u32, name: Option<&str>, name_u: Option<&str>) -> Master {
    Master { id, name: name.map(Arc::from), name_u: name_u.map(Arc::from), ..Master::default() }
}

fn drawing(masters: Vec<Master>) -> Document {
    let mut doc = Document::new_blank();
    for m in masters {
        doc.add_master(m).unwrap();
    }
    doc
}

fn prompts(doc: &Document) -> Vec<Option<String>> {
    doc.masters.iter().map(|m| m.raw.get(PROMPT).map(str::to_owned)).collect()
}

#[test]
fn prompt_generation_reads_the_master_list_linear_in_its_length() {
    fn reads(count: u32) -> u64 {
        let doc = drawing(
            (1..=count)
                .map(|id| {
                    let mut m = master(id, Some("Pump"), None);
                    m.shapes.push(Arc::new(diacraft_doc::Shape::new(1)));
                    m
                })
                .collect(),
        );
        diacraft_doc::work::reset();
        let made = prompts_for(&doc, &NEW_FILE);
        let reads = diacraft_doc::work::list_reads();
        assert_eq!(made.len(), count as usize);
        assert!(made.iter().all(|(_, prompt)| prompt == "Pump"));
        reads
    }
    let small = reads(8);
    let large = reads(32);
    println!("8 masters: {small} list reads; 32 masters: {large} list reads");
    assert!(large <= 4 * small, "four times the masters: {small} to {large} list reads");
}

#[test]
fn a_missing_prompt_follows_the_first_shape_of_the_live_shapes_id_even_under_a_deleted_group() {
    fn described(text: &str) -> diacraft_doc::Shape {
        let mut shape = diacraft_doc::Shape::new(7);
        let mut user = diacraft_doc::Section::new("User", None);
        user.rows.push(Arc::new(alt_text::standard_row(alt_text::DESCRIPTION_ROW, text)));
        Arc::make_mut(&mut shape.sheet).push_section(Arc::new(user));
        shape
    }
    let mut group = diacraft_doc::Shape::new(1);
    group.del = true;
    group.children.push(Arc::new(described("First occurrence")));
    let mut m = master(1, Some("Named"), None);
    m.shapes.push(Arc::new(group));
    m.shapes.push(Arc::new(described("Later occurrence")));
    let doc = drawing(vec![m]);
    assert_eq!(prompts_for(&doc, &NEW_FILE), [(0, "First occurrence".to_owned())]);
}

#[test]
fn a_master_is_named_by_its_name_then_by_its_universal_name_and_one_with_neither_has_no_prompt() {
    let doc = drawing(vec![
        master(1, Some("Ventil"), Some("Valve")),
        master(2, Some("  "), Some("Pump")),
        master(3, None, Some("Tank")),
        master(4, Some(""), None),
    ]);
    let made = for_file(&doc, &NEW_FILE).unwrap();
    assert_eq!(prompts(&made), [Some("Ventil".to_owned()), Some("Pump".to_owned()), Some("Tank".to_owned()), None]);
}

#[test]
fn a_name_xml_cannot_hold_is_made_writable_and_a_long_one_is_cut() {
    let doc = drawing(vec![master(1, Some("a\u{1}b\u{fffe}c\td\ne"), None)]);
    let made = for_file(&doc, &NEW_FILE).unwrap();
    assert_eq!(prompts(&made), [Some("a\u{fffd}b\u{fffd}c\td\ne".to_owned())]);
    assert_eq!(writable(&"é".repeat(MAX_TEXT_CHARS + 10)).chars().count(), MAX_TEXT_CHARS);
}

#[test]
fn a_title_that_is_no_name_is_left_empty_and_a_given_one_stays() {
    for (title, wanted) in [("Untitled", ""), ("  ", ""), (" Untitled ", ""), ("", ""), ("Pipes", "Pipes"), ("Untitled 2", "Untitled 2")] {
        let mut doc = drawing(Vec::new());
        doc.title = Arc::from(title);
        let made = for_file(&doc, &NEW_FILE).unwrap_or(doc);
        assert_eq!(&*made.title, wanted, "{title:?}");
    }
}

#[test]
fn a_save_into_the_file_gives_what_the_file_holds_and_makes_prompts_only_when_it_changes_the_file() {
    let mut doc = drawing(vec![master(1, Some("Valve"), None)]);
    doc.title = Arc::from("Untitled");
    let held = for_file(&doc, &NEW_FILE).unwrap();
    // A copy that says what it is given is not made again.
    assert!(for_file(&held, &NEW_FILE).is_none());
    // The drawing says neither: a save with no change gives the file's title and prompt back.
    let unchanged = for_file(&doc, &Save { new_file: false, rewrites: false, held: Some(&held) }).unwrap();
    assert_eq!((&*unchanged.title, prompts(&unchanged)), ("", vec![Some("Valve".to_owned())]));
    // A file that lacks a prompt is left as it is by such a save, and gains it by one that changes the file.
    assert!(for_file(&doc, &Save { new_file: false, rewrites: false, held: Some(&doc) }).is_none());
    let edited = for_file(&doc, &Save { new_file: false, rewrites: true, held: Some(&doc) }).unwrap();
    assert_eq!((&*edited.title, prompts(&edited)), ("Untitled", vec![Some("Valve".to_owned())]));
    // A save into a file with no reading of it changes nothing.
    assert!(for_file(&doc, &Save { new_file: false, rewrites: true, held: None }).is_none());
}

#[test]
fn an_adopted_stencil_keeps_generated_metadata_in_the_file_for_duplicate_master_ids() {
    let row = master(1, Some("Pump"), None);
    let mut authored = row.clone();
    authored.raw.push(PROMPT, "Pump");
    let mut empty = row.clone();
    empty.raw.push(PROMPT, "");
    let original = drawing(vec![authored, row, empty]);
    let mut reading = for_file(&original, &NEW_FILE).unwrap();
    Arc::make_mut(reading.masters.get_mut(1).unwrap()).raw.push("Other", "from the reader");
    let adopted = for_session(reading.clone(), Some(&original));
    assert_eq!(prompts(&adopted), prompts(&original));
    assert_eq!(adopted.masters.get(1).unwrap().raw.get("Other"), Some("from the reader"));
    assert_eq!(reading.masters.get(1).unwrap().raw.get(PROMPT), Some("Pump"));
}
