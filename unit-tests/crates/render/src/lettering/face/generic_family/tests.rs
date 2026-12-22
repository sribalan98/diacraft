use super::GenericFamily::{Monospace, SansSerif, Serif};
use super::*;

#[test]
fn a_face_name_says_its_generic_family() {
    for (name, family) in [
        ("Liberation Mono", Monospace),
        ("Courier New", Monospace),
        ("Hack", Monospace),
        ("Consolas", Monospace),
        ("Cousine", Monospace),
        ("American Typewriter", Monospace),
        ("MONOSPACE", Monospace),
        ("Liberation Serif Mono", Monospace),
        ("Noto Serif", Serif),
        ("SERIF", Serif),
        ("Times New Roman", Serif),
        ("Tinos", Serif),
        ("Georgia", Serif),
        ("Cambria", Serif),
        ("Caladea", Serif),
        ("EB Garamond", Serif),
        ("Palatino Linotype", Serif),
        ("Noto Sans", SansSerif),
        ("Microsoft Sans Serif", SansSerif),
        ("DejaVu Sans", SansSerif),
        ("Quillsans", SansSerif),
        ("", SansSerif),
    ] {
        assert_eq!(generic_family(name), family, "{name:?}");
    }
}
