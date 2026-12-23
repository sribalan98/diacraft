//! A degrees-minutes literal's minute mark is not the opening quote of a quoted name: a `Pages[...]` qualifier after it is still found.

use diacraft_formula::{Index, page_index_spans};

fn found(source: &str) -> Vec<(String, Index)> {
    page_index_spans(source).into_iter().map(|s| (source.get(s.inside).unwrap().to_owned(), s.index)).collect()
}

#[test]
fn a_page_qualifier_after_a_degrees_literal_is_found() {
    assert_eq!(found("10°15'+Pages[Site-2]!Sheet.5!Width"), [("Site-2".to_owned(), Index::Name("Site-2".into()))]);
    assert_eq!(found("10.25°15'+Pages[2]!Sheet.5!Width"), [("2".to_owned(), Index::Number(2))]);
    // The minute mark does not hide a quoted name that follows it either.
    assert_eq!(found("10°15'&'Pages[Hidden]'!Width+Pages[Shown]!Sheet.5!Height"), [("Shown".to_owned(), Index::Name("Shown".into()))]);
    assert_eq!(found("10°15'30\"+Pages[Site-2]!Sheet.5!Width"), [("Site-2".to_owned(), Index::Name("Site-2".into()))]);
    assert_eq!(found("10.25°15'30\"+Pages[2]!Sheet.5!Width"), [("2".to_owned(), Index::Number(2))]);
    assert_eq!(found("10°15'30\"&'Pages[Hidden]'!Width+Pages[Shown]!Sheet.5!Height"), [("Shown".to_owned(), Index::Name("Shown".into()))]);
}

#[test]
fn a_quote_that_does_not_follow_a_degrees_literal_still_opens_a_quoted_name() {
    for source in ["'Pages[A]'!Width", "10°'Pages[A]'!Width", "10'Pages[A]'!Width"] {
        assert_eq!(found(source), [], "{source}");
    }
}

#[test]
fn a_degrees_literal_right_after_a_word_operator_hides_no_reference() {
    // `_GT_` and its like need no blank after them: the parser reads `_GT_10°15'` as an operator and a literal.
    for operator in ["_LT_", "_LE_", "_GT_", "_GE_", "_EQ_", "_NE_"] {
        let source = format!("IF(Angle {operator}10°15',1,2)+Pages[Site-2]!Sheet.5!Width");
        assert!(diacraft_formula::parse(&source).is_parsed(), "{source}");
        assert_eq!(found(&source), [("Site-2".to_owned(), Index::Name("Site-2".into()))], "{source}");
    }
}
