//! What a rewrite of the data list keeps, and what a save does with a list DiaCraft could not read (vectors
//!). Every file here is made in the test.

use diacraft_vsdx::{WriteOptions, work};

use super::*;
use crate::parts::shape_data_sets::unbound;

/// The words.
const REFUSAL: &str =
    "this drawing's own data sets could not be read; saving a new one would hide them: save as a new file or remove the new data set";

/// A rowset of [`ROWSET`]'s columns and `rows` rows, each with a value in `ID` alone.
fn rowset_of(rows: usize) -> String {
    let (schema, _) = ROWSET.split_once("<rs:data>").unwrap();
    let data: String = (1..=rows).map(|n| format!(r#"<z:row c0="{n}" ID="value {n}"/>"#)).collect();
    format!("{schema}<rs:data>{data}</rs:data></xml>")
}

/// A drawing of `sets` data sets, each with the columns of [`record_set`], whose `Rel` all name the one rows part, of `rows` rows.
fn sets_on_one_rows_part(sets: u32, rows: usize, command: &str) -> Vec<u8> {
    let list: String = (1..=sets)
        .map(|id| {
            record_set(command, REL, "")
                .replacen(r#"ID="1""#, &format!(r#"ID="{id}""#), 1)
                .replacen(r#"Name="Costs""#, &format!(r#"Name="Costs {id}""#), 1)
                .replacen(r#"NextRowID="4""#, &format!(r#"NextRowID="{}""#, rows + 1), 1)
        })
        .collect();
    let root = format!(r#"<DataRecordSets xmlns="{NS_2012}" xmlns:r="{NS_R}" NextID="{}" xml:space="preserve">{list}</DataRecordSets>"#, sets + 1);
    with_parts(&root, command, &rowset_of(rows))
}

// ------------------------------------------------------------------------------------------------------------ a rows part that many sets name

#[test]
fn a_rows_part_that_many_data_sets_name_is_parsed_once() {
    const ROWS: usize = 2_000;
    const COMMAND: &str = "select * from `Costs$`";
    work::reset();
    let (one, _) = read_ok(&sets_on_one_rows_part(1, ROWS, COMMAND));
    let events_one = work::xml_events_read();
    assert!(one.data_sets.get(1).is_some(), "the one data set reads");
    work::reset();
    let (many, _) = read_ok(&sets_on_one_rows_part(60, ROWS, COMMAND));
    let events_many = work::xml_events_read();
    assert!(
        events_many < events_one.saturating_mul(2),
        "60 data sets on one rows part read {events_many} XML events where one data set reads {events_one}"
    );
    assert!(many.data_sets.get(60).is_some_and(|s| s.rows().len() == ROWS), "each set has the rows");
}

#[test]
fn read_only_data_sets_that_share_a_rows_part_share_its_bytes() {
    let (doc, _) = read_ok(&sets_on_one_rows_part(2, 3, WHERE));
    let bytes = |id| doc.data_sets.get(id).unwrap().file_record().unwrap().rowset.clone().expect("a read-only set keeps its rows");
    assert!(Arc::ptr_eq(&bytes(1), &bytes(2)), "one copy of the part's bytes for both");
}

#[test]
fn the_data_parts_a_read_parses_count_against_its_xml_bytes() {
    let rows = rowset_of(2_000);
    let (doc, report) = read_ok(&sets_on_one_rows_part(1, 2_000, "select * from `Costs$`"));
    assert!(doc.data_sets.get(1).is_some_and(|s| s.rows().len() == 2_000), "the rows part was parsed");
    let (_, plain) = read_ok(&base().build());
    let without = plain.stats.xml_bytes;
    assert!(
        report.stats.xml_bytes >= without.saturating_add(rows.len() as u64),
        "the read counted {} bytes of XML, the drawing without data {without}: the {} bytes of the rows part were parsed and not counted",
        report.stats.xml_bytes,
        rows.len()
    );
}

// ------------------------------------------------------------------------------------------------------------ a list DiaCraft could not read

/// A list whose one data set has no `ID`: held as bytes.
fn held_list() -> Vec<u8> {
    let set = record_set("select * from `Costs$`", REL, LINKS).replace(r#"<DataRecordSet ID="1" "#, "<DataRecordSet ");
    with_parts(&list_xml(&set), "select * from `Costs$`", ROWSET)
}

fn held_drawing_with_a_new_set() -> (Vec<u8>, Document) {
    let original = held_list();
    let (mut doc, report) = read_ok(&original);
    assert_eq!(report.warning_count("data_sets_unreadable"), 1, "the list is held as bytes: {:?}", report.warnings);
    add_costs(&mut doc, key(&["ID"]));
    (original, doc)
}

fn save_as_options() -> WriteOptions {
    WriteOptions { save_as: true, ..options(false) }
}

fn save_as(doc: &Document, original: &[u8]) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &save_as_options()).unwrap_or_else(|e| panic!("the save refused: {e}"))
}

/// The relationships of the document that lead to a data list or its connections, as `(type word, target)`.
fn data_rels(bytes: &[u8]) -> Vec<(String, String)> {
    let rels = xml(bytes, &diacraft_opc::name::rels_part_name(DOCUMENT));
    rels.elements()
        .filter_map(|r| {
            let ty = r.attr("Type")?.rsplit('/').next()?;
            (ty == "recordsets" || ty == "connections").then(|| (ty.to_owned(), r.attr("Target").unwrap().to_owned()))
        })
        .collect()
}

/// The written file holds the drawing's own data set alone: one list, one rows part, one connection, none of the old ones.
fn holds_the_new_set_alone(written: &Written) {
    let (back, report) = read_ok(&written.bytes);
    assert!(report.warning_counts.keys().all(|class| !class.starts_with("data_")), "{:?}", report.warnings);
    assert_eq!(back.data_sets.iter().map(|s| s.name().to_owned()).collect::<Vec<_>>(), ["c"]);
    let data: Vec<String> = parts(&written.bytes).keys().filter(|name| name.contains("/data/") && !name.contains("_rels")).cloned().collect();
    assert_eq!(data.len(), 3, "the list, the rows and the connection: {data:?}");
    let all = parts(&written.bytes);
    for (name, bytes) in &all {
        assert!(!String::from_utf8_lossy(bytes).contains("2026-01-02T03:04:05"), "{name} holds the file's own list");
    }
    assert_eq!(data_rels(&written.bytes).len(), 2, "{:?}", data_rels(&written.bytes));
}

#[test]
fn drs_v7_a_save_that_would_hide_an_unread_list_is_refused_in_words() {
    let (original, doc) = held_drawing_with_a_new_set();
    let refused = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: None }), &options(false));
    let error = refused.map(|w| w.warnings).expect_err("the save is refused");
    assert_eq!(error.to_string(), REFUSAL);
}

#[test]
fn drs_v7_save_as_writes_the_drawings_sets_and_says_the_unread_list_is_left_out() {
    let (original, doc) = held_drawing_with_a_new_set();
    for written in [save_as(&doc, &original), model_write(&doc, false)] {
        holds_the_new_set_alone(&written);
        assert!(written.warnings.iter().any(|w| w.contains("data sets") && w.contains("not in")), "{:?}", written.warnings);
    }
}

#[test]
fn drs_v7_the_next_save_into_the_new_file_works_and_brings_nothing_back() {
    let (original, mut doc) = held_drawing_with_a_new_set();
    let first = save_as(&doc, &original);
    Arc::make_mut(&mut doc.data_sets).rename(1, "Prices").unwrap();
    let second = write_with(&doc, Some(&OriginalBytes { bytes: &first.bytes, baseline: Some(&first.document) }), &options(false))
        .unwrap_or_else(|e| panic!("the second save refused: {e}"));
    let (back, report) = read_ok(&second.bytes);
    assert!(report.warning_counts.keys().all(|class| !class.starts_with("data_")), "{:?}", report.warnings);
    assert_eq!(back.data_sets.iter().map(|s| s.name().to_owned()).collect::<Vec<_>>(), ["Prices"]);
}

#[test]
fn drs_v7_with_the_new_set_removed_a_save_keeps_the_files_list_as_the_parts_it_is() {
    let (original, mut doc) = held_drawing_with_a_new_set();
    Arc::make_mut(&mut doc.data_sets).remove(1);
    for written in [save_into(&doc, &original), model_write(&doc, false)] {
        assert_eq!(data_rels(&written.bytes), data_rels(&original), "the file's own list and connections are still named");
        for part in [CONNECTIONS, RECORDSETS, ROWS1] {
            assert_eq!(parts(&written.bytes)[part], parts(&original)[part], "{part}");
        }
    }
}

#[test]
fn a_connections_part_held_as_bytes_with_no_list_is_not_hidden_either() {
    let extra = Pkg::new().part(CONNECTIONS, CT_CONNECTIONS, connections_xml("select * from `Costs$`")).rel(
        DOCUMENT,
        "rId92",
        &format!("{VIS}connections"),
        "data/connections.xml",
    );
    let original = base().with(extra).build();
    let (mut doc, _) = read_ok(&original);
    add_costs(&mut doc, key(&["ID"]));
    let refused = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: None }), &options(false));
    assert_eq!(refused.map(|w| w.warnings).map_err(|e| e.to_string()), Err(REFUSAL.to_owned()));
    holds_the_new_set_alone(&save_as(&doc, &original));
}

