use super::*;

/// Each piece keeps its cell in device pixels, from its own reference point and advances, whatever the units: the run drawn
/// again writes the same.
#[test]
fn each_piece_keeps_its_cell_in_pixels() {
    let w = Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173]), ([1080, 360], &[173])]);
    assert_eq!(w.pieces.iter().map(|p| p.bounds).collect::<Vec<_>>(), vec![[24, 11, 60, 28], [72, 11, 84, 28]]);
    let units = Written::sample_in(2, 150, 0, &[([180, 180], &[72, 58, 50, 86])]);
    assert_eq!(units.pieces[0].bounds, [24, 8, 60, 28]);
}

#[test]
fn the_generic_family_is_guessed_from_the_name() {
    assert_eq!(pitch_and_family("Liberation Mono"), MODERN_FIXED);
    assert_eq!(pitch_and_family("Noto Serif"), ROMAN_VARIABLE);
    assert_eq!(pitch_and_family("Noto Sans"), SWISS_VARIABLE);
    assert_eq!(pitch_and_family("Quillsans"), SWISS_VARIABLE);
    for name in ["Courier New", "Hack", "Consolas", "Cousine", "American Typewriter", "Liberation Serif Mono"] {
        assert_eq!(pitch_and_family(name), MODERN_FIXED, "{name}");
    }
    for name in ["Times New Roman", "Tinos", "Georgia", "Cambria", "Caladea", "EB Garamond", "Palatino Linotype"] {
        assert_eq!(pitch_and_family(name), ROMAN_VARIABLE, "{name}");
    }
    for name in ["Microsoft Sans Serif", "DejaVu Sans", ""] {
        assert_eq!(pitch_and_family(name), SWISS_VARIABLE, "{name:?}");
    }
}
