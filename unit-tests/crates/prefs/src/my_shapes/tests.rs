//! The rules of My Shapes that need no folder: any text is judged without a panic, and what passes can never leave its folder.

use proptest::prelude::*;

use super::*;

fn file(text: &str, bytes: u64) -> MyShapesFile {
    MyShapesFile { name: MyShapesName::parse(text).unwrap_or_else(|e| panic!("{text}: {e}")), bytes }
}

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]
    #[test]
    fn a_name_that_passes_holds_no_separator_no_control_character_and_no_dots_pair(text in ".{0,160}") {
        if let Ok(name) = MyShapesName::parse(&text) {
            let s = name.as_str();
            prop_assert!(s.len() <= MAX_NAME_BYTES);
            prop_assert!(!s.contains(['/', '\\']) && !s.contains(".."));
            prop_assert!(!s.chars().any(char::is_control));
            prop_assert!(TYPES.iter().any(|t| s.to_ascii_lowercase().ends_with(t)));
            prop_assert!(!name.stem().trim().is_empty());
        }
    }

    #[test]
    fn a_name_from_arbitrary_bytes_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
        if let Ok(text) = std::str::from_utf8(&bytes) {
            let _ = MyShapesName::parse(text);
            let _ = MyShapesName::with_default_type(text);
        }
    }
}

#[test]
fn the_order_puts_favorites_first_and_then_names_without_regard_to_case() {
    let mut files = vec![file("b.vssx", 1), file("A.vssx", 1), file("a.vssx", 1), file("Favorites.vssm", 1), file("favorites.diacraft-stencil", 1)];
    order(&mut files);
    let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["favorites.diacraft-stencil", "Favorites.vssm", "A.vssx", "a.vssx", "b.vssx"]);
}
