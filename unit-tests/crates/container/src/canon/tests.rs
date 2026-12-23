use super::*;

const NUMBER_RULES: Rules = Rules { numbers: &[Name { ns: "", local: "len" }], ..Rules::NONE };

fn diff(a: &str, b: &str) -> ContentDiff {
    let ea = [Entry { name: "/p.xml", xml: true, bytes: a.as_bytes() }];
    let eb = [Entry { name: "/p.xml", xml: true, bytes: b.as_bytes() }];
    compare_entries(&ea, &eb, true, &NUMBER_RULES, &XmlLimits::default(), &mut Work::default()).unwrap()
}

fn same(a: &str, b: &str) -> bool {
    let (ab, ba) = (diff(a, b), diff(b, a));
    assert_eq!(ab.count, ba.count, "the count is symmetric: {a} against {b}");
    ab.same()
}

fn only(d: &ContentDiff, found: Found, path: &str) {
    assert_eq!(d.count, 1, "{:?}", d.shown);
    assert_eq!(d.shown, [Difference { part: "/p.xml".to_owned(), path: path.to_owned(), found }]);
}

#[test]
fn number_spelling_passes_on_a_number_typed_attribute_only() {
    assert!(same_number("1.50", "1.5") && same_number("15E-1", "1.5"));
    assert!(!same_number("2cm", "20mm"));
    assert!(same_number("1.5cm", "1.50cm"));
    // In an attribute the lists name:
    assert!(same(r#"<r><a len="1.50"/></r>"#, r#"<r><a len="1.5"/></r>"#));
    assert!(same(r#"<r><a len="15E-1cm"/></r>"#, r#"<r><a len="1.50cm"/></r>"#));
    assert!(same(r#"<r><a len="+2.0%"/></r>"#, r#"<r><a len="2%"/></r>"#));
    // Each relaxation has its planted difference: another number, another unit, a unit against none, text, another case.
    only(&diff(r#"<r><a len="1.5cm"/></r>"#, r#"<r><a len="1.6cm"/></r>"#), Found::Value, "/r[0]/a[0]/@len");
    assert!(!same(r#"<r><a len="2cm"/></r>"#, r#"<r><a len="20mm"/></r>"#));
    assert!(!same(r#"<r><a len="1.5cm"/></r>"#, r#"<r><a len="1.5mm"/></r>"#));
    assert!(!same(r#"<r><a len="1.5cm"/></r>"#, r#"<r><a len="1.5CM"/></r>"#));
    assert!(!same(r#"<r><a len="1.5"/></r>"#, r#"<r><a len="1.5cm"/></r>"#));
    assert!(!same(r#"<r><a len="abc"/></r>"#, r#"<r><a len="abd"/></r>"#));
    assert!(!same(r#"<r><a len="1.5"/></r>"#, r#"<r><a len="one"/></r>"#));
    // In any other attribute the spelling is the value.
    assert!(!same(r#"<r><a x="1.50"/></r>"#, r#"<r><a x="1.5"/></r>"#));
    assert!(!same(r#"<r><a x="15E-1"/></r>"#, r#"<r><a x="1.5"/></r>"#));
    // Nor in text.
    assert!(!same("<r><a>1.50</a></r>", "<r><a>1.5</a></r>"));
}

#[test]
fn the_edges_of_a_number() {
    // `.5` and `5.` are not in the grammar: they stay text, and text is compared as it is.
    assert!(!same_number(".5", "0.5") && !same_number("5.", "5") && !same_number("5.", "5."));
    assert!(!same(r#"<r><a len=".5"/></r>"#, r#"<r><a len="0.5"/></r>"#));
    assert!(same(r#"<r><a len=".5" y="1"/></r>"#, r#"<r><a y="1" len=".5"/></r>"#));
    // `-0` is not `0`, and a sign is content: `+1` is `1`.
    assert!(!same_number("-0", "0") && !same_number("-0.0cm", "0cm") && same_number("-0", "-0.00"));
    assert!(same_number("+1", "1") && !same_number("-1", "1"));
    // Infinity and an underflow to zero are not numbers: two of them are not the same number, and stay text.
    assert!(!same_number("1e400", "2e400") && !same_number("1e-400", "0") && !same_number("1e400", "1e400"));
    // The digit that is not zero may be in the fraction, and the underflow is the same: `0.5e-400` is not `0`, and `0.0e-400` is.
    assert!(!same_number("0.5e-400", "0") && !same_number("0.5e-400", "0.5e-401") && same_number("0.0e-400", "0"));
    assert!(!same(r#"<r><a len="1e400"/></r>"#, r#"<r><a len="2e400"/></r>"#));
    assert!(!same(r#"<r><a len="1e-400"/></r>"#, r#"<r><a len="0"/></r>"#));
    assert!(same(r#"<r><a len="1e400" x="1"/></r>"#, r#"<r><a x="1" len="1e400"/></r>"#));
    // An exponent needs digits: `1em` is `1` and the unit `em`; `1e5em` is 100000 and `em`.
    assert!(same_number("1em", "1.0em") && !same_number("1em", "1e1") && same_number("1e5em", "100000em"));
    // A unit is letters or `%`, nothing else; the value reads whole, so white space and junk make it text.
    assert!(!same_number(" 1", "1") && !same_number("1 ", "1") && !same_number("1_0", "1_0") && !same_number("1cm2", "1cm2"));
    assert!(!same_number("", "") && !same_number("-", "-") && !same_number("cm", "cm"));
    // The number is the same `f64`: a different decimal that reads as the same value is the same number.
    assert!(same_number("0.30000000000000004", "0.30000000000000004") && !same_number("0.30000000000000004", "0.3"));
    // A very long number reads in a bounded time and means what it says.
    let long = format!("1{}", "0".repeat(100_000));
    assert!(!same_number(&long, "1") && !same_number(&long, &long));
}

#[test]
fn a_length_is_a_signed_decimal_and_a_unit_and_nothing_else() {
    // The respelling that ODF's own reading gives the same value: the digits written another way, in the same unit.
    assert!(same_length("2.50cm", "2.5cm") && same_length("02.5cm", "2.5cm") && !same_length("-0.50in", "-.5in"));
    assert!(same_length("-0.50in", "-0.5in") && same_length("50.0%", "50%") && same_length("1pt", "1.00pt") && same_length("3pc", "3.0pc"));
    // What it does not respell: a plus sign, an exponent, another unit, no unit, a unit that is not a length's, another case, `-0`.
    assert!(!same_length("+0.1cm", "0.1cm") && !same_length("+0.1cm", "+0.10cm") && !same_length("+1cm", "+1cm"));
    assert!(!same_length("1e-1cm", "0.1cm") && !same_length("2.5e0cm", "2.5cm") && !same_length("1E1cm", "10cm"));
    assert!(!same_length("2.5cm", "25mm") && !same_length("1", "1.0") && !same_length("2.50em", "2.5em") && !same_length("2.5CM", "2.5cm"));
    assert!(!same_length("-0cm", "0cm") && !same_length(".5cm", "0.5cm") && !same_length("5.cm", "5cm") && !same_length(" 1cm", "1cm"));
    // The units of a length and the percentage, each by itself.
    for unit in ["cm", "mm", "in", "pt", "pc", "px", "%"] {
        assert!(same_length(&format!("1.50{unit}"), &format!("1.5{unit}")), "{unit}");
    }
    // The same text in the lenient reading of a number is a number, and here it is only text.
    assert!(same_number("+0.1cm", "0.1cm") && same_number("1e-1cm", "0.1cm") && same_number("2.5e0cm", "2.5cm"));
}
