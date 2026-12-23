use super::*;

use crate::facts::reach_walk::{DYNAMIC_FUNCTIONS, FRAME_FUNCTIONS, names_a_cell_by_stack};

pub(super) fn reach_of(source: &str) -> Reach {
    let formula = diacraft_formula::parse(source);
    reach(formula.ast.as_ref().unwrap()).0
}

#[test]
fn a_qualified_reference_and_a_frame_function_and_a_reference_after_a_call_are_each_beyond_the_sheet() {
    assert!(reach_of("Sheet.4!PinX+1").qualified);
    assert!(reach_of("ThePage!PageWidth").qualified);
    let glue = reach_of("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))");
    assert!(glue.qualified && glue.frame && !glue.frame_own && !glue.dynamic, "a point in another shape's frame goes to the parent's: {glue:?}");
    let own = reach_of("PAR(PNT(1,2))");
    assert!(own.frame && own.frame_own, "a point that names no cell is in the shape's own frame: {own:?}");
    assert!(reach_of("LOC(PNT(Sheet.4!Width,0))").frame_own, "LOC carries a point to the shape's own frame");
    assert!(reach_of("loctopar(PNT(1,2),Sheet.1!PinX,Sheet.2!PinX)").frame, "in any case");
    assert!(!reach_of("LOCTOPAR(PNT(1,2),Sheet.1!PinX,Sheet.2!PinX)").frame_own, "its frames are the references'");
    assert!(reach_of("SHEETREF()!Width").dynamic, "a call before a reference chooses the sheet at run time");
    assert!(reach_of("LISTMEMBERCOUNT()").dynamic && reach_of("evaltext(\"1+1\")").dynamic);
}

/// A `SETF` reads what its text names and nothing it does not, so it is not worked out after every edit; the calls that read cells chosen at run
/// time still are, also where a `SETF` sits beside them.
#[test]
fn a_setf_is_not_dynamic() {
    for source in ["SETF(GETREF(User.N),User.N+1)", "SETF(\"Scratch.A1\",3)", "IF(Width>1,SETF(GETREF(Scratch.A1),Width*2),0)"] {
        assert!(!reach_of(source).dynamic, "{source}");
    }
    assert!(reach_of("SETF(GETREF(User.N),EVALTEXT(\"1+1\"))").dynamic, "the call beside it reads what its text does not name");
    assert!(reach_of("SETF(GETREF(User.N),SHEETREF()!Width)").dynamic, "so does a reference chosen by a call");
}

/// The references a formula names, as text, sorted: every one (`named`), and the ones that are links of the dependency graph (`links`).
fn named_and_links(source: &str) -> (Vec<String>, Vec<String>) {
    let formula = diacraft_formula::parse(source);
    let facts = walk(formula.ast.as_ref().unwrap());
    let text = |r: &CellRef| diacraft_formula::print(&Expr::Ref(Box::new(r.clone())));
    let sorted = |mut list: Vec<String>| {
        list.sort();
        list
    };
    (sorted(facts.named().map(text).collect()), sorted(facts.links().map(text).collect()))
}

