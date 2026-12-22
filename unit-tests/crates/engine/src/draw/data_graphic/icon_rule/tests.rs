use super::*;

pub(super) fn formula_of(source: &str) -> Expr {
    diacraft_formula::parse(source).ast.expect("a formula")
}

pub(super) fn used(value: usize, operator: Operator, first: &str, second: &str, numeric: bool) -> Used {
    let refer = |row: &str| Refer { refer: format!("User.{row}"), numeric, inline: None };
    Used { value, operator, first: refer(first), second: refer(second) }
}

fn value_operand(text: &str) -> Option<Option<Operand>> {
    Some(Some(Operand { kind: OperandKind::Value, text: text.to_owned() }))
}

#[test]
fn a_plain_number_is_a_literal_and_a_text_with_a_space_or_a_unit_is_not() {
    for (text, want) in
        [("30", Some(30.0)), ("-5", Some(-5.0)), ("40.0", Some(40.0)), ("", None), (" 30", None), ("30 ", None), ("On", None), ("3 in", None)]
    {
        assert_eq!(literal(text), want, "{text:?}");
    }
}

#[test]
fn the_chain_of_the_census_case_reads_back_as_its_three_rules() {
    let rules = [
        used(0, Operator::GreaterThanOrEqualTo, "visDGField2", "visDGField2", true),
        used(1, Operator::Between, "visDGField0", "visDGField1", true),
        used(2, Operator::LessThan, "visDGField0", "visDGField0", true),
    ];
    let text = master_formula("User.visDGField3", &rules);
    let rows = |name: &str| match name {
        "visDGField0" => value_operand("30"),
        "visDGField1" => value_operand("59"),
        "visDGField2" => value_operand("60"),
        _ => None,
    };
    let chain = read(&formula_of(&text), rows).expect("a chain");
    assert_eq!(chain.field_row.as_deref(), Some("visDGField3"));
    let operators: Vec<Operator> = chain.rules.iter().map(|r| r.operator).collect();
    assert_eq!(operators, [Operator::GreaterThanOrEqualTo, Operator::Between, Operator::LessThan, Operator::NotUsed, Operator::NotUsed], "{text}");
    assert_eq!(chain.rules[1].second.as_ref().map(|o| o.text.as_str()), Some("59"));
    assert!(read(&formula_of(&text), |_| None).is_none(), "an operand with no row is not read");
}

#[test]
fn every_operator_of_the_forms_reads_back_as_itself() {
    for (operator, numeric) in [
        (Operator::Equals, true),
        (Operator::Equals, false),
        (Operator::DoesNotEqual, true),
        (Operator::DoesNotEqual, false),
        (Operator::GreaterThan, true),
        (Operator::GreaterThanOrEqualTo, true),
        (Operator::LessThan, true),
        (Operator::LessThanOrEqualTo, true),
        (Operator::Between, true),
        (Operator::NotBetween, true),
        (Operator::Contains, false),
        (Operator::DoesNotContain, false),
    ] {
        let rules = [used(3, operator, "visDGField0", "visDGField1", numeric)];
        let text = master_formula("User.visDGField2", &rules);
        let chain = read(&formula_of(&text), value_operand).expect("read");
        assert_eq!(chain.rules[3].operator, operator, "{text}");
        assert_eq!(chain.rules[3].second.is_some(), operator.operands() == 2, "{text}");
    }
}

#[test]
fn a_formula_of_another_form_is_not_read_and_one_with_no_test_has_no_rules() {
    for text in [
        "IF(User.a>=User.b,5,-1)",
        "IF(User.a>=User.b,0,IF(User.a>=User.b,0,-1))",
        "IF(User.a>=User.b,0,IF(User.c>=User.b,1,-1))",
        "IF(User.a>=User.b,0,User.c)",
        "IF(Width>=User.b,0,-1)",
        "IF(User.a+User.b,0,-1)",
        "SUM(User.a,User.b,User.c)",
    ] {
        assert!(read(&formula_of(text), value_operand).is_none(), "{text}");
    }
    for text in ["0", "-1"] {
        let chain = read(&formula_of(text), value_operand).expect(text);
        assert!(chain.field_row.is_none() && chain.rules.iter().all(|r| r.operator == Operator::NotUsed), "{text}");
    }
}

