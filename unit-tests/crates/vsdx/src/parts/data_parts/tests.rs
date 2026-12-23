use super::*;

#[test]
fn a_connection_string_gives_its_pairs_with_quoted_values() {
    let pairs = connection_pairs("Provider=P;Data Source=\"C:\\a;b\\c.xlsx\";Extended Properties=\"HDR=YES;Excel 12.0;\";Mode=Read");
    assert_eq!(pair(&pairs, "provider"), Some("P"));
    assert_eq!(pair(&pairs, "data source"), Some("C:\\a;b\\c.xlsx"));
    assert_eq!(pair(&pairs, "extended properties"), Some("HDR=YES;Excel 12.0;"));
    assert_eq!(pair(&pairs, "mode"), Some("Read"));
}

#[test]
fn a_value_is_quoted_so_that_it_reads_back() {
    for value in ["plain", "a;b", "say \"x\"", "it's", " padded ", "both \" and '"] {
        let pairs = connection_pairs(&format!("Data Source={};Mode=Read", quoted(value)));
        assert_eq!(pair(&pairs, "data source"), Some(value), "{value:?}");
        assert_eq!(pair(&pairs, "mode"), Some("Read"), "{value:?}");
    }
}

#[test]
fn only_a_command_that_selects_all_of_one_table_is_read() {
    assert_eq!(command_table("select * from `Costs$`").as_deref(), Some("Costs$"));
    assert_eq!(command_table("SELECT * FROM [Sheet1$];").as_deref(), Some("Sheet1$"));
    assert_eq!(command_table("select * from `a``b$`").as_deref(), Some("a`b$"));
    for not in
        ["select * from `Sheet2$` WHERE `ID` IS NOT NULL", "select ID from `a`", "select * from a", "select * from `a` , `b`", "delete from `a`"]
    {
        assert_eq!(command_table(not), None, "{not}");
    }
}

#[test]
fn a_table_is_a_sheet_a_range_or_a_name() {
    assert_eq!(selection_of("Costs$"), Some(("Costs".to_owned(), false)));
    assert_eq!(selection_of("Sheet1$A1:D20"), Some(("Sheet1!A1:D20".to_owned(), false)));
    assert_eq!(selection_of("My Sheet$A1:D20"), Some(("'My Sheet'!A1:D20".to_owned(), false)));
    assert_eq!(selection_of("Sheet1$$A$1:$D$20"), Some(("Sheet1!$A$1:$D$20".to_owned(), false)));
    assert_eq!(selection_of("Prices"), Some(("Prices".to_owned(), true)));
    assert_eq!(selection_of("a$b"), None);
}

#[test]
fn a_table_of_a_text_file_has_the_last_point_of_the_file_as_a_hash() {
    for (file, table) in [("costs.csv", "costs#csv"), ("a.b.csv", "a.b#csv"), ("a#b.csv", "a#b#csv"), ("x.tar.gz", "x.tar#gz"), ("costs", "costs")] {
        assert_eq!(table_of_file(file), table, "{file}");
        assert_eq!(file_of_table(table), file, "{table}");
    }
    // A table that keeps its point, which a person may have typed, is the file as it is.
    assert_eq!(file_of_table("a#b.csv"), "a#b.csv");
    assert_eq!(file_of_table("costs.csv"), "costs.csv");
}

#[test]
fn a_connection_file_is_never_the_text_file() {
    let (odc, csv) = (r"C:\lda\(Default) ld-a1#csv.odc", r"C:\lda\ld-a1.csv");
    assert!(is_connection_file(odc) && is_connection_file("a.ODC") && !is_connection_file(csv) && !is_connection_file("odc"));
    let folder = r"C:\lda\";
    assert_eq!(text_file_path(odc, folder, Some("ld-a1#csv")).as_deref(), Some(csv));
    assert_eq!(text_file_path(odc, folder, Some("ld-a1.csv")).as_deref(), Some(csv));
    assert_eq!(text_file_path(csv, "", Some("ld-a1.csv")).as_deref(), Some(csv));
    assert_eq!(text_file_path(odc, "", Some("ld-a1#csv")), None);
    assert_eq!(text_file_path(odc, folder, None), None);
    // The file name that says the file the folder and the table say keeps the spelling of its path.
    assert_eq!(text_file_path("c:/lda/ld-a1.csv", folder, Some("ld-a1#csv")).as_deref(), Some("c:/lda/ld-a1.csv"));
    assert_eq!(text_file_path("ld-a1.csv", ".", Some("ld-a1#csv")).as_deref(), Some("ld-a1.csv"));
    // The folder and the table are the file when the file name is another file's.
    assert_eq!(text_file_path(r"D:\other\x.csv", folder, Some("ld-a1#csv")).as_deref(), Some(csv));
}

#[test]
fn a_text_file_name_with_a_hash_keeps_its_spelling() {
    let folder = r"D:\data";
    assert_eq!(text_file_path(r"D:\data\report#2026", folder, Some("report#2026")).as_deref(), Some(r"D:\data\report#2026"));
    assert_eq!(text_file_path(r"D:\data\a.b#c", folder, Some("a#b#c")).as_deref(), Some(r"D:\data\a.b#c"));
    assert_eq!(text_file_path(r"D:\data\list.csv", folder, Some("list#csv")).as_deref(), Some(r"D:\data\list.csv"));
}

#[test]
fn a_column_name_that_is_no_xml_name_gets_one_of_its_own() {
    assert_eq!(attribute_names(&["ID", "Unit Cost", "c0", "c2", "ID"]), ["ID", "c3", "c4", "c2", "c5"]);
}