/// The reference that is the argument of `GETREF` or `GETVAL` is named, so the cell is worked out first, and is no link of the dependency graph;
/// a reference anywhere else is both, and one that is named in both ways is a link once for the place that reads it. The target of a `SETF` is neither.
#[test]
fn a_getref_or_getval_argument_is_named_and_is_no_link() {
    let cases: [(&str, &[&str], &[&str]); 17] = [
        // SETF's target ("SETF's target is not read"): not named and no link.
        ("SETF(GETREF(Scratch.A1),Width*2)", &["Width"], &["Width"]),
        ("setf(getref(Sheet.4!Scratch.A1),2)", &[], &[]),
        ("IF(Width>1,1+SETF(GETREF(Pages[Page-2]!Sheet.1!User.N),2),0)", &["Width"], &["Width"]),
        // What chooses the sheet of a target is read, and the cell chosen is listed by nobody.
        ("SETF(GETREF(CONTAINERSHEETREF(User.K)!User.N),2)", &["User.K"], &["User.K"]),
        // A first argument that is not an unqualified `GETREF` of one reference is a value that is worked out (or an error): its `GETREF` gives a value.
        ("SETF(IF(1,GETREF(User.A),GETREF(User.B)),2)", &["User.A", "User.B"], &[]),
        ("SETF(GETVAL(User.A),2)", &["User.A"], &[]),
        ("SETF(Sheet.2!GETREF(User.A),2)", &["User.A"], &[]),
        ("SETF(GETREF(User.A,User.B),2)", &["User.A", "User.B"], &[]),
        // Only the first argument is the target: a `GETREF` in the value's place gives the value.
        ("SETF(GETREF(User.N),GETREF(User.A))", &["User.A"], &[]),
        // Links on `PinX` and `Angle`, none on `PinY`.
        ("PinX*2+GetVal(PinY)+DEPENDSON(Angle)", &["Angle", "PinX", "PinY"], &["Angle", "PinX"]),
        // The formula: a link on `Width` alone.
        ("GETVAL(PinX) + GETVAL(PinY) + Width", &["PinX", "PinY", "Width"], &["Width"]),
        ("GETVAL(Sheet.4!PinX)", &["Sheet.4!PinX"], &[]),
        ("getref(User.Q)*22", &["User.Q"], &[]),
        // A cell a call names and reads too is read.
        ("SETF(GETREF(User.N),User.N+User.Step)", &["User.N", "User.Step"], &["User.N", "User.Step"]),
        ("GETVAL(PinX)+PinX", &["PinX", "PinX"], &["PinX"]),
        // Only the argument itself is an address: what a sum or a branch under the call reads is read.
        ("GETREF(User.A*2)", &["User.A"], &["User.A"]),
        ("GETVAL(IF(Width>1,User.A,User.B))", &["User.A", "User.B", "Width"], &["User.A", "User.B", "Width"]),
    ];
    for (source, named, links) in cases {
        let (found_named, found_links) = named_and_links(source);
        assert_eq!(
            (found_named, found_links),
            (named.iter().map(|s| (*s).to_owned()).collect(), links.iter().map(|s| (*s).to_owned()).collect()),
            "{source}"
        );
    }
}

/// A reference chosen by a call is named by neither: it is not listed at all (a call before it makes the formula dynamic, `Reach::dynamic`, whatever it sits in).
#[test]
fn a_reference_chosen_by_a_call_is_no_address_either() {
    let (named, links) = named_and_links("GETREF(LISTSHEETREF()!Width)");
    assert!(named.is_empty() && links.is_empty(), "{named:?} {links:?}");
    assert!(reach_of("GETREF(LISTSHEETREF()!Width)").dynamic);
}

/// A path function reads every row of the section it names, the shape's size and `Rounding`, none of which its text names. The
/// graph links those reads, so the cell is not worked out after every edit (that rewrote saved curve lengths, which the application saved a
/// little off). The two box functions read a shape's whole geometry and its members, which the graph cannot name: they stay dynamic.
#[test]
fn the_functions_that_walk_a_path_are_linked_and_not_dynamic() {
    for name in PATH_FUNCTIONS {
        let source = format!("{}(Geometry1.Path,0.5,0.5)", name.to_ascii_lowercase());
        assert!(!reach_of(&source).dynamic, "{source}");
        let walk = walk(diacraft_formula::parse(&source).ast.as_ref().unwrap());
        assert!(walk.functions.iter().any(|f| f == name), "{source}");
    }
    for source in ["BOUNDINGBOXRECT(0)", "BOUNDINGBOXDIST(0)", "1+boundingboxrect(0)"] {
        assert!(reach_of(source).dynamic, "{source}");
    }
    assert!(!reach_of("Geometry1.X2+1").dynamic, "a plain reference to a row is named, and found by its name");
    // The text measures reach the page's scale, which is another sheet's.
    assert!(reach_of("TEXTWIDTH(TheText)").measures_text && reach_of("max(1,textheight(TheText,3))").beyond_own_sheet());
    assert!(!reach_of("Width*2").measures_text);
}

#[test]
fn the_flags_of_a_walk_are_the_flags_of_the_reach() {
    for source in ["PAR(PNT(Sheet.4!Connections.X1,0))", "LISTSHEETREF()!Width", "Width*2"] {
        let formula = diacraft_formula::parse(source);
        let expr = formula.ast.as_ref().unwrap();
        let (found, walked) = (reach(expr).0, walk(expr));
        assert_eq!((found.frame, found.frame_own, found.dynamic), (walked.frame, walked.frame_own, walked.dynamic), "{source}");
    }
}