#[test]
fn a_chain_with_a_sixth_if_is_not_read() {
    let mut text = "-1".to_owned();
    for value in [0, 4, 3, 2, 1, 0] {
        text = format!("IF(User.a>=User.b,{value},{text})");
    }
    assert!(read(&formula_of(&text), value_operand).is_none());
}

#[test]
fn the_cells_of_operands_read_back_as_the_operands_they_were_written_from() {
    let mut sheet = Sheet::default();
    let operands = [
        Some(Operand { kind: OperandKind::Value, text: "30".to_owned() }),
        Some(Operand { kind: OperandKind::Value, text: "40.0".to_owned() }),
        Some(Operand { kind: OperandKind::Value, text: "On \"x\"".to_owned() }),
        Some(Operand { kind: OperandKind::Value, text: String::new() }),
        Some(Operand { kind: OperandKind::Date, text: "2026-03-04".to_owned() }),
        Some(Operand { kind: OperandKind::Expression, text: "20+20".to_owned() }),
        Some(Operand { kind: OperandKind::Field, text: "{Target}".to_owned() }),
        None,
    ];
    for (at, operand) in operands.iter().enumerate() {
        let row = format!("r{at}");
        let value = diacraft_doc::CellAddr::in_row("User", None, RowKey::name(&row), "Value");
        sheet.set_cell(&value, operand_cell(operand.as_ref())).unwrap();
        let prompt = diacraft_doc::CellAddr::in_row("User", None, RowKey::name(&row), "Prompt");
        sheet.set_cell(&prompt, string(operand_prompt(operand.as_ref()))).unwrap();
    }
    for (at, operand) in operands.iter().enumerate() {
        assert_eq!(operand_in(&sheet, &format!("r{at}")), Some(operand.clone()), "{operand:?}");
    }
    assert_eq!(operand_in(&sheet, "nothing"), None);
}

fn page(rules: &[(usize, Operator, Arg, Arg)], side: Side) -> String {
    let rules: Vec<PageRule> = rules
        .iter()
        .map(|(value, operator, first, second)| PageRule { value: *value, operator: *operator, first: first.clone(), second: second.clone() })
        .collect();
    page_formula("User.visDGField5", side, &rules)
}

#[test]
fn a_page_formula_gives_the_rules_that_can_hold_for_what_the_field_is() {
    let num = |t: &str| Arg::Num(t.to_owned());
    let rules = [(0, Operator::GreaterThanOrEqualTo, num("60"), Arg::Missing), (2, Operator::LessThan, num("30"), Arg::Missing)];
    assert_eq!(
        page(&rules, Side::Number),
        "IF(AND(NOT(ISERRVALUE(User.visDGField5+0)),User.visDGField5>=60),0,IF(AND(NOT(ISERRVALUE(User.visDGField5+0)),User.visDGField5<30),2,-1))"
    );
    assert_eq!(page(&rules, Side::Text), "-1", "an order operator holds nothing for a text");
    let words = [(1, Operator::Equals, Arg::Text("On".to_owned()), Arg::Missing)];
    assert_eq!(page(&words, Side::Text), "IF(STRSAME(User.visDGField5,\"On\"),1,-1)");
    assert_eq!(page(&[(0, Operator::Equals, Arg::Missing, Arg::Missing)], Side::Number), "-1", "an operand that is none holds nothing");
}

#[test]
fn every_page_formula_parses() {
    for side in [Side::Number, Side::Date, Side::Text, Side::Dynamic] {
        for operator in Operator::ALL {
            for a in [
                Arg::Num("4".to_owned()),
                Arg::Text("x".to_owned()),
                Arg::Day(46000.0, "2026-03-04".to_owned()),
                Arg::Cell("Sheet.2!User.D".to_owned()),
            ] {
                let text = page(&[(0, operator, a.clone(), a)], side);
                assert!(diacraft_formula::parse(&text).ast.is_ok(), "{side:?} {operator:?}: {text}");
            }
        }
    }
}