#[test]
fn a_list_of_another_writers_namespace_is_not_hidden_either() {
    let list = list_xml(&record_set("select * from `Costs$`", REL, LINKS)).replace(NS_2012, "urn:example:other");
    let original = with_parts(&list, "select * from `Costs$`", ROWSET);
    let (mut doc, _) = read_ok(&original);
    add_costs(&mut doc, key(&["ID"]));
    let refused = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: None }), &options(false));
    assert_eq!(refused.map(|w| w.warnings).map_err(|e| e.to_string()), Err(REFUSAL.to_owned()));
}

#[test]
fn leaving_an_unread_list_out_takes_no_part_that_something_else_names() {
    // The unread list's rows relationship leads to the drawing's page.
    let set = record_set("select * from `Costs$`", REL, "").replace(r#"<DataRecordSet ID="1" "#, "<DataRecordSet ");
    let extra = Pkg::new()
        .part(RECORDSETS, CT_RECORDSETS, list_xml(&set))
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), "../pages/page1.xml");
    let original = base().with(extra).build();
    let (mut doc, _) = read_ok(&original);
    add_costs(&mut doc, key(&["ID"]));
    for written in [save_as(&doc, &original), model_write(&doc, false)] {
        assert!(parts(&written.bytes).keys().any(|name| name.ends_with("/pages/page1.xml")), "the page stays");
        assert!(read_ok(&written.bytes).0.page(0).is_some_and(|p| p.shapes.len() == 3), "and its shapes");
    }
}

