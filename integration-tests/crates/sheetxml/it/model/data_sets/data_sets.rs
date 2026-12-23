//! The data sets of a document in the `.diacraft` codec: the `data-recordsets` element, its round trip with every field of the model, and a row's values as one text.

use std::sync::Arc;

use diacraft_doc::data_sets::{
    Column, ColumnType, Conflict, ConflictKind, Connection, DataRecord, DataSet, DataSetParts, DataSets, FileRecord, Key, Link, LinkReplace,
    LinkRule, LinkTarget, ReadOnly, RecordMarkup, Row, SetsRecord, Settings, Sort, Source, SourceKind, WindowState,
};
use diacraft_doc::{Document, Passthrough, RawAttrs, RawElement, RawNode};
use diacraft_sheetxml::model::{DecodeNote, pack_cells, unpack_cells};
use proptest::prelude::*;

use crate::model::model_util::{pack, round_trip, unpack};

fn element(name: &str) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs([("A", "1")]), children: Vec::new() })
}

fn kept(name: &str) -> Passthrough {
    let mut out = Passthrough::new();
    out.push(1, element(name));
    out
}

fn connection(id: u32) -> Arc<Connection> {
    let attrs = RawAttrs::from_pairs([("FileName", "c.xlsx"), ("ConnectionString", "Provider=x;Data Source=\"a;b\""), ("Command", "select 1")]);
    Arc::new(Connection { id, attrs, kept: kept("Inside") })
}

/// Markup of each kind of record, with attributes, kept nodes and numbers that are none.
fn markup() -> Vec<RecordMarkup> {
    let column: Arc<str> = Arc::from("Unit Cost");
    let rule = LinkRule { column: Arc::clone(&column), target: LinkTarget::Field(Arc::from("Name")) };
    let records = [
        DataRecord::Set,
        DataRecord::Rel,
        DataRecord::Columns,
        DataRecord::Column(Arc::clone(&column)),
        DataRecord::Link { row: 3, page: 1, shape: 4 },
        DataRecord::Conflict { row: 8, page: 1, shape: 6 },
        DataRecord::Key(Arc::clone(&column)),
        DataRecord::KeyValue { column: Arc::clone(&column), row: 3 },
        DataRecord::Rule(rule),
        DataRecord::Rule(LinkRule { column, target: LinkTarget::Text }),
    ];
    records
        .into_iter()
        .map(|record| RecordMarkup {
            record,
            attrs: RawAttrs::from_pairs([("x:flag", "kept"), ("DisplayOrder", "first")]),
            kept: kept("Note"),
            unread: vec![(Arc::from("DisplayOrder"), 3)],
        })
        .collect()
}

