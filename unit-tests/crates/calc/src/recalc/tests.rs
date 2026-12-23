use super::*;
use crate::rules::ORACLE_TOLERANCE;

fn tolerance(names: &[&str]) -> f64 {
    comparison_for(&names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).tolerance
}

/// A tolerance is only ever raised: a formula that calls functions of two batches is compared by the looser of the two, whatever order the
/// names come in. The checks in `comparison_for` run from the largest tolerance down (1E-4, 2E-5, 1E-6), so an assignment where it takes the
/// larger would let a smaller tolerance lower a larger one: a text measure beside a geometry function would come out at 1E-6.
#[test]
fn a_comparison_takes_the_largest_tolerance_of_the_functions_in_any_order() {
    let (geometry, path, text) = ("PNTX", "PATHLENGTH", "TEXTWIDTH");
    assert_eq!(tolerance(&[]), ORACLE_TOLERANCE);
    assert_eq!(tolerance(&["SUM", "MAX"]), ORACLE_TOLERANCE);
    assert_eq!(tolerance(&[geometry]), GEOMETRY_COMPARE_TOLERANCE);
    assert_eq!(tolerance(&[path]), PATH_COMPARE_TOLERANCE);
    assert_eq!(tolerance(&[text]), TEXT_MEASURE_COMPARE_TOLERANCE);
    assert_eq!(tolerance(&["TEXTHEIGHT"]), TEXT_MEASURE_COMPARE_TOLERANCE);
    for order in [
        [geometry, path, text],
        [geometry, text, path],
        [path, geometry, text],
        [path, text, geometry],
        [text, geometry, path],
        [text, path, geometry],
    ] {
        assert_eq!(tolerance(&order), TEXT_MEASURE_COMPARE_TOLERANCE, "{order:?}");
        assert_eq!(tolerance(&[order[0], order[1]]), tolerance(&[order[1], order[0]]), "{order:?}: two names, either way");
    }
    // The largest wins and the ones below it do not matter: the looser of a path function and a geometry one is the path's.
    assert_eq!(tolerance(&[path, geometry]), PATH_COMPARE_TOLERANCE);
    assert_eq!(tolerance(&[geometry, path]), PATH_COMPARE_TOLERANCE);
    assert_eq!(tolerance(&[text, "SUM"]), TEXT_MEASURE_COMPARE_TOLERANCE);
    // The colour step changes no tolerance and the tolerance changes no step.
    let msotint = comparison_for(&["MSOTINT".to_owned(), path.to_owned()]);
    assert_eq!((msotint.tolerance, msotint.colour_step), (PATH_COMPARE_TOLERANCE, 1));
    assert_eq!(comparison_for(&[path.to_owned()]).colour_step, 0);
}

