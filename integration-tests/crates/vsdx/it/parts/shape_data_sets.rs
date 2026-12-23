//! The shape data sets of a VSDX file, which a solution part named `CustomPropertySets` holds:
//! read into the drawing's sets, written back by the splice writer, the model writer and for a
//! new drawing, and the parts the reader leaves as the bytes they are. The vectors are. Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Document, SET_CELLS, SetField, ShapeDataSet, ShapeDataSets};
use diacraft_opc::xml::El;
use diacraft_testkit::package::{CT_SOLUTION, CT_SOLUTIONS, DIR, NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};
use proptest::prelude::*;

use crate::read_ok;
use crate::write::model::model_writer::{DOC, PAGE1, package, parts, text_of};

/// The document sheet's `User.CPMState`, as the files that hold sets have it.
const STATE: &str =
    r#"<Section N="User"><Row N="CPMState"><Cell N="Value" V="abcdefghij0123456789" U="STR"/><Cell N="Prompt" V="" U="STR"/></Row></Section>"#;

const ACME: &str = r#"<SolutionXML Name="Acme"><a:x xmlns:a="urn:acme" k="v"/></SolutionXML>"#;

/// A sets part whose root alone declares the prefixes its element uses: `t` for a cell, `u` for an attribute and `v` for an element the model has no field for. `w` is used by nothing.
const ROOT_PREFIXES: &str = concat!(
    r#"<SolutionXML Name="CustomPropertySets" xmlns:t="urn:t" xmlns:u="urn:u" xmlns:v="urn:v" xmlns:w="urn:w"><Custom_Property_Sets Version="11.0">"#,
    r#"<Set_Defns><Set name="Asset" u:note="n"><CustProp rowname="Owner"><t:Label result="Owner"/></CustProp></Set></Set_Defns>"#,
    r#"<v:Extra/></Custom_Property_Sets></SolutionXML>"#
);

/// A sets part that uses prefixes nothing declares: `x` on the element of the sets, `t` on a cell, `u` on an attribute and `v` on an element the model has no field for.
const NOWHERE: &str = concat!(
    r#"<SolutionXML Name="CustomPropertySets"><x:Custom_Property_Sets Version="11.0">"#,
    r#"<Set_Defns><Set name="Asset" u:note="n"><CustProp rowname="Owner"><t:Label result="Owner"/></CustProp></Set></Set_Defns>"#,
    r#"<v:Extra/></x:Custom_Property_Sets></SolutionXML>"#
);

// ------------------------------------------------------------------------------------------------------------------------------ hostile parts

/// What changes what a reader of XML sees.
const SNIPPETS: &[&str] = &[
    "<",
    ">",
    "</",
    "/>",
    "&",
    "&#0;",
    "\"",
    "<![CDATA[",
    "]]>",
    "<!--",
    "-->",
    "<?x?>",
    "<!DOCTYPE x>",
    "xmlns=\"urn:z\"",
    "<Set name=\"Asset\">",
    "</Set>",
    "<Set_Defns>",
    "</Set_Defns>",
    "<Change_Log/>",
    "<Custom_Property_Sets>",
    "<CustProp rowname=\"x\"/>",
    "<Item name=\"x\"/>",
    "result=\"1\"",
    "name=\"x\"",
];

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// The part reader on a part with any text put anywhere in it: the file opens or is refused, never panics, and what it reads is written back as it was read.
    #[test]
    fn a_sets_part_that_was_changed_anywhere_is_read_or_held_and_never_lost(
        at in any::<prop::sample::Index>(),
        cut in 0usize..40,
        put in prop::collection::vec(prop::sample::select(SNIPPETS), 0..4),
    ) {
        let mut xml = part_xml(&asset_set(), r#"<x k="1"/>"#).into_bytes();
        let at = at.index(xml.len() + 1);
        let cut = cut.min(xml.len() - at);
        xml.splice(at..at + cut, put.concat().into_bytes());
        let Ok(text) = String::from_utf8(xml) else { return Ok(()) };
        let original = drawing_with(&text);
        let Ok((doc, _)) = diacraft_vsdx::read(&original, &diacraft_vsdx::Limits::default()) else { return Ok(()) };
        prop_assert!(doc.check_limits().is_ok());
        let spliced = parts(&splice(&doc, &original, &doc).bytes);
        prop_assert_eq!(spliced.get(&solution(1)).map(Vec::as_slice), Some(text.as_bytes()), "an unchanged save keeps the part");
        let written = model(&doc);
        let (back, _) = read_ok(&written.bytes);
        prop_assert_eq!(&back.shape_data_sets, &doc.shape_data_sets);
    }
}

