use super::*;

const TABLE: &str = include_str!("tests.tsv");

pub(super) fn env() -> Env<'static> {
    Env {
        vb: ViewBox { left: 0.0, top: 0.0, width: 21600.0, height: 21600.0 },
        stretch: (0.0, 0.0),
        log: (4000.0, 2000.0),
        has_fill: true,
        has_stroke: true,
        mods: &[3000.0, 5400.0],
    }
}

/// The translation and the value of `source`, against equations `named`.
pub(super) fn read(source: &str, named: &[(&str, &str)]) -> (String, Eval) {
    let env = env();
    let names: ByName<'_> = named.iter().enumerate().map(|(i, (n, _))| (*n, i as u32)).collect();
    let compiled: Vec<Compiled> = named.iter().map(|(_, f)| compile(f, &names, &env)).collect();
    let mut work = Work::default();
    let values = evaluate_all(&compiled, &env, &mut work);
    let one = compile(source, &names, &env);
    let value = evaluate_one(&one, &env, &values, &mut work);
    (one.text, value)
}

#[test]
fn a_compound_translation_after_a_slash_is_in_brackets() {
    let (text, v) = read("1000/logwidth", &[]);
    assert_eq!(text, "1000/(Width/(1 in)*2540)");
    assert_eq!(v.value, 0.25);
    let (text, v) = read("logheight/4", &[]);
    assert_eq!(text, "Height/(1 in)*2540/4");
    assert_eq!(v.value, 500.0);
}

#[test]
fn precedence_associativity_and_unary_minus() {
    assert_eq!(read("2+3*4", &[]).1.value, 14.0);
    assert_eq!(read("10-2-3", &[]).1.value, 5.0);
    assert_eq!(read("100/10/5", &[]).1.value, 2.0);
    assert_eq!(read("-2*-3", &[]).1.value, 6.0);
    assert_eq!(read("-(1+2)*2", &[]).1.value, -6.0);
    assert_eq!(read("2*(3+4)", &[]).1.value, 14.0);
    assert_eq!(read("--5", &[]).1.value, 5.0);
    assert_eq!(read("+5", &[]).1.value, 5.0);
    assert_eq!(read("1e2+.5", &[]).1.value, 100.5);
    assert_eq!(read("$1+$0", &[]).1.value, 8400.0);
    assert_eq!(read("$9", &[]).1.value, 0.0, "a modifier past the list reads as 0");
    assert_eq!(read("if(1,2,3)*if(0-1,4,5)", &[]).1.value, 10.0);
    assert_eq!(read("if(if(1,0,1),7,8)", &[]).1.value, 8.0);
    assert_eq!(read("1 + 2", &[]).1.value, 3.0);
}

#[test]
fn a_formula_that_is_one_number_is_plain() {
    let env = env();
    let n = ByName::new();
    assert_eq!(compile("5400", &n, &env).plain, Some(5400.0));
    assert_eq!(compile(" -2700 ", &n, &env).plain, Some(-2700.0));
    assert_eq!(compile("0.5", &n, &env).plain, Some(0.5));
    assert_eq!(compile("$0", &n, &env).plain, None);
    assert_eq!(compile("1+2", &n, &env).plain, None);
}

#[test]
fn formulas_that_break_the_syntax_are_names_errors() {
    for source in [
        "",
        "1+",
        "*2",
        "(1",
        "1)",
        "foo",
        "foo(1)",
        "abs()",
        "abs(1,2)",
        "min(1)",
        "if(1,2)",
        "if(1,2,3,4)",
        "1 2",
        "?nope",
        "$",
        "$x",
        "?",
        "1,2",
        "sqrt(",
        "1+*2",
        "if(1,2,3",
        "pi(",
        "5e",
    ] {
        let (_, v) = read(source, &[]);
        assert_eq!(v.error, Some("#NAME?"), "{source:?}");
    }
}

#[test]
fn a_cycle_is_ref_on_each_member_and_reaches_what_reads_it_and_nothing_else() {
    let env = env();
    let named = [("a", "?b+1"), ("b", "?c+1"), ("c", "?a+1"), ("d", "?c+1"), ("e", "7")];
    let names: ByName<'_> = named.iter().enumerate().map(|(i, (n, _))| (*n, i as u32)).collect();
    let compiled: Vec<Compiled> = named.iter().map(|(_, f)| compile(f, &names, &env)).collect();
    let mut work = Work::default();
    let values = evaluate_all(&compiled, &env, &mut work);
    assert!(values.iter().take(4).all(|v| v.error == Some("#REF!")), "{values:?}");
    assert_eq!(values.get(4), Some(&Eval { value: 7.0, error: None }));
    assert_eq!(work.equations, 5, "each equation is visited once, the cycle's too");
    // Equal to itself, directly.
    let named = [("a", "?a")];
    let names: ByName<'_> = [("a", 0u32)].into_iter().collect();
    let compiled = vec![compile("?a", &names, &env)];
    let values = evaluate_all(&compiled, &env, &mut Work::default());
    assert_eq!(values.first().and_then(|v| v.error), Some("#REF!"));
    let _ = named;
}