/// The walk `reach` replaced, kept as the oracle of the tests below: a stack on the heap from the root, a `Vec` for each formula.
fn reach_by_stack(expr: &Expr) -> (Reach, usize) {
    let mut found = Reach::default();
    let mut nodes = 0_usize;
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        nodes += 1;
        match e {
            Expr::Call(c) => {
                let is = |names: &[&str]| names.iter().any(|n| c.name.eq_ignore_ascii_case(n));
                found.frame |= is(&FRAME_FUNCTIONS);
                found.dynamic |= is(&DYNAMIC_FUNCTIONS);
                found.measures_text |= is(&TEXT_MEASURES);
                if is(&["LOC"]) || (is(&["PAR"]) && !c.args.first().and_then(Option::as_ref).is_some_and(names_a_cell_by_stack)) {
                    found.frame_own = true;
                }
                stack.extend(c.args.iter().flatten());
                for q in &c.qualifiers {
                    if let Qualifier::Call { args, .. } = q {
                        found.dynamic = true;
                        stack.extend(args.iter().flatten());
                    }
                }
            }
            Expr::Ref(r) => {
                found.qualified |= !r.qualifiers.is_empty();
                for q in &r.qualifiers {
                    if let Qualifier::Call { args, .. } = q {
                        found.dynamic = true;
                        stack.extend(args.iter().flatten());
                    }
                }
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    (found, nodes)
}

pub(super) fn same_walk(expr: &Expr, what: &str) {
    assert_eq!(reach(expr), reach_by_stack(expr), "{what}");
}

/// The formulas of a drawing and the ones the specs name, each walked by recursion and by a stack.
#[test]
fn the_walk_with_no_stack_gives_the_answers_of_the_walk_with_one_on_formulas_of_every_kind() {
    for source in [
        "Width*0.5",
        "Sheet.4!PinX+1",
        "ThePage!PageWidth",
        "PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))",
        "PAR(PNT(1,2))",
        "PAR(PNT(Width,2))",
        "LOC(PNT(Sheet.4!Width,0))",
        "loctopar(PNT(1,2),Sheet.1!PinX,Sheet.2!PinX)",
        "SHEETREF()!Width",
        "Sheet.5!SHEETREF()!Width",
        "LISTSHEETREF(IF(Width>1,2,3))!Height+TEXTWIDTH(TheText)",
        "IF(AND(Width>1,Height<2),MAX(Sheet.3!Width,2),-Height%)",
        "evaltext(\"1+1\")",
        "BOUNDINGBOXRECT(0)+TEXTHEIGHT(TheText,3)",
        "IF(1,,3)",
        "1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20",
        "((((((((((Width))))))))))",
        "Prop.Row_1.Value*Scratch.A1+User.B",
    ] {
        let formula = diacraft_formula::parse(source);
        match &formula.ast {
            Ok(expr) => same_walk(expr, source),
            Err(why) => panic!("{source} does not parse: {why:?}"),
        }
    }
}

/// Formulas made of pieces that each set a flag, nested and put together at random: the two walks answer alike.
mod generated {
    use proptest::prelude::*;

    use super::*;

    fn leaf() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("1".to_string()),
            Just("Width".to_string()),
            Just("User.A".to_string()),
            Just("Sheet.4!PinX".to_string()),
            Just("ThePage!PageWidth".to_string()),
            Just("LISTSHEETREF()!Width".to_string()),
            Just("SHEETREF(Width)!Height".to_string()),
            Just("TheText".to_string()),
            Just("\"text\"".to_string()),
        ]
    }

    fn formula() -> impl Strategy<Value = String> {
        leaf().prop_recursive(8, 64, 4, |inner| {
            prop_oneof![
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}+{b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}*{b})")),
                inner.clone().prop_map(|a| format!("-{a}")),
                inner.clone().prop_map(|a| format!("({a})%")),
                (
                    prop::sample::select(vec![
                        "IF",
                        "MAX",
                        "PNT",
                        "PAR",
                        "LOC",
                        "LOCTOPAR",
                        "LOCTOLOC",
                        "ANGLETOPAR",
                        "TEXTWIDTH",
                        "TEXTHEIGHT",
                        "EVALTEXT",
                        "SETF",
                        "LISTMEMBERCOUNT",
                        "BOUNDINGBOXRECT",
                        "BOUNDINGBOXDIST",
                        "par",
                        "Loc",
                    ]),
                    prop::collection::vec(prop::option::of(inner), 0..4),
                )
                    .prop_map(|(name, args)| {
                        let args: Vec<String> = args.into_iter().map(Option::unwrap_or_default).collect();
                        format!("{name}({})", args.join(","))
                    }),
            ]
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 2_000, failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
        #[test]
        fn the_walks_answer_alike(source in formula()) {
            let parsed = diacraft_formula::parse(&source);
            if let Ok(expr) = &parsed.ast {
                prop_assert_eq!(reach(expr), reach_by_stack(expr), "{}", source);
            }
        }
    }
}
