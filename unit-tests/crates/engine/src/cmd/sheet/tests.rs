use super::*;

/// Every key of a command's params doc is its own entry, and the sheet's five are on each.
#[test]
fn the_params_docs_list_the_five_sheet_keys_and_each_command_its_own() {
    for spec in specs() {
        let keys = super::super::param_keys(spec.params).unwrap();
        for key in ["id", "page", "master", "style", "document"] {
            assert!(keys.contains(&key), "{} takes {key}", spec.id);
        }
        assert_eq!(spec.journal, spec.id.starts_with("sheet.set_"), "{}: a read is no journal entry and a write is one", spec.id);
    }
    let read = super::super::param_keys(specs()[0].params).unwrap();
    assert_eq!(&read[5..], ["sections", "from", "count", "all"]);
}

#[test]
fn a_class_has_a_word_and_a_kind_has_a_word() {
    assert_eq!(sheetview::class_word(diacraft_doc::CellClass::ShapeOnly), "shape-only");
    assert_eq!(kind_word(diacraft_doc::ValueKind::Length), "length");
}