/// A data set with something in every field.
fn full(id: u32, read_only: Option<ReadOnly>) -> DataSet {
    let mut cost = Column::new("Unit Cost", "_VisDM_Unit_Cost").of_type(ColumnType::Currency);
    cost.display_name = Arc::from("Cost");
    cost.order = 1;
    cost.width = 52;
    cost.visible = false;
    cost.unit = Some(Arc::from("CM"));
    cost.currency = Some(Arc::from("EUR"));
    cost.calendar = Some(3);
    cost.hyperlink = true;
    cost.raw = RawAttrs::from_pairs([("LangID", "de-AT")]);
    let source = Source {
        kind: SourceKind::Csv,
        path: Arc::from("/a/b.csv"),
        selection: Some(Arc::from("S")),
        named_range: true,
        headers: false,
        delimiter: Some('\t'),
        encoding: Some(Arc::from("utf-16")),
        columns_kept: Some(if read_only.is_none() { vec![Arc::from("ID")] } else { Vec::new() }),
        rows_left_out: vec![vec![Arc::from("a\tb"), Arc::from("")]],
    };
    let record = FileRecord {
        attrs: RawAttrs::from_pairs([("ReplaceLinks", "1")]),
        kept: kept("ADOData"),
        columns_attrs: RawAttrs::from_pairs([("Future", "x")]),
        connection: Some(connection(7)),
        command: Some(Arc::from("select * from `a`")),
        part: Some(Arc::from("/visio/data/recordset1.xml")),
        rel_id: Some(Arc::from("rId9")),
        rowset: read_only.map(|_| Arc::from(&b"<xml>\xff\x00</xml>"[..])),
        records: markup(),
    };
    let rows_read = read_only.is_none_or(ReadOnly::rows_read);
    let rows = if rows_read {
        vec![
            Row { id: 3, values: vec![Some(Box::from("a")), Some(Box::from("1\\2\t3\nq\"<&>"))].into_boxed_slice() },
            Row { id: 1, values: vec![None, Some(Box::from(""))].into_boxed_slice() },
        ]
    } else {
        Vec::new()
    };
    let mut set = DataSet::new(DataSetParts {
        id,
        name: Arc::from("Costs \"2\""),
        source: Some(source),
        columns: vec![Column::new("ID", "_VisDM_ID"), cost],
        rows,
        next_row_id: 9,
        key: Key::Columns(vec![Arc::from("Unit Cost"), Arc::from("ID")]),
        links: vec![Link { row: 3, page: 1, shape: 4 }, Link { row: 1, page: 2, shape: 4 }],
        conflicts: vec![
            Conflict { row: 3, page: 1, shape: 5, kind: ConflictKind::RowRepeated },
            Conflict { row: 8, page: 1, shape: 6, kind: ConflictKind::RowDeleted },
        ],
        settings: Settings {
            interval: 5,
            overwrite: true,
            no_conflict_window: true,
            replace_links: LinkReplace::Never,
            options: 20,
            time_refreshed: Some(Arc::from("2026-12-10T10:00:00")),
        },
        read_only,
        file: Some(record),
    })
    .unwrap();
    let rules = vec![
        LinkRule { column: Arc::from("ID"), target: LinkTarget::Field(Arc::from("Name")) },
        LinkRule { column: Arc::from("ID"), target: LinkTarget::Text },
        LinkRule { column: Arc::from("Unit Cost"), target: LinkTarget::Name },
    ];
    set.set_link_rules(rules).unwrap();
    set
}

fn drawing() -> Document {
    let sets = vec![full(1, None), full(2, Some(ReadOnly::Rows)), full(3, Some(ReadOnly::Query))];
    let sorts = vec![Sort { set: 1, column: Arc::from("ID"), ascending: false }];
    let window = WindowState { order: vec![3, 1, 2], active: Some(3), sorts, refresh_on_open: true };
    let mut sets = DataSets::from_parts(sets, 9, window).unwrap();
    sets.set_file_record(Some(SetsRecord {
        recordsets_part: Some(Arc::from("/visio/data/recordsets.xml")),
        connections_part: Some(Arc::from("/visio/data/connections.xml")),
        attrs: RawAttrs::from_pairs([("Future", "1")]),
        kept: kept("Other"),
        connections_attrs: RawAttrs::from_pairs([("Beside", "2")]),
        connections_kept: kept("More"),
        next_connection_id: 12,
        unused_connections: vec![connection(11)],
    }));
    let mut doc = Document::empty();
    doc.data_sets = Arc::new(sets);
    doc
}

#[test]
fn every_field_of_the_data_sets_comes_back_exactly() {
    let doc = drawing();
    let back = round_trip(&doc);
    assert_eq!(back.data_sets, doc.data_sets);
}

#[test]
fn a_column_with_an_empty_label_and_a_source_with_an_empty_path_come_back() {
    let mut column = Column::new("ID", "_VisDM_ID");
    column.display_name = Arc::from("");
    let source = Source {
        kind: SourceKind::Xlsx,
        path: Arc::from(""),
        selection: None,
        named_range: false,
        headers: true,
        delimiter: None,
        encoding: None,
        columns_kept: Some(vec![Arc::from("")]),
        rows_left_out: Vec::new(),
    };
    let set = DataSet::new(DataSetParts { id: 1, source: Some(source), columns: vec![column], ..DataSetParts::default() }).unwrap();
    let mut doc = Document::empty();
    doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, WindowState::default()).unwrap());
    assert_eq!(round_trip(&doc).data_sets, doc.data_sets);
}

