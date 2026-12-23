//! Which cells of a carried frame follow a size that another program gave the shape.

use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::*;

/// A shape 2 wide and `height` high in the markup, with its lower left corner at (3, 4).
fn high(height: f64) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [("Width", 2.0), ("Height", height), ("LocPinX", 1.0), ("LocPinY", height / 2.0), ("PinX", 4.0), ("PinY", 4.0 + height / 2.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
    }
    sheet
}

/// What the place of the pin `LocPinY`, held as `value` by `formula`, holds after the shape is read from a markup that says `height`; `side` is a height that DiaCraft's data holds beside it.
fn place((value, formula): (f64, &str), height: f64, side: Option<f64>) -> f64 {
    let mut t = Tier2::default();
    t.cells.insert(CellName::new("LocPinY"), Cell::with_formula(formula, Value::from_number(value)));
    if let Some(side) = side {
        t.cells.insert(CellName::new("Height"), Cell::constant(Value::from_number(side).unwrap()));
    }
    refresh_places(&mut t, &high(height));
    let cell = t.cells.get("LocPinY").unwrap();
    assert_eq!(cell.formula.text(), Some(formula), "the formula stays");
    number(Some(cell)).unwrap()
}

/// **A place that a formula of the height gives is the place at the height the markup has**, whatever it was when the file was written, and is left to the last digit when that is the same place.
#[test]
fn a_place_by_a_formula_of_the_size_follows_the_size() {
    assert_eq!(place((1.0, "Height*1"), 3.0, None), 3.0);
    assert_eq!(place((0.25, "Height*0.25"), 3.0, None), 0.75);
    assert_eq!(place((0.0, "Height*0"), 3.0, None), 0.0);
    assert_eq!(place((1.0, "Height"), 3.0, None), 3.0);
    assert_eq!(place((1.000_000_3, "Height*1"), 1.0, None), 1.000_000_3, "the height as it was: the number stays");
    assert_eq!(place((0.4, "User.Place"), 3.0, None), 0.4, "a formula of something else is the number it holds");
    assert_eq!(place((-1.0, "Height*1"), 3.0, Some(-3.0)), -3.0, "a side below nothing keeps its sign");
}

/// A line, and a shape whose held turn is not the markup's, are left as they are.
#[test]
fn a_place_of_a_line_and_of_a_shape_turned_elsewhere_is_left() {
    let held = |more: &[(&str, f64)], native: &Sheet| {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinY"), Cell::with_formula("Height*1", Value::from_number(1.0)));
        for (name, v) in more {
            t.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*v).unwrap()));
        }
        refresh_places(&mut t, native);
        number(t.cells.get("LocPinY")).unwrap()
    };
    let mut line = high(3.0);
    line.cells.insert(CellName::new("BeginX"), Cell::constant(Value::from_number(3.0).unwrap()));
    assert_eq!(held(&[], &line), 1.0);
    assert_eq!(held(&[("Angle", 0.5)], &high(3.0)), 1.0);
    assert_eq!(held(&[], &high(3.0)), 3.0);
}
