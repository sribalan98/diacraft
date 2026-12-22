use super::*;

use diacraft_engine::draw::alt_text::Part;

use super::super::tests::part;

#[test]
fn a_long_or_protected_text_is_shown_and_never_sent() {
    let long = "x".repeat(300);
    let mut text = Text::of(&part(&long, 300));
    assert_eq!((text.shown.chars().count(), text.was.chars().count()), (255, 255));
    assert!(text.read_only.as_deref().is_some_and(|w| w.contains("300") && w.contains("255")));
    text.shown.push('y');
    assert_eq!(text.changed(false), None);
    let guarded = Text::of(&Part { protected: true, ..part("Note", 4) });
    assert!(guarded.read_only.as_deref().is_some_and(|w| w.contains("GUARD")));
    let formula = Text::of(&Part { formula: Some("Prop.Name".to_owned()), ..part("Pump", 4) });
    assert_eq!((formula.shown.as_str(), formula.formula, formula.read_only), ("Prop.Name", true, None));
}