/// A Save As of a file that holds a list the read took and one it did not leaves the second out and keeps the first's relationships: the drawing's data sets are in the file it makes.
#[test]
fn save_as_keeps_the_relationships_of_the_list_it_read_beside_one_it_did_not() {
    let command = "select * from `Costs$`";
    let unread = list_xml(&record_set(command, REL, "").replace(r#"<DataRecordSet ID="1" "#, "<DataRecordSet "));
    let extra = Pkg::new()
        .part(CONNECTIONS, CT_CONNECTIONS, connections_xml(command))
        .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
        .part(RECORDSETS, CT_RECORDSETS, list_xml(&record_set(command, REL, LINKS)))
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .part(ROWS1, CT_ROWS, ROWSET)
        .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), "recordset1.xml")
        .part(&RECORDSETS.replace("recordsets.xml", "other.xml"), CT_RECORDSETS, unread)
        .rel(DOCUMENT, "rId94", &format!("{VIS}recordsets"), "data/other.xml");
    let original = base().with(extra).build();
    let (mut doc, report) = read_ok(&original);
    assert_eq!(doc.data_sets.len(), 1, "the first list is read: {:?}", report.warnings);
    add_costs(&mut doc, key(&["ID"]));
    for written in [save_as(&doc, &original), model_write(&doc, false)] {
        let (back, report) = read_ok(&written.bytes);
        assert_eq!(back.data_sets.len(), 2, "{:?}", report.warnings);
    }
}

