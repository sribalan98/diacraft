use super::super::super::styles::tiles::*;

#[test]
fn a_use_formula_gives_its_name_and_nothing_else_does() {
    assert_eq!(used_name("USE(\"Gx1\")"), Some("Gx1"));
    assert_eq!(used_name("  use ( \"Bricks 2\" ) "), Some("Bricks 2"));
    for other in ["USE(Gx1)", "USE(\"a\"\"b\")", "THEMEVAL()", "254", "USE(\"x\"", "", "US"] {
        assert_eq!(used_name(other), None, "{other}");
    }
}