#[test]
fn an_attribute_no_build_knows_on_an_element_of_a_data_set_is_counted_among_what_the_read_dropped() {
    let mut packed = pack(&drawing());
    let text = String::from_utf8(packed.document.clone()).unwrap();
    let elements = [
        "data-connections",
        "data-connection",
        "data-sort",
        "data-source",
        "data-kept",
        "data-left-out",
        "data-columns",
        "data-column",
        "data-row",
        "data-link",
        "data-conflict",
        "data-rule",
        "data-markup",
    ];
    let mut silent = Vec::new();
    for name in elements {
        let tag = format!("<diacraft:{name}");
        let at = text.match_indices(&tag).map(|(at, _)| at + tag.len()).find(|&end| text[end..].starts_with([' ', '>', '/']));
        let at = at.unwrap_or_else(|| panic!("no {name} in the part"));
        packed.document = format!("{} future=\"1\"{}", &text[..at], &text[at..]).into_bytes();
        let (_, notes) = unpack(&packed).unwrap();
        if notes != [DecodeNote::Unknown { count: 1 }] {
            silent.push((name, notes));
        }
    }
    assert!(silent.is_empty(), "dropped with no count: {silent:?}");
}

#[test]
fn a_drawing_with_no_data_set_writes_no_data_sets_element() {
    let packed = pack(&Document::new_blank());
    assert!(!String::from_utf8(packed.document).unwrap().contains("data-recordsets"));
}

#[test]
fn a_drawing_whose_data_sets_are_all_removed_keeps_the_next_number() {
    let mut doc = drawing();
    for id in 1..=3 {
        Arc::make_mut(&mut doc.data_sets).remove(id).unwrap();
    }
    Arc::make_mut(&mut doc.data_sets).set_file_record(None);
    assert_eq!(round_trip(&doc).data_sets.next_id(), 9);
}

#[test]
fn a_drawing_that_keeps_more_unused_connections_than_it_may_hold_data_sets_comes_back() {
    // The VSDX reader keeps up to 1,024 data connections, and those no data set names stay in the drawing's record: what the encoder writes, the decoder must read.
    let mut doc = drawing();
    let sets = Arc::make_mut(&mut doc.data_sets);
    let mut record = sets.file_record().cloned().unwrap();
    record.unused_connections = (100..165).map(connection).collect();
    sets.set_file_record(Some(record));
    let back = unpack(&pack(&doc));
    assert!(back.is_ok(), "a drawing with 65 unused connections does not read back: {:?}", back.as_ref().err());
    assert_eq!(back.unwrap().0.data_sets, doc.data_sets);
}

#[test]
fn the_values_of_a_row_are_one_text_with_blank_empty_tab_and_backslash_apart() {
    let values = [None, Some(""), Some("a\tb"), Some("c\\d"), Some("\\0")];
    let text = pack_cells(values);
    assert_eq!(text, "\\0\t\ta\\tb\tc\\\\d\t\\\\0");
    let back = unpack_cells(&text, 8).unwrap();
    assert_eq!(back.iter().map(Option::as_deref).collect::<Vec<_>>(), values);
    for bad in ["\\x", "a\\", "\\0a"] {
        assert_eq!(unpack_cells(bad, 8), None, "{bad:?}");
    }
    assert_eq!(unpack_cells("a\tb\tc", 2), None, "more values than the cap");
}

proptest! {
    #[test]
    fn any_values_come_back_from_their_text(values in proptest::collection::vec(proptest::option::of(any::<String>()), 1..12)) {
        let text = pack_cells(values.iter().map(Option::as_deref));
        prop_assert_eq!(unpack_cells(&text, values.len()), Some(values));
    }

    #[test]
    fn any_text_unpacks_or_is_refused_without_a_panic(text in any::<String>()) {
        if let Some(values) = unpack_cells(&text, 64) {
            prop_assert!(values.len() <= 64);
        }
    }
}