/// The solutions index of a drawing.
fn index_name() -> String {
    format!("{DIR}/solutions/solutions.xml")
}

/// The solution part numbered `n`.
fn solution(n: usize) -> String {
    format!("{DIR}/solutions/solution{n}.xml")
}

/// The ten children of a field with these values, in the order.
fn cells(label: &str, kind: &str, lang: &str) -> String {
    format!(
        r#"<Label result="{label}"/><Prompt result=""/><Type result="{kind}"/><Format result=""/><Value result=""/><SortKey result=""/><Invisible result="0"/><Ask result="0"/><LangID result="{lang}"/><Calendar result=""/>"#
    )
}

/// The set `Asset`: a string field `Owner` in Russian, as the files hold a language, and nothing else. The attribute `extra` before the name is one the model has no field for.
fn asset_set() -> String {
    format!(r#"<Set extra="kept" name="Asset"><CustProp rowname="Owner">{}</CustProp></Set>"#, cells("Owner", "", "1049"))
}

/// A part as the files hold it: the set `Asset` and a change log whose `New_Items` names it.
fn part_xml(sets: &str, extra: &str) -> String {
    format!(
        r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets Version="11.0"><Set_Defns>{sets}</Set_Defns><Change_Log><New_Items><Item name="Asset"/></New_Items><Modified_Items/><Deleted_Items/><Renamed_Items/></Change_Log></Custom_Property_Sets>{extra}</SolutionXML>"#
    )
}

/// A drawing that holds one solution, the sets part, as the files do.
fn drawing_with(xml: &str) -> Vec<u8> {
    VsdxBuilder::new().document_sheet(STATE).page(PageSpec::new(1, "P")).solution("CustomPropertySets", xml).build()
}

fn drawing() -> Vec<u8> {
    drawing_with(&part_xml(&asset_set(), ""))
}

/// A drawing whose index holds the solutions of `rows` (`(name, part XML)`), in order, with the parts `solution1.xml`, `solution2.xml`, ...
fn drawing_with_solutions(rows: &[(&str, &str)]) -> Vec<u8> {
    let index: String =
        rows.iter().enumerate().map(|(i, (name, _))| format!(r#"<Solution Name="{name}"><Rel r:id="rId{}"/></Solution>"#, i + 1)).collect();
    let index = format!(r#"<Solutions xmlns="{NS_2012}" xmlns:r="{NS_R}">{index}</Solutions>"#);
    let mut extra = Pkg::new().part(&index_name(), CT_SOLUTIONS, index).rel(DOC, "rId90", &format!("{VIS}solutions"), "solutions/solutions.xml");
    for (i, (_, xml)) in rows.iter().enumerate() {
        let n = i + 1;
        extra = extra.part(&solution(n), CT_SOLUTION, *xml).rel(
            &index_name(),
            &format!("rId{n}"),
            &format!("{VIS}solution"),
            &format!("solution{n}.xml"),
        );
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), ..WriteOptions::default() }
}

fn splice(doc: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &options()).unwrap_or_else(|e| panic!("{e}"))
}

fn model(doc: &Document) -> Written {
    write_with(doc, None, &options()).unwrap_or_else(|e| panic!("{e}"))
}

/// The parts of `bytes` that are a sets part, by what their text says.
fn sets_parts(bytes: &[u8]) -> Vec<(String, String)> {
    parts(bytes)
        .into_iter()
        .filter_map(|(name, data)| String::from_utf8(data).ok().map(|text| (name, text)))
        .filter(|(_, text)| text.contains(r#"<SolutionXML Name="CustomPropertySets""#))
        .collect()
}

/// The one sets part of `bytes`.
fn sets_part(bytes: &[u8]) -> (String, String) {
    let mut found = sets_parts(bytes);
    assert_eq!(found.len(), 1, "one sets part: {found:?}");
    found.remove(0)
}

fn field(row: &str, kind: &str, lang: &str) -> SetField {
    SetField::new(row, |cell| match cell {
        "Label" => row.to_owned(),
        "Type" => kind.to_owned(),
        "Invisible" | "Ask" => "0".to_owned(),
        "LangID" => lang.to_owned(),
        _ => String::new(),
    })
}

fn set(name: &str, fields: Vec<SetField>) -> ShapeDataSet {
    ShapeDataSet { name: Arc::from(name), fields, ..ShapeDataSet::default() }
}

/// A drawing's sets: `Asset` with a string field `Owner` and a number field `Cost` in English.
fn asset_model() -> ShapeDataSets {
    let mut sets = ShapeDataSets::default();
    sets.add(set("Asset", vec![field("Owner", "", ""), field("Cost", "2", "1033")])).unwrap();
    sets
}

fn add_set(doc: &mut Document, name: &str) {
    Arc::make_mut(&mut doc.shape_data_sets).add(set(name, vec![field("Flow", "2", "1033")])).unwrap();
}

fn names(doc: &Document) -> Vec<&str> {
    doc.shape_data_sets.sets.iter().map(|s| &*s.name).collect()
}

/// The names in the change log's `New_Items`.
fn new_items(doc: &Document) -> Vec<&str> {
    let log = doc.shape_data_sets.log.as_ref().unwrap();
    log.lists.iter().find(|l| &*l.name == "New_Items").unwrap().items.iter().map(|i| &*i.name).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------ writing a new drawing

#[test]
fn a_drawing_with_a_set_is_saved_as_one_solution_part_in_the_form_the_files_hold() {
    let mut doc = Document::new_blank();
    doc.shape_data_sets = Arc::new(asset_model());
    let written = model(&doc);
    let (name, text) = sets_part(&written.bytes);
    assert!(text.starts_with("<SolutionXML"), "a solution part has no XML declaration: {text}");
    assert!(text.contains(r#"<Custom_Property_Sets Version="11.0">"#), "{text}");
    assert!(text.contains(r#"<Set name="Asset">"#), "{text}");
    assert_eq!(text.matches("<CustProp ").count(), 2, "{text}");
    let owner = text.find(r#"<CustProp rowname="Owner">"#).unwrap();
    let cost = text.find(r#"<CustProp rowname="Cost">"#).unwrap();
    assert!(owner < cost);
    // Each field has the ten children, in order; the string's `Type` is empty and the number's is 2; the language is a number.
    for block in [&text[owner..cost], &text[cost..]] {
        let mut at = 0;
        for cell in SET_CELLS {
            let found = block[at..].find(&format!("<{cell} result=")).unwrap_or_else(|| panic!("no {cell} in {block}"));
            at += found;
        }
    }
    assert!(text[owner..cost].contains(r#"<Type result=""/>"#), "{text}");
    assert!(text[cost..].contains(r#"<Type result="2"/>"#), "{text}");
    assert!(text[cost..].contains(r#"<LangID result="1033"/>"#), "{text}");
    assert!(!text.contains("en-US"), "{text}");
    // The index has the row, the part its type, and the index the relationship to it (the form).
    let index = text_of(&written.bytes, &index_name());
    assert!(index.contains(r#"<Solution Name="CustomPropertySets">"#), "{index}");
    let pkg = package(&written.bytes);
    assert_eq!(pkg.content_type(&name), Some(CT_SOLUTION));
    assert_eq!(pkg.content_type(&index_name()), Some(CT_SOLUTIONS));
    assert!(pkg.rels(&index_name()).unwrap().items.iter().any(|r| r.ty == format!("{VIS}solution") && r.target.as_deref() == Some(name.as_str())));
    // And it reads back as the drawing had it.
    let (back, report) = read_ok(&written.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
    assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0);
    // No `User.CPMState` is written into a drawing that had none.
    assert!(!text_of(&written.bytes, DOC).contains("CPMState"));
}

#[test]
fn a_drawing_with_no_set_writes_no_part_and_no_state() {
    let written = model(&Document::new_blank());
    assert!(sets_parts(&written.bytes).is_empty());
    assert!(!text_of(&written.bytes, DOC).contains("CPMState"));
}

#[test]
fn the_drawing_written_again_from_what_was_read_has_the_same_part() {
    let mut doc = Document::new_blank();
    doc.shape_data_sets = Arc::new(asset_model());
    let first = model(&doc);
    let (back, _) = read_ok(&first.bytes);
    let second = model(&back);
    assert_eq!(sets_part(&second.bytes).1, sets_part(&first.bytes).1);
}

// ------------------------------------------------------------------------------------------------------------------------------ reading

#[test]
fn the_sets_of_a_file_are_read_and_the_part_is_the_models_and_not_a_held_part() {
    let (doc, report) = read_ok(&drawing());
    assert_eq!(names(&doc), ["Asset"]);
    let field = &doc.shape_data_sets.sets[0].fields[0];
    assert_eq!((&*field.row, field.cell("Label"), field.cell("LangID"), field.cell("Type")), ("Owner", "Owner", "1049", ""));
    assert_eq!(doc.shape_data_sets.version.as_deref(), Some("11.0"));
    assert_eq!(new_items(&doc), ["Asset"]);
    assert!(
        doc.parts.iter().all(|p| *p.name != *solution(1) && *p.name != *index_name()),
        "the part and its index are the model's now: {:?}",
        doc.parts
    );
    assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0);
}

#[test]
fn the_sets_of_a_part_in_a_prefix_are_saved_in_it_with_its_declaration() {
    let xml = concat!(
        r#"<SolutionXML Name="CustomPropertySets" xmlns:s="urn:s"><s:Custom_Property_Sets Version="11.0"><s:Set_Defns><s:Set name="Asset">"#,
        r#"<s:CustProp rowname="Owner"><s:Label result="Owner"/></s:CustProp></s:Set></s:Set_Defns></s:Custom_Property_Sets></SolutionXML>"#
    );
    let original = drawing_with(xml);
    let (base, _) = read_ok(&original);
    assert_eq!(base.shape_data_sets.sets[0].fields[0].cell("Label"), "Owner");
    let mut edited = base.clone();
    add_set(&mut edited, "Pump");
    // The sets alone in a new drawing: no part of the file's goes with them, and nothing but the element declares the prefix.
    let mut alone = Document::new_blank();
    alone.shape_data_sets = Arc::clone(&edited.shape_data_sets);
    for (what, written) in [("splice", splice(&edited, &original, &base)), ("model", model(&edited)), ("new", model(&alone))] {
        let text = sets_part(&written.bytes).1;
        assert!(text.contains(r#"xmlns:s="urn:s""#), "{what}: {text}");
        let bare: Vec<&str> = ["<Set", "<CustProp", "<Label", "<Item", "<New_Items"].into_iter().filter(|tag| text.contains(tag)).collect();
        assert!(bare.is_empty(), "{what}: elements in no namespace, {bare:?}, in {text}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(names(&back), ["Asset", "Pump"], "{what}");
        assert_eq!(back.shape_data_sets.sets[1].fields[0].cell("Label"), "Flow", "{what}");
    }
}

/// The names of elements and attributes of `el` and what it holds whose prefix neither the element nor one above it declares, `declared` being those above: a part with one is not
/// namespace-well-formed.
fn undeclared(el: &El, declared: &[&str], found: &mut Vec<String>) {
    let mut scope = declared.to_vec();
    scope.extend(el.attrs.iter().filter_map(|(name, _)| name.strip_prefix("xmlns:")));
    let names = std::iter::once(&el.name).chain(el.attrs.iter().map(|(name, _)| name).filter(|name| !name.starts_with("xmlns:")));
    for name in names {
        if name.split_once(':').is_some_and(|(prefix, _)| prefix != "xml" && !scope.contains(&prefix)) {
            found.push(name.clone());
        }
    }
    for child in el.elements() {
        undeclared(child, &scope, found);
    }
}

/// The names of `xml` with a prefix nothing declares.
fn undeclared_in(xml: &str) -> Vec<String> {
    let mut found = Vec::new();
    undeclared(&diacraft_opc::xml::parse(xml.as_bytes()).unwrap(), &[], &mut found);
    found
}

/// The sets of the drawing `original`, alone in a new drawing: what a `.diacraft` or `.odg` file of another writer gives, sets with no part of a VSDX file beside them.
fn sets_alone(original: &[u8]) -> Document {
    let mut alone = Document::new_blank();
    alone.shape_data_sets = Arc::clone(&read_ok(original).0.shape_data_sets);
    alone
}

/// The element of the sets takes with it the declarations its part's root made, so a part written from the sets alone is namespace-well-formed and keeps each name.
#[test]
fn the_sets_alone_are_saved_with_the_declarations_the_root_of_their_part_made() {
    let alone = sets_alone(&drawing_with(ROOT_PREFIXES));
    let written = model(&alone);
    let text = sets_part(&written.bytes).1;
    assert_eq!(undeclared_in(&text), Vec::<String>::new(), "{text}");
    let kept = [r#"xmlns:t="urn:t""#, r#"xmlns:u="urn:u""#, r#"xmlns:v="urn:v""#, "<t:Label ", r#" u:note="n""#, "<v:Extra"];
    assert!(kept.iter().all(|k| text.contains(k)) && !text.contains("urn:w"), "{text}");
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.shape_data_sets, alone.shape_data_sets);
}

/// A file of another writer may use a prefix that nothing declares. Each way a sets part is written makes it namespace-well-formed all the same, keeps the sets and says so.
#[test]
fn no_writer_of_the_sets_writes_a_prefix_that_nothing_declares() {
    let alone = sets_alone(&drawing_with(NOWHERE));
    // The splice writer, giving a file with no sets a part.
    let none = VsdxBuilder::new().document_sheet(STATE).page(PageSpec::new(1, "P")).build();
    let (base, _) = read_ok(&none);
    let mut given = base.clone();
    given.shape_data_sets = Arc::clone(&alone.shape_data_sets);
    // Both writers, changing a part that is held as bytes for another program's element in it.
    let original = drawing_with(&NOWHERE.replace("</SolutionXML>", r#"<o:Other xmlns:o="urn:o"/></SolutionXML>"#));
    let (theirs, _) = read_ok(&original);
    let mut edited = theirs.clone();
    add_set(&mut edited, "Pump");
    for (what, written, sets) in [
        ("new", model(&alone), &["Asset"][..]),
        ("added", splice(&given, &none, &base), &["Asset"]),
        ("patched", splice(&edited, &original, &theirs), &["Asset", "Pump"]),
        ("held", model(&edited), &["Asset", "Pump"]),
    ] {
        let text = sets_part(&written.bytes).1;
        assert_eq!(undeclared_in(&text), Vec::<String>::new(), "{what}: {text}");
        assert!(written.warnings.iter().any(|w| w.contains("a prefix that nothing declares")), "{what}: {:?}", written.warnings);
        let (back, report) = read_ok(&written.bytes);
        assert_eq!(names(&back), sets, "{what}: {:?}", report.warnings);
        assert_eq!(back.shape_data_sets.sets[0].fields[0].cell("Label"), "Owner", "{what}: {text}");
    }
}

#[test]
fn another_programs_solution_beside_the_sets_keeps_its_bytes_and_its_row() {
    let original = drawing_with_solutions(&[("Acme", ACME), ("CustomPropertySets", &part_xml(&asset_set(), ""))]);
    let (doc, _) = read_ok(&original);
    assert_eq!(names(&doc), ["Asset"]);
    let held = doc.parts.iter().find(|p| *p.name == *solution(1)).unwrap();
    assert_eq!(&*held.bytes, ACME.as_bytes());
    // The index is held, since another program has a solution in it, and the sets part is the model's.
    assert!(doc.parts.iter().any(|p| *p.name == *index_name()));
    assert!(doc.parts.iter().all(|p| *p.name != *solution(2)));
    for (what, written) in [("splice", splice(&doc, &original, &doc)), ("model", model(&doc))] {
        assert_eq!(parts(&written.bytes)[solution(1).as_str()], ACME.as_bytes(), "{what}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
        assert!(text_of(&written.bytes, &index_name()).contains(r#"Name="Acme""#), "{what}");
    }
}

#[test]
fn a_part_that_holds_more_than_the_sets_is_held_as_bytes_beside_them_and_keeps_the_rest_when_edited() {
    let original = drawing_with(&part_xml(&asset_set(), r#"<o:Other xmlns:o="urn:o" k="1"/>"#));
    let (base, _) = read_ok(&original);
    assert_eq!(names(&base), ["Asset"]);
    assert!(base.parts.iter().any(|p| *p.name == *solution(1)), "held as bytes too");
    // Unchanged, both writers give the part back as the file had it.
    assert_eq!(parts(&splice(&base, &original, &base).bytes)[solution(1).as_str()], parts(&original)[solution(1).as_str()]);
    assert_eq!(sets_part(&model(&base).bytes).1.as_bytes(), parts(&original)[solution(1).as_str()]);
    let mut doc = base.clone();
    add_set(&mut doc, "Pump");
    for (what, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        let (name, text) = sets_part(&written.bytes);
        assert!(text.contains(r#"<o:Other xmlns:o="urn:o" k="1"/>"#), "{what}: {name}: {text}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ saving into a file

#[test]
fn a_save_that_changes_no_set_keeps_the_part_and_the_index_byte_for_byte() {
    let original = drawing();
    let (doc, _) = read_ok(&original);
    let saved = splice(&doc, &original, &doc);
    for name in [solution(1), index_name()] {
        assert_eq!(parts(&saved.bytes)[&name], parts(&original)[&name], "{name}");
    }
    assert!(text_of(&saved.bytes, DOC).contains("CPMState"));
}

/// The state and the log are kept as read, and a set added puts an `Item` in `New_Items`.
#[test]
fn a_set_added_to_a_file_joins_the_log_and_leaves_the_other_set_as_it_was() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    add_set(&mut doc, "Pump");
    let saved = splice(&doc, &original, &base);
    let (name, text) = sets_part(&saved.bytes);
    assert_eq!(name, solution(1), "the part the file had is the one written");
    assert!(text.contains(&asset_set()), "the set that did not change is as the file had it: {text}");
    let (back, _) = read_ok(&saved.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
    assert_eq!(new_items(&back), ["Asset", "Pump"]);
    assert_eq!(back.sheet, base.sheet, "the state cell is kept as read");
    assert_eq!(parts(&saved.bytes)[PAGE1], parts(&original)[PAGE1]);
    // The next save, from the baseline the save gave, writes nothing new.
    let again = splice(&doc, &saved.bytes, &saved.document);
    assert_eq!(parts(&again.bytes)[solution(1).as_str()], parts(&saved.bytes)[solution(1).as_str()]);
}

#[test]
fn a_set_renamed_and_redefined_is_written_in_the_form_of_the_files() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let mut changed = (*sets.sets[0]).clone();
    changed.name = Arc::from("Equipment");
    changed.fields.push(field("Cost", "2", "1033"));
    sets.sets[0] = Arc::new(changed);
    let saved = splice(&doc, &original, &base);
    let (_, text) = sets_part(&saved.bytes);
    assert!(text.contains(r#"name="Equipment""#), "{text}");
    assert!(text.contains(r#"<CustProp rowname="Cost">"#), "{text}");
    let (back, _) = read_ok(&saved.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
}

#[test]
fn the_last_set_deleted_leaves_an_empty_list_in_the_part() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.shape_data_sets).sets.clear();
    for (what, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        let (_, text) = sets_part(&written.bytes);
        assert!(text.contains("<Set_Defns/>") || text.contains("<Set_Defns></Set_Defns>"), "{what}: {text}");
        let (back, _) = read_ok(&written.bytes);
        assert!(back.shape_data_sets.sets.is_empty() && !back.shape_data_sets.is_empty(), "{what}");
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
    }
}

#[test]
fn a_file_that_gains_its_first_set_gets_the_part_its_row_and_its_relationship_beside_what_it_has() {
    let none = VsdxBuilder::new().page(PageSpec::new(1, "P")).build();
    let acme = drawing_with_solutions(&[("Acme", ACME)]);
    let ours = VsdxBuilder::new()
        .page(PageSpec::new(1, "P"))
        .solution(
            "DiaCraft",
            r#"<SolutionXML Name="DiaCraft"><dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:snap alignment_box="1"/></dc:Data></SolutionXML>"#,
        )
        .build();
    for (what, original) in [("no index", none), ("another solution", acme), ("DiaCraft's own", ours)] {
        let (base, _) = read_ok(&original);
        let mut doc = base.clone();
        doc.shape_data_sets = Arc::new(asset_model());
        for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
            let (name, _) = sets_part(&written.bytes);
            assert_eq!(package(&written.bytes).content_type(&name), Some(CT_SOLUTION), "{what}, {how}");
            let (back, report) = read_ok(&written.bytes);
            assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}, {how}");
            assert_eq!(back.diacraft, doc.diacraft, "{what}, {how}");
            assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0, "{what}, {how}");
            if what == "another solution" {
                assert_eq!(parts(&written.bytes)[solution(1).as_str()], ACME.as_bytes(), "{how}");
            }
        }
    }
}

#[test]
fn the_settings_of_diacraft_and_the_sets_are_saved_in_one_index() {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).build();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    assert!(doc.set_diacraft_child("snap", Some(&[("glue", "1")])));
    doc.shape_data_sets = Arc::new(asset_model());
    // Both solution parts are the model's, so neither is held. So is the index the model writer makes. The index the splice save
    // makes has `xml:space` on its root, as the one it makes for DiaCraft's own settings alone, and is held.
    let new_index = format!("{DIR}/solutions/solutions.xml");
    for (written, held) in [(splice(&doc, &original, &base), vec![new_index.as_str()]), (model(&doc), vec![])] {
        let index = text_of(&written.bytes, &index_name());
        assert!(index.contains(r#"Name="DiaCraft""#) && index.contains(r#"Name="CustomPropertySets""#), "{index}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!((&back.shape_data_sets, &back.diacraft), (&doc.shape_data_sets, &doc.diacraft));
        let solutions: Vec<&str> = back.parts.iter().map(|p| &*p.name).filter(|n| n.starts_with(&format!("{DIR}/solutions/"))).collect();
        assert_eq!(solutions, held);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ parts the model cannot hold

/// A set list one past the cap of a drawing.
fn too_many_sets() -> String {
    let sets: String = (0..=diacraft_doc::MAX_SHAPE_DATA_SETS).map(|i| format!(r#"<Set name="s{i}"/>"#)).collect();
    part_xml(&sets, "")
}

#[test]
fn a_part_the_model_cannot_hold_stays_a_part_held_as_bytes_and_is_said() {
    for (what, xml) in [
        ("another root", r#"<Other Name="CustomPropertySets"/>"#.to_owned()),
        ("another name", r#"<SolutionXML Name="Other"><Custom_Property_Sets Version="11.0"/></SolutionXML>"#.to_owned()),
        ("no element", r#"<SolutionXML Name="CustomPropertySets"><Something/></SolutionXML>"#.to_owned()),
        ("not XML", r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets>"#.to_owned()),
        ("past a cap", too_many_sets()),
    ] {
        let original = drawing_with(&xml);
        let (base, report) = read_ok(&original);
        assert!(base.shape_data_sets.is_empty(), "{what}");
        let held = base.parts.iter().find(|p| *p.name == *solution(1)).unwrap_or_else(|| panic!("{what}: held as bytes"));
        assert_eq!(&*held.bytes, xml.as_bytes(), "{what}");
        assert_eq!(report.warning_count("shape_data_sets_unreadable"), 1, "{what}: {:?}", report.warnings);
        // A save that changes no set keeps it byte for byte.
        assert_eq!(parts(&splice(&base, &original, &base).bytes)[solution(1).as_str()], xml.as_bytes(), "{what}");
        assert_eq!(parts(&model(&base).bytes)[solution(1).as_str()], xml.as_bytes(), "{what}");
        // A set made in a drawing whose part was not read is not written over what the file holds, and the save says so.
        let mut doc = base.clone();
        doc.shape_data_sets = Arc::new(asset_model());
        for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
            assert_eq!(parts(&written.bytes)[solution(1).as_str()], xml.as_bytes(), "{what}, {how}");
            assert!(written.warnings.iter().any(|w| w.contains("shape data sets were not saved")), "{what}, {how}: {:?}", written.warnings);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ sets the reader did not take

/// Reads with a cap on a solution part small enough that the sets are not read: they are held as the bytes they are.
fn read_without_the_sets(original: &[u8]) -> Document {
    let limits = diacraft_vsdx::Limits { max_solution_part_bytes: 100, ..diacraft_vsdx::Limits::default() };
    let (doc, report) = crate::read_with(original, &limits);
    assert!(doc.shape_data_sets.is_empty(), "the sets are not read");
    assert_eq!(report.warning_count("shape_data_sets_unreadable"), 1, "{:?}", report.warnings);
    doc
}

#[test]
fn sets_the_reader_did_not_take_are_not_replaced_by_either_writer() {
    for original in [drawing(), drawing_with_solutions(&[("Acme", ACME), ("CustomPropertySets", &part_xml(&asset_set(), ""))])] {
        let base = read_without_the_sets(&original);
        let mut doc = base.clone();
        doc.shape_data_sets = Arc::new(asset_model());
        add_set(&mut doc, "Pump");
        let held = sets_part(&original).1;
        for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
            assert_eq!(sets_part(&written.bytes).1, held, "{how}: the file's sets are as they were");
            assert!(written.warnings.iter().any(|w| w.contains("shape data sets were not saved")), "{how}: {:?}", written.warnings);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ the index the writers add to

/// The text of the part named by the relationship of the solutions index the drawing has, whatever its name.
fn solutions_index(bytes: &[u8]) -> (String, String) {
    let pkg = package(bytes);
    let rels = pkg.rels(DOC).unwrap();
    let target = rels.items.iter().find(|r| r.ty == format!("{VIS}solutions")).and_then(|r| r.target.clone()).expect("an index");
    let text = text_of(bytes, &target);
    (target, text)
}

#[test]
fn a_new_solutions_index_does_not_take_the_name_of_a_part_that_has_it() {
    let extra = Pkg::new().part(&index_name(), "application/xml", "<mine/>");
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    doc.shape_data_sets = Arc::new(asset_model());
    for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        assert_eq!(parts(&written.bytes)[&index_name()], b"<mine/>", "{how}: the part that was there stays");
        let (name, _) = solutions_index(&written.bytes);
        assert_ne!(name, index_name(), "{how}");
        let (back, report) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{how}: {:?}", report.warnings);
    }
}

/// An index whose one row declares the prefix of its `Rel` on itself: the root declares none.
fn drawing_with_a_row_that_declares_its_own_prefix() -> Vec<u8> {
    let index = format!(r#"<Solutions xmlns="{NS_2012}"><Solution Name="Acme"><Rel xmlns:r="{NS_R}" r:id="rId1"/></Solution></Solutions>"#);
    let extra = Pkg::new()
        .part(&index_name(), CT_SOLUTIONS, index)
        .rel(DOC, "rId90", &format!("{VIS}solutions"), "solutions/solutions.xml")
        .part(&solution(1), CT_SOLUTION, ACME)
        .rel(&index_name(), "rId1", &format!("{VIS}solution"), "solution1.xml");
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

/// Every prefixed attribute of the tree has its prefix declared on the element or above it.
pub(crate) fn unbound(el: &diacraft_opc::xml::El, declared: &mut Vec<String>, out: &mut Vec<String>) {
    let before = declared.len();
    declared.extend(el.attrs.iter().filter_map(|(k, _)| k.strip_prefix("xmlns:").map(str::to_owned)));
    for (name, _) in &el.attrs {
        if let Some((prefix, _)) = name.split_once(':')
            && !matches!(prefix, "xmlns" | "xml")
            && !declared.iter().any(|d| d == prefix)
        {
            out.push(name.clone());
        }
    }
    for child in el.elements() {
        unbound(child, declared, out);
    }
    declared.truncate(before);
}

#[test]
fn a_solution_row_added_to_such_an_index_binds_the_prefix_it_writes() {
    let original = drawing_with_a_row_that_declares_its_own_prefix();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    doc.shape_data_sets = Arc::new(asset_model());
    for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        let (_, text) = solutions_index(&written.bytes);
        let tree = diacraft_opc::xml::parse_with(text.as_bytes(), &diacraft_opc::xml::XmlLimits::default()).unwrap();
        let mut bad = Vec::new();
        unbound(&tree, &mut Vec::new(), &mut bad);
        assert!(bad.is_empty(), "{how}: {bad:?} in {text}");
        let (back, report) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{how}: {:?}", report.warnings);
    }
}
