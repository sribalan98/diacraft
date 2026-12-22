use super::*;

fn term(row: RowName, generation: u8) -> Term {
    Term { row, generation }
}

#[test]
fn a_term_prints_and_reads_back_for_every_generation_and_a_spread_of_rows() {
    for generation in 1..=MAX_GENERATION {
        for row in [RowName::Number(1), RowName::Number(256), RowName::Number(u32::MAX), RowName::Name("Row_3".into()), RowName::Name("X5".into())] {
            let t = term(row.clone(), generation);
            let back = parse_term(&print_term(&t)).unwrap();
            assert_eq!(back, RawTerm { generation: u32::from(generation), row }, "{}", print_term(&t));
        }
    }
}

#[test]
fn a_term_of_another_shape_is_none() {
    for text in [
        "",
        "1",
        "1*",
        "1*Connections",
        "1*Connections.",
        "1*Connections.X",
        "1*Connections.X-1",
        "1*Connections.X 1",
        "+1*Connections.X1",
        "1*Connections.X1.X.X",
        "x*Connections.X1",
        "1*Connections.X01",
        "01*Connections.X1",
        "1*Connections..X",
        "1*Connections. .X",
        "1*Connections.a b.X",
        "11111111111*Connections.X1",
        "1*Connections.X11111111111",
    ] {
        assert_eq!(parse_term(text), None, "{text:?}");
    }
    // A number past u32 is a number that names no row, and a generation past u32 one no generation is: the term is void and not the marker.
    assert_eq!(parse_term("4294967296*Connections.X4294967296"), Some(RawTerm { generation: u32::MAX, row: RowName::Number(0) }));
    assert_eq!(parse_term("0*Connections.X0"), Some(RawTerm { generation: 0, row: RowName::Number(0) }));
}

#[test]
fn a_generation_is_found_by_the_spelling_of_the_term_and_not_in_any_case() {
    let marker = Marker::with_terms(vec![term(RowName::Name("Row_5".into()), 2), term(RowName::Number(3), 1)]).unwrap();
    assert_eq!(marker.generation_of(&RowName::Name("Row_5".into())), 2);
    for other in ["ROW_5", "row_5", "rOw_5", "Row_6", ""] {
        assert_eq!(marker.generation_of(&RowName::Name(other.into())), 0, "{other}");
    }
    assert_eq!((marker.generation_of(&RowName::Number(3)), marker.generation_of(&RowName::Number(4))), (1, 0));
    let first = Marker::with_terms(vec![term(RowName::Number(1), 4)]).unwrap();
    assert_eq!(first.generation_of(&RowName::Default), 4, "a reference with no row is row 1");
}

#[test]
fn a_name_that_is_long_is_read_and_one_past_the_model_is_not() {
    let name = "n".repeat(MAX_NAME_BYTES);
    assert!(parse_term(&format!("1*Connections.{name}.X")).is_some());
    assert_eq!(parse_term(&format!("1*Connections.{name}n.X")), None);
}

#[test]
fn the_formula_of_no_terms_or_too_many_is_none() {
    assert_eq!(parse_formula("0*()"), None);
    assert!(parse_formula("0*(1*Connections.X1)").is_some());
    let at = |n: usize| format!("0*({})", vec!["1*Connections.X1"; n].join("+"));
    assert_eq!(parse_formula(&at(256)).map(|t| t.len()), Some(256));
    assert_eq!(parse_formula(&at(257)), None);
    assert_eq!(parse_formula(&format!("0*({})", "1".repeat(MAX_MARKER_BYTES))), None);
}