#[test]
fn deep_nesting_is_refused_and_a_long_flat_formula_is_read() {
    let env = env();
    let n = ByName::new();
    let deep = format!("{}1{}", "(".repeat(MOST_NESTING + 1), ")".repeat(MOST_NESTING + 1));
    assert_eq!(compile(&deep, &n, &env).error, Some("#NAME?"));
    let ok = format!("{}1{}", "(".repeat(MOST_NESTING), ")".repeat(MOST_NESTING));
    assert_eq!(compile(&ok, &n, &env).error, None);
    let million = "1+".repeat(500_000) + "1";
    let c = compile(&million, &n, &env);
    assert_eq!(c.error, None);
    assert_eq!(evaluate_one(&c, &env, &[], &mut Work::default()).value, 500_001.0);
    // A million opening brackets is a refusal at the hundred-and-first, not a stack of a million.
    let opens = "(".repeat(1_000_000);
    assert_eq!(compile(&opens, &n, &env).error, Some("#NAME?"));
}

/// Whether `text`, in `extra` brackets, parses: the formula crate's own count of what it nests.
fn parses_in_brackets(text: &str, extra: usize) -> bool {
    diacraft_formula::parse(&format!("{}{text}{}", "(".repeat(extra), ")".repeat(extra))).is_parsed()
}

/// `nesting` counts what the formula crate counts: a text of nesting `n` parses in `MOST_NESTING - n` more brackets and not in one more.
#[test]
fn nesting_is_what_the_formula_crate_counts() {
    let samples = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(samples.len(), 25);
    for row in &samples {
        let (text, want) = (row.get("text"), usize::try_from(row.i64("want")).unwrap());
        assert_eq!(nesting(text), want, "{text}");
        // Against the parser itself.
        assert!(parses_in_brackets(text, MOST_NESTING - want), "{text} parses in {} brackets", MOST_NESTING - want);
        assert!(!parses_in_brackets(text, MOST_NESTING - want + 1), "{text} does not parse in one more");
    }
    // The count stops past the limit, with a stack no longer than the limit, whatever the text.
    let opens = "(".repeat(1_000_000);
    assert_eq!(nesting(&opens), MOST_NESTING + 1);
    let signs = "-".repeat(1_000_000);
    assert_eq!(nesting(&signs), MOST_NESTING + 1);
}

/// The translation of a formula nests more than the formula: a formula whose translation would not parse back is not read.
#[test]
fn a_formula_whose_translation_nests_past_the_limit_is_not_read_and_one_within_it_parses_back() {
    let env = env();
    let n = ByName::new();
    let read = |text: &str| compile(text, &n, &env);
    let ifs = |count: usize| (0..count).fold("1".to_owned(), |inner, _| format!("if({inner},1,1)"));
    // Each `if` in a condition is `IF((`: two levels for one of the source's.
    for count in [1usize, 25, 50] {
        let c = read(&ifs(count));
        assert_eq!(c.error, None, "{count} ifs");
        assert_eq!(nesting(&c.text), 2 * count);
        assert!(diacraft_formula::parse(&c.text).is_parsed(), "{count} ifs parse back");
    }
    assert_eq!(read(&ifs(51)).error, Some("#NAME?"));
    assert_eq!(read(&ifs(99)).error, Some("#NAME?"), "99 ifs nest 99 in the source, and 198 in the translation");
    // In an else-branch they nest one each.
    let tail = |count: usize| (0..count).fold("1".to_owned(), |inner, _| format!("if(1,1,{inner})"));
    assert_eq!(read(&tail(99)).error, None);
    assert!(diacraft_formula::parse(&read(&tail(99)).text).is_parsed());
    // `logwidth` after a slash is a bracket with a bracket in it.
    let slash = |brackets: usize| format!("{}1/logwidth{}", "(".repeat(brackets), ")".repeat(brackets));
    assert_eq!(read(&slash(98)).error, None);
    assert!(diacraft_formula::parse(&read(&slash(98)).text).is_parsed());
    assert_eq!(read(&slash(99)).error, Some("#NAME?"));
    // A sign nests until its operand ends: the source does not count it.
    assert_eq!(read(&format!("{}1", "-".repeat(100))).error, None);
    assert_eq!(read(&format!("{}1", "-".repeat(101))).error, Some("#NAME?"));
    assert_eq!(read(&format!("{}(1)", "-".repeat(99))).error, None);
    assert_eq!(read(&format!("{}(1)", "-".repeat(100))).error, Some("#NAME?"));
}

#[test]
fn names_run_to_the_end_of_their_word_and_modifier_numbers_to_the_end_of_their_digits() {
    let (text, v) = read("?my_eq.1+?a2+$10+$2", &[("a2", "1"), ("my_eq.1", "2")]);
    assert_eq!(text, "User.ODFEq1+User.ODFEq0+User.ODFMod10+User.ODFMod2");
    assert_eq!(v.value, 3.0, "the modifiers past the list are 0");
    assert_eq!(read("$4294967295", &[]).1.value, 0.0);
    assert_eq!(read("$4294967296", &[]).1.error, Some("#NAME?"));
    // A name that is a prefix of another is not that other.
    let (_, v) = read("?a+?ab", &[("a", "1"), ("ab", "10")]);
    assert_eq!(v.value, 11.0);
}

#[test]
fn white_space_may_stand_between_a_function_and_its_bracket_and_round_every_token() {
    let (text, v) = read("  sin (1) +cos  ( 1 )\t* if ( 1 , 2 , 3 ) ", &[]);
    assert_eq!(text, "SIN(1)+COS(1)*IF((1)>0,2,3)");
    assert_eq!(v.value, 1f64.sin() + 1f64.cos() * 2.0);
}
