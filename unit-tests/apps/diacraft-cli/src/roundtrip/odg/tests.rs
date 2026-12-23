use diacraft_odg::{DiffCounts, Dropped, ElementChange, HeaderChange, Moved, Unparsed, Warning};

use super::*;

#[test]
fn the_copy_report_gives_each_reason_that_has_bytes_by_its_word() {
    // A count, the bytes of each reason that has any, and the two other causes; nothing for a copy that is the file.
    let account = CopyAccount {
        exact: 3,
        rewritten: 1,
        rows_reordered: true,
        dropped: Dropped { unannounced: 64, archive_comment: 5, ..Dropped::default() },
        ..CopyAccount::default()
    };
    let mut report = json!({});
    copy_report(&mut report, &account);
    assert_eq!(report["bytes_dropped"], json!({ "count": 69, "reasons": { "unannounced": 64, "archive_comment": 5 } }));
    assert_eq!((report["headers_rewritten"].clone(), report["rows_reordered"].clone()), (json!(1), json!(true)));
    copy_report(&mut report, &CopyAccount::default());
    assert_eq!(report["bytes_dropped"], json!({ "count": 0, "reasons": {} }));
    assert_eq!((report["headers_rewritten"].clone(), report["rows_reordered"].clone()), (json!(0), json!(false)));
}

/// An element path whose path as written holds a person's word and whose label does not.
fn at(path: &str, label: &str) -> ElementPath {
    ElementPath { path: path.to_owned(), label: label.to_owned() }
}

#[test]
fn element_paths_and_part_names_a_person_made_up_are_not_in_the_report() {
    // The report shows the labels the comparison gives, never the paths as written, and part names by role: every place a list holds
    // a name is given one a person made up here.
    let page = "/office:document-content/office:body/office:drawing/draw:page[2]";
    let part = PartDiff {
        part: "Object Secret/content.xml".to_owned(),
        added: vec![at(&format!("{page}/x:Secret[3]"), &format!("{page}/(unlisted)[3]"))],
        removed: vec![at(&format!("{page}/draw:g/Secret"), &format!("{page}/draw:g/(unlisted)"))],
        changed: vec![ElementChange {
            path: format!("{page}/Secret:custom-shape[7]"),
            label: format!("{page}/draw:custom-shape[7]"),
            attributes: vec!["svg:x".to_owned(), "x:Secret".to_owned()],
            attribute_labels: vec!["svg:x", "(unlisted)"],
            attribute_count: 2,
            reordered: false,
            text: true,
        }],
        moved: vec![Moved { from: at("/x:Secret[1]", "/(unlisted)[1]"), to: at("/x:Secret[2]", "/(unlisted)[2]") }],
        whitespace: vec![at(&format!("{page}/Secret:x"), &format!("{page}/(unlisted)"))],
        counts: DiffCounts { added: 1, removed: 1, changed: 1, moved: 1, whitespace: 1 },
    };
    let diff = PackageDiff {
        parts: vec![part, PartDiff { part: "content.xml".to_owned(), ..PartDiff::default() }],
        bytes_only: vec!["Pictures/Secret plan.png".to_owned(), "Pictures/SecretPlan.png".to_owned()],
        unparsed: vec![Unparsed { part: "SecretPlan.xml".to_owned(), class: "xml_malformed" }],
        added: vec!["Secret/".to_owned(), "ObjectReplacements/Secret".to_owned()],
        headers_changed: vec![HeaderChange { name: "Basic/Secret.xml".to_owned(), fields: vec!["time"] }],
        ..PackageDiff::default()
    };
    let report = json!({ "parts": parts_report(&diff), "element_diff": element_report(&diff) });
    let all = report.to_string();
    assert!(!all.contains("Secret"), "{all}");
    assert_eq!(report["parts"]["bytes_only"], json!(["picture", "picture"]));
    assert_eq!(report["parts"]["added"], json!(["a part", "object"]));
    assert_eq!(report["parts"]["headers_changed"], json!([{ "part": "macro", "fields": ["time"] }]));
    let first = &report["element_diff"]["parts"][0];
    assert_eq!(first["part"], "object");
    assert_eq!(first["changed"][0]["path"], format!("{page}/draw:custom-shape[7]"));
    assert_eq!(first["changed"][0]["attributes"], json!(["svg:x", "(unlisted)"]));
    assert_eq!(first["added"], json!([format!("{page}/(unlisted)[3]")]));
    assert_eq!(report["element_diff"]["parts"][1]["part"], "content.xml");
    assert!(!parts_identical(&diff));
    assert!(parts_identical(&PackageDiff { methods_changed: vec!["content.xml".to_owned()], ..PackageDiff::default() }));
}

#[test]
fn warning_classes_keep_the_first_of_each_in_order() {
    let warnings =
        [Warning::BytesAfterEndRecord { count: 1 }, Warning::ManifestEntryIncomplete { count: 1 }, Warning::BytesAfterEndRecord { count: 2 }];
    assert_eq!(warning_classes(&warnings), ["bytes_after_end_record", "manifest_entry_incomplete"]);
}

#[test]
fn an_odg_is_told_by_its_extension_or_its_bytes() {
    assert!(is_odg(Path::new("a.ODG"), b""));
    assert!(is_odg(Path::new("a.otg"), b""));
    assert!(!is_odg(Path::new("a.vsdx"), b"not a package"));
    let all = [
        SaveError::NoFolder,
        SaveError::Denied,
        SaveError::NotAFile,
        SaveError::Link,
        SaveError::DanglingLink,
        SaveError::DiskFull,
        SaveError::NoRoom,
        SaveError::Failed,
    ];
    let words: std::collections::BTreeSet<&str> = all.iter().map(save_word).collect();
    assert_eq!(words.len(), all.len(), "a word for each");
}
