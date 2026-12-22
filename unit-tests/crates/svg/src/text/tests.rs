use super::*;

#[test]
fn a_face_name_gives_the_css_generic_family() {
    for (name, css) in [
        ("Liberation Mono", "monospace"),
        ("Courier New", "monospace"),
        ("Hack", "monospace"),
        ("Consolas", "monospace"),
        ("Cousine", "monospace"),
        ("American Typewriter", "monospace"),
        ("Liberation Serif Mono", "monospace"),
        ("Noto Serif", "serif"),
        ("Times New Roman", "serif"),
        ("Tinos", "serif"),
        ("Georgia", "serif"),
        ("Cambria", "serif"),
        ("Caladea", "serif"),
        ("EB Garamond", "serif"),
        ("Palatino Linotype", "serif"),
        ("Noto Sans", "sans-serif"),
        ("Microsoft Sans Serif", "sans-serif"),
        ("Quillsans", "sans-serif"),
        ("", "sans-serif"),
    ] {
        assert_eq!(generic(name), css, "{name:?}");
    }
}