/// What each way of saving `doc` (read from `original`) gives: nothing when the file holds the page's three shapes and `sets` data sets, else what went wrong.
fn saved_wrong(doc: &Document, original: &[u8], sets: usize, label: &str) -> Vec<String> {
    let saves = [
        ("save into", write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &options(false))),
        ("save as", write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &save_as_options())),
        ("model", write_with(doc, None, &options(false))),
    ];
    let mut wrong = Vec::new();
    for (path, written) in saves {
        let outcome = match written {
            Err(e) => format!("refused: {e}"),
            Ok(w) => match diacraft_vsdx::read(&w.bytes, &Limits::default()) {
                Ok((back, _)) if back.page(0).is_some_and(|p| p.shapes.len() == 3) && back.data_sets.len() == sets => continue,
                Ok((back, _)) => {
                    format!("written, {} shapes and {} sets read back", back.page(0).map_or(0, |p| p.shapes.len()), back.data_sets.len())
                }
                Err(e) => format!("written, does not read: {e}"),
            },
        };
        wrong.push(format!("{label} {path}: {outcome}"));
    }
    wrong
}

#[test]
fn leaving_out_an_unread_list_that_is_a_relationships_part_keeps_that_part() {
    // The document's own relationship to its data list leads to a relationships part: of the document, or of the package.
    let mut wrong = Vec::new();
    for target in ["_rels/document.xml.rels", "../_rels/.rels"] {
        let extra = Pkg::new().rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), target);
        let original = base().with(extra).build();
        let (mut doc, _) = read_ok(&original);
        add_costs(&mut doc, key(&["ID"]));
        wrong.extend(saved_wrong(&doc, &original, 1, target).into_iter().filter(|w| !w.contains("save into: refused: this drawing's own data sets")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_embedding_let_go_takes_no_relationships_part_its_picture_row_names() {
    // An embedded package that a page names, whose own picture row leads to a relationships part; the drawing then lets the embedding go (Convert to Group).
    let mut wrong = Vec::new();
    for target in ["../_rels/document.xml.rels", "../../_rels/.rels"] {
        let extra = Pkg::new()
            .part("/visio/embeddings/Drawing1.vsdx", "application/vnd.ms-visio.drawing", [b'P', b'K', 3, 4]) // brand-ok: a content type the format defines
            .rel(
                "/visio/pages/page1.xml",
                "rId50",
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/package",
                "../embeddings/Drawing1.vsdx",
            )
            .rel("/visio/embeddings/Drawing1.vsdx", "rId1", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image", target);
        let original = base().with(extra).build();
        let (mut doc, _) = read_ok(&original);
        assert!(doc.parts.iter().any(|p| &*p.name == "/visio/embeddings/Drawing1.vsdx"), "{target}: the embedding is held");
        doc.parts = doc.parts.iter().filter(|p| &*p.name != "/visio/embeddings/Drawing1.vsdx").cloned().collect();
        wrong.extend(saved_wrong(&doc, &original, 0, target));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ------------------------------------------------------------------------------------------------------------ what the model has no field for

/// The drawing with its list renamed, and the list as a save into the file and a save from the model write it.
fn renamed_lists(original: &[u8]) -> [(El, Vec<String>); 2] {
    let (mut doc, report) = read_ok(original);
    assert!(report.warning_counts.keys().all(|class| !class.starts_with("data_link")), "{:?}", report.warnings);
    Arc::make_mut(&mut doc.data_sets).rename(1, "Prices").unwrap();
    [save_into(&doc, original), model_write(&doc, false)].map(|w| (xml(&w.bytes, RECORDSETS), w.warnings))
}

/// A list with an attribute and an element DiaCraft has no field for on each of its records, the prefix `x` declared on the record it is on or on the root.
fn marked_list(command: &str) -> Vec<u8> {
    let links = r#"<PrimaryKey ColumnNameID="ID" key="kept"><RowKeyValue RowID="1" Value="a" kv="kept"/><KeyNote xmlns="urn:example:x"/></PrimaryKey><RowMap RowID="1" PageID="0" ShapeID="3" Extra="kept" q:mark="kept"/><RowMap RowID="3" PageID="0" ShapeID="4" xmlns:y="urn:example:y" y:flag="kept"><y:Inside/></RowMap><RefreshConflict RowID="2" ShapeID="5" PageID="0" why="kept"/><AutoLinkComparison ColumnName="ID" ContextType="2" ContextTypeLabel="Name" rule="kept"/>"#;
    let set = record_set(command, r#"<Rel r:id="rId1" rel="kept"><x:RelNote/></Rel>"#, links)
        .replace("</DataColumns>", r#"<ColumnsNote xmlns="urn:example:x" n="1"/></DataColumns>"#)
        .replace(r#"DisplayOrder="0"/>"#, r#"DisplayOrder="0"><ColumnNote xmlns="urn:example:x"/></DataColumn>"#);
    let list = format!(
        r#"<DataRecordSets xmlns="{NS_2012}" xmlns:r="{NS_R}" xmlns:q="{NS_R}" xmlns:x="urn:example:x" NextID="3" ActiveRecordsetID="1" DataWindowOrder="1;" xml:space="preserve">{set}</DataRecordSets>"#
    );
    with_parts(&list, command, ROWSET)
}

fn lost_marks(set: &El) -> Vec<&'static str> {
    let mut lost = Vec::new();
    let mut want = |ok: bool, what| {
        if !ok {
            lost.push(what);
        }
    };
    let maps = named(set, "RowMap");
    want(maps.iter().any(|m| m.attr("Extra") == Some("kept")), "RowMap@Extra");
    want(maps.iter().any(|m| m.attr("q:mark") == Some("kept")), "RowMap@q:mark");
    want(maps.iter().any(|m| m.attr("y:flag") == Some("kept") && m.elements().any(|e| e.local() == "Inside")), "RowMap y:flag and child");
    let columns = one(set, "DataColumns");
    want(columns.elements().any(|e| e.local() == "ColumnsNote"), "ColumnsNote");
    want(named(columns, "DataColumn").iter().any(|c| c.elements().any(|e| e.local() == "ColumnNote")), "DataColumn child");
    let rel = one(set, "Rel");
    want(rel.attr("rel") == Some("kept") && rel.elements().any(|e| e.local() == "RelNote"), "Rel@rel and child");
    let key = one(set, "PrimaryKey");
    want(key.attr("key") == Some("kept") && key.elements().any(|e| e.local() == "KeyNote"), "PrimaryKey@key and child");
    want(named(key, "RowKeyValue").iter().any(|v| v.attr("kv") == Some("kept")), "RowKeyValue@kv");
    want(named(set, "RefreshConflict").iter().any(|c| c.attr("why") == Some("kept")), "RefreshConflict@why");
    want(named(set, "AutoLinkComparison").iter().any(|c| c.attr("rule") == Some("kept")), "AutoLinkComparison@rule");
    lost
}

#[test]
fn drs_v6_markup_of_every_record_survives_a_change_that_rewrites_the_list() {
    for command in ["select * from `Costs$`", WHERE] {
        for (list, warnings) in renamed_lists(&marked_list(command)) {
            let lost = lost_marks(one(&list, "DataRecordSet"));
            // A read-only data set keeps its key's elements and its links as they are, and its key values are the file's.
            assert!(lost.is_empty(), "{command}: the rewrite dropped {lost:?}: {warnings:?}");
            let mut bad = Vec::new();
            unbound(&list, &mut Vec::new(), &mut bad);
            assert!(bad.is_empty(), "{command}: prefixes with no declaration: {bad:?}");
        }
    }
}

#[test]
fn drs_v6_the_markup_of_a_link_goes_with_the_link() {
    let original = marked_list("select * from `Costs$`");
    let (mut doc, _) = read_ok(&original);
    edit(&mut doc, 1, |s| {
        s.unlink(0, 3);
        s.unlink(0, 4);
    });
    let list = xml(&save_into(&doc, &original).bytes, RECORDSETS);
    let set = one(&list, "DataRecordSet");
    assert!(named(set, "RowMap").is_empty());
    assert!(one(set, "DataColumns").elements().any(|e| e.local() == "ColumnsNote"), "the rest stays");
}

#[test]
fn drs_v6_the_elements_of_a_connection_survive_a_rewrite() {
    let connections = connections_xml("select * from `Costs$`")
        .replace(r#"Timeout="30"/>"#, r#"Timeout="30"><Note xmlns="urn:example:x" k="kept"/></DataConnection>"#);
    let extra = Pkg::new()
        .part(CONNECTIONS, CT_CONNECTIONS, connections)
        .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
        .part(RECORDSETS, CT_RECORDSETS, list_xml(&record_set("select * from `Costs$`", REL, LINKS)))
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .part(ROWS1, CT_ROWS, ROWSET)
        .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), "recordset1.xml");
    let original = base().with(extra).build();
    let (mut doc, _) = read_ok(&original);
    Arc::make_mut(&mut doc.data_sets).rename(1, "Prices").unwrap();
    for written in [save_into(&doc, &original), model_write(&doc, false)] {
        let list = xml(&written.bytes, CONNECTIONS);
        let note = one(one(&list, "DataConnection"), "Note");
        assert_eq!(note.attr("k"), Some("kept"));
    }
}

/// A list may repeat a conflict: what the file held on one of them is written on one, not on each.
#[test]
fn drs_v6_the_markup_of_a_repeated_conflict_is_written_once() {
    let rest = r#"<RefreshConflict RowID="2" ShapeID="5" PageID="0"/><RefreshConflict RowID="2" ShapeID="5" PageID="0" why="kept"/>"#;
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", REL, rest)), "select * from `Costs$`", ROWSET);
    for (list, warnings) in renamed_lists(&original) {
        let conflicts = named(one(&list, "DataRecordSet"), "RefreshConflict");
        assert_eq!(conflicts.len(), 2, "{warnings:?}");
        assert_eq!(conflicts.iter().filter(|c| c.attr("why").is_some()).count(), 1);
    }
}

/// The list of [`another_programs`], with each value DiaCraft reads as a number made no number.
fn odd_numbers() -> Vec<u8> {
    let set = record_set("select * from `Costs$`", REL, "")
        .replace(r#"ConnectionID="1""#, r#"ConnectionID="first""#)
        .replace(r#"NextRowID="4""#, r#"NextRowID="next" RefreshInterval="often" Options="x""#)
        .replace(r#"DisplayWidth="52" DisplayOrder="0""#, r#"DisplayWidth="wide" DisplayOrder="first""#);
    with_parts(&list_xml(&set), "select * from `Costs$`", ROWSET)
}

#[test]
fn drs_v8_a_value_that_is_no_number_is_written_back_as_it_was() {
    let original = odd_numbers();
    let (doc, _) = read_ok(&original);
    let set = doc.data_sets.get(1).expect("the list reads");
    assert_eq!((set.settings().interval, set.settings().options), (0, 0), "counts as absent for what is shown");
    for (list, warnings) in renamed_lists(&original) {
        let set = one(&list, "DataRecordSet");
        for (name, value) in [("ConnectionID", "first"), ("NextRowID", "next"), ("RefreshInterval", "often"), ("Options", "x")] {
            assert_eq!(set.attr(name), Some(value), "{name}: {warnings:?}");
        }
        let column = named(one(set, "DataColumns"), "DataColumn")[0];
        assert_eq!((column.attr("DisplayWidth"), column.attr("DisplayOrder")), (Some("wide"), Some("first")));
    }
}

#[test]
fn drs_v8_a_value_that_is_no_number_gives_way_to_one_a_command_sets() {
    let original = odd_numbers();
    let (mut doc, _) = read_ok(&original);
    edit(&mut doc, 1, |s| {
        s.settings_mut().interval = 5;
        s.settings_mut().options = 3;
        s.set_column_width("ID", 200).unwrap();
    });
    let list = xml(&save_into(&doc, &original).bytes, RECORDSETS);
    let set = one(&list, "DataRecordSet");
    assert_eq!((set.attr("RefreshInterval"), set.attr("Options")), (Some("5"), Some("3")));
    let column = named(one(set, "DataColumns"), "DataColumn")[0];
    assert_eq!(column.attr("DisplayWidth"), Some("200"));
    assert_eq!(column.attr("DisplayOrder"), Some("first"), "the one not changed");
}

#[test]
fn drs_v8_a_link_or_a_conflict_that_lacks_a_number_is_dropped_with_a_note() {
    let rest = r#"<RowMap RowID="1" ShapeID="3"/><RefreshConflict RowID="2" PageID="0"/><RowMap RowID="3" PageID="x" ShapeID="4"/>"#;
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", REL, rest)), "select * from `Costs$`", ROWSET);
    let (doc, report) = read_ok(&original);
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!((set.link_count(), set.conflicts().len()), (0, 0));
    assert!(report.warning_counts.contains_key("data_link_dropped"), "{:?}", report.warnings);
}

// ------------------------------------------------------------------------------------------------------------ a list too large to write (F7)

#[test]
fn a_list_that_no_read_would_take_is_refused_before_it_is_built() {
    const KEYS: usize = 64;
    const ROWS: usize = 600;
    let shapes: String = (1..=ROWS).map(|id| format!(r#"<Shape ID="{id}" Type="Shape"/>"#)).collect();
    let original = VsdxBuilder::new().page(PageSpec::new(0, "Page-1").shapes(&shapes)).build();
    let (mut doc, _) = read_ok(&original);
    let columns: Vec<Column> = (0..KEYS).map(|c| Column::new(format!("c{c}").as_str(), format!("_c{c}").as_str())).collect();
    let value = "v".repeat(2_000);
    let rows = (0..ROWS).map(|_| cells(&vec![value.as_str(); KEYS])).collect();
    let new = NewDataSet {
        name: "big".to_owned(),
        source: Some(workbook("c.xlsx", "Costs")),
        columns,
        rows,
        key: Key::Columns((0..KEYS).map(|c| Arc::from(format!("c{c}"))).collect()),
        time_refreshed: None,
    };
    let id = Arc::make_mut(&mut doc.data_sets).add(new).unwrap();
    for shape in 1..=ROWS as u32 {
        link(&mut doc, id, shape, shape);
    }
    for refused in
        [write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: None }), &options(false)), write_with(&doc, None, &options(false))]
    {
        let refused = refused.map(|w| w.warnings).map_err(|e| (e.class(), e.to_string()));
        assert!(matches!(&refused, Err(("write_limit", words)) if words.contains("data")), "{refused:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------ connection numbers

#[test]
fn a_next_id_at_the_last_number_gives_each_connection_a_number_of_its_own() {
    let extra = Pkg::new()
        .part(CONNECTIONS, CT_CONNECTIONS, connections_xml("select * from `Costs$`").replace(r#"NextID="2""#, r#"NextID="4294967295""#))
        .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
        .part(RECORDSETS, CT_RECORDSETS, list_xml(&record_set("select * from `Costs$`", REL, "")))
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .part(ROWS1, CT_ROWS, ROWSET)
        .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), "recordset1.xml");
    let original = base().with(extra).build();
    let (mut doc, _) = read_ok(&original);
    let first = add_costs(&mut doc, key(&["ID"]));
    edit(&mut doc, first, |s| s.set_source(Some(workbook("first.xlsx", "One"))));
    let second = add_costs(&mut doc, key(&["ID"]));
    edit(&mut doc, second, |s| s.set_source(Some(workbook("second.xlsx", "Two"))));
    for written in [save_into(&doc, &original), model_write(&doc, false)] {
        let ids: Vec<String> = named(&xml(&written.bytes, CONNECTIONS), "DataConnection").iter().map(|c| c.attr("ID").unwrap().to_owned()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{ids:?}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.data_sets.get(first).unwrap().source(), Some(&workbook("first.xlsx", "One")));
        assert_eq!(back.data_sets.get(second).unwrap().source(), Some(&workbook("second.xlsx", "Two")));
    }
}
