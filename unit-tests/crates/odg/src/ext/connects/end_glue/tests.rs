//! The formulas of a glued end.

use diacraft_doc::{Cell, Connect};

use super::EndGlue;

/// The glue of an end by the part `part` of the shape 1.
fn part(part: u32) -> EndGlue {
    EndGlue::of(&Connect { from_sheet: 3, to_sheet: 1, to_part: Some(part), ..Connect::default() })
}

#[test]
fn the_formula_of_the_point_by_its_number_is_the_glues() {
    for formula in [
        "PAR(PNT(Sheet.1!Connections.X5,Sheet.1!Connections.Y5))",
        " par(pnt(sheet.1!connections.row_5.x, sheet.1!connections.row_5.y)) ",
        crate::read::glue_formula(1, 4).as_str(),
    ] {
        assert!(part(104).gives(formula), "{formula}");
        assert!(part(104).gives_cell(Some(&Cell::with_formula(formula, None))), "{formula}");
    }
    assert!(part(104).gives_cell(Some(&Cell::number(4.0))) && part(3).gives_cell(None), "no formula is nothing to say");
}

#[test]
fn any_other_formula_is_the_drawings() {
    let long = format!("PAR(PNT(Sheet.1!Connections.X1,{}))", "1".repeat(300));
    for formula in [
        "",
        "Inh",
        "Sheet.1!PinX",
        "PAR(PNT(Sheet.1!PinX,Sheet.1!PinY))",
        "PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))+1 in",
        "PAR(PNT(Sheet.1!Connections.Top.X,Sheet.1!Connections.Top.Y))",
        "PAR(PNT(Sheet.1!Connections.X,Sheet.1!Connections.Y))",
        "PAR(PNT(Sheet.1!Connections.X+1,Sheet.1!Connections.Y+1))",
        "PAR(PNT(Sheet.1!Connections.Y1,Sheet.1!Connections.X1))",
        "PAR(PNT(Sheet.1!Connections.X1))",
        "PAR(PNT(Box!Connections.X1,Box!Connections.Y1))",
        "GUARD(PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1)))",
        "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)",
        "EndX-5 cm",
        long.as_str(),
    ] {
        assert!(!part(100).gives(formula), "{formula}");
    }
    assert!(!part(100).gives_cell(Some(&Cell::with_formula("Inh", None))), "the formula of the master is no glue's");
}

/// The words of a formula alone do not say whose it is.
#[test]
fn the_formula_of_a_point_that_the_row_does_not_name_is_the_drawings() {
    let formula = crate::read::glue_formula(1, 0);
    assert!(part(100).gives(&formula));
    assert!(!part(3).gives(&formula), "the row names the whole shape");
    assert!(!part(101).gives(&formula), "the row names another point");
    assert!(!part(100).gives(&crate::read::glue_formula(2, 0)), "the formula names another shape");
    assert!(!part(100).gives("PAR(PNT(Sheet.1!Connections.X1,Sheet.2!Connections.Y1))"), "the two places are of two shapes");
}