/// The real-file salt excuses a salted `C` or `D` that agrees through the curve only for two circles, or an angle a half turn off with the same
/// ratio, and the test of that is fixed, not the comparison's tolerance. So a curve rule made too loose (here, the planned tolerance raised to 0.45,
/// which is far from raw agreement for both salted values, and agrees the wrong angle and the wrong ratio as ellipses) shows as a salt miss in both
/// cells, where the honest tolerance catches both.
#[test]
fn a_curve_rule_made_too_loose_shows_as_a_salt_miss() {
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    use crate::functions::ellipse::{ecc, theta};
    use crate::salt::SaltPolicy;

    let resize = [0.5, 2.0, 4.0, 2.0, 8.0, 2.0];
    let c = theta(&resize).unwrap();
    let d = ecc(&resize, c).unwrap();
    let key = RowKey::Ix(2);
    let shape = ShapeBuilder::new(1)
        .cell("Width", "1.5")
        .cell("Height", "2")
        .row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "0")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0")
        .row_type("Geometry", Some(0), key.clone(), "EllipticalArcTo")
        .row_formula("Geometry", Some(0), key.clone(), "C", "_ELLIPSE_THETA(0.5,2,4,2,8,2)", &c.to_string())
        .row_formula("Geometry", Some(0), key, "D", "_ELLIPSE_ECC(0.5,2,4,2,8,2,Geometry1.C2)", &d.to_string());
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let sheet = doc.find_shape(diacraft_doc::Owner::Page(1), 1).map(SheetRef::Shape).unwrap();
    let options = EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() };
    let salted_with = |tolerance: Option<f64>| {
        let mut ctx = EvalCtx::new(options.clone(), Budget::default());
        let mut ev = Evaluator::new(&doc, &mut ctx);
        let mut run = SaltRun::new(SaltPolicy { seed: 7, one_in: 1 });
        for name in ["C", "D"] {
            let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), name);
            let outcome = Native.calculate(&mut ev, &CellAddress { sheet: sheet.clone(), addr: addr.clone() });
            run.offer(&sheet, &addr, &outcome, GEOMETRY_COMPARE_TOLERANCE, 0);
        }
        assert_eq!(run.plan.len(), 2, "both cells agreed and are salted");
        for planned in &mut run.plan {
            planned.tolerance = tolerance.unwrap_or(planned.tolerance);
        }
        work_out_the_salt(&mut ev, &mut Native, run)
    };
    let honest = salted_with(None);
    assert_eq!((honest.salted, honest.caught, honest.missed, honest.by_allowance), (2, 2, 0, 0), "{honest:?}");
    let loose = salted_with(Some(0.45));
    assert_eq!((loose.salted, loose.caught, loose.missed, loose.by_allowance), (2, 0, 2, 0), "{loose:?}");
    assert!(!loose.passed(), "a rule made too loose agrees a wrong value, and the salt says so: {loose:?}");
}

/// The memo of the second reading outlives a cell (that is what keeps a chain linear), so a caller that changes the document and calls `invalidate` must lose
/// it too, and the memory it held: a stale colour of the old document would otherwise answer for the new one.
#[test]
fn invalidate_lets_go_of_the_memo_of_the_second_reading_and_its_bytes() {
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    use diacraft_testkit::theme::ThemeXml;

    let shape = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"]
        .iter()
        .fold(ShapeBuilder::new(5), |s, n| s.cell(n, "65534"))
        .row_formula("User", None, RowKey::name("A"), "Value", r#"THEMEVAL("Light")"#, "#3a6b9e")
        .row_formula("User", None, RowKey::name("B"), "Value", "User.A", "#3a6b9e");
    let mut doc = DocBuilder::new().master(1, MasterBuilder::new().shape(shape)).page(1, PageBuilder::new()).build();
    doc.themes.push(ThemeXml::default().part());
    let owner = diacraft_doc::Owner::Master(1);
    let sheet = doc.find_shape(owner, 5).map(SheetRef::Shape).unwrap();
    let at = CellAddress { sheet, addr: CellAddr::in_row("User", None, RowKey::name("B"), "Value") };
    let options = EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() };
    let mut ctx = EvalCtx::new(options, Budget::default());
    {
        let mut ev = Evaluator::new(&doc, &mut ctx);
        let first = Native.calculate(&mut ev, &at);
        let held_by_first = ev.ctx.bytes_held();
        let second = ev.under_first_theme_part(|ev| Native.calculate(ev, &at));
        assert_ne!(first.raw, second.raw, "the two readings differ: no theme and the first part");
        assert!(ev.ctx.theme_memo.len() >= 2 && ev.ctx.bytes_held() > held_by_first, "the cells of the second reading are kept, and held");
        assert!(ev.ctx.memo.len() >= 2, "and the memo of the first reading is back");
    }
    ctx.invalidate();
    assert!(ctx.memo.is_empty() && ctx.theme_memo.is_empty(), "both memos are let go");
    assert_eq!(ctx.bytes_held(), 0, "and so is the memory they held");
}

/// The tolerances ascend as the comparison's tests assume: a compile-time fact, so a constant changed out of order is an error of the build.
#[test]
fn the_tolerances_ascend_as_the_comparison_assumes() {
    const { assert!(ORACLE_TOLERANCE < GEOMETRY_COMPARE_TOLERANCE && GEOMETRY_COMPARE_TOLERANCE < PATH_COMPARE_TOLERANCE) };
    const { assert!(PATH_COMPARE_TOLERANCE < TEXT_MEASURE_COMPARE_TOLERANCE) };
}
