use super::*;

/// An indent that a step of a quarter inch does not move stays where it is (a step up from -9E307 inches, or down from 9E307, would make its count of
/// quarter inches no number and come to an infinity, which the write of the cell takes for 0; one down from 1E300 would give the same indent back as
/// a step).
#[test]
fn an_indent_a_quarter_inch_does_not_move_stays_where_it_is() {
    assert_eq!(indent_to(-8.988466e307, Indent::Increase), None);
    assert_eq!(indent_to(8.988466e307, Indent::Decrease), None);
    assert_eq!(indent_to(f64::MAX, Indent::Decrease), None);
    assert_eq!(indent_to(1.0e300, Indent::Decrease), None);
    assert_eq!(indent_to(-1.0e300, Indent::Increase), None);
    // The indents a step moves move as before.
    assert_eq!(indent_to(0.0, Indent::Increase), Some(0.25));
    assert_eq!(indent_to(0.3, Indent::Increase), Some(0.5));
    assert_eq!(indent_to(99.9, Indent::Increase), Some(100.0));
    assert_eq!(indent_to(-5.0, Indent::Increase), Some(-4.75));
    assert_eq!(indent_to(0.25, Indent::Decrease), Some(0.0));
    assert_eq!(indent_to(150.0, Indent::Decrease), Some(149.75));
    assert_eq!(indent_to(100.0, Indent::Increase), None);
    assert_eq!(indent_to(0.0, Indent::Decrease), None);
}
