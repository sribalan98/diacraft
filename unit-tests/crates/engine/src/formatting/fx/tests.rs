use super::*;

/// A tile's word: lower case, digits and `_`, no two alike, and never `none`, which is the item that removes the kind.
fn words_are_well_formed<T>(tiles: &[(&str, T)], kind: &str) {
    let mut seen = std::collections::HashSet::new();
    for (word, _) in tiles {
        assert!(!word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'), "{kind}: `{word}`");
        assert!(*word != "none" && seen.insert(*word), "{kind}: `{word}` is taken");
    }
}

/// **Every tile name parses** (the seed's rule for the tables A1 leaves empty): what a later fill of a table adds is checked by this.
#[test]
fn every_tile_name_is_a_word_its_preset_reads() {
    words_are_well_formed(REFLECTION_TILES, "reflection");
    words_are_well_formed(GLOW_TILES, "glow");
    words_are_well_formed(SOFT_EDGES_TILES, "soft edges");
    words_are_well_formed(BEVEL_TILES, "bevel");
    words_are_well_formed(ROTATION_3D_TILES, "3-D rotation");
    for (word, format) in REFLECTION_TILES {
        assert_eq!(reflection_preset(word), Some(*format), "{word}");
    }
    for (word, format) in GLOW_TILES {
        assert_eq!(glow_preset(word), Some(*format), "{word}");
    }
    for (word, format) in SOFT_EDGES_TILES {
        assert_eq!(soft_edges_preset(word), Some(*format), "{word}");
    }
    for (word, size) in BEVEL_TILES {
        assert!(bevel_type(word).is_some_and(|n| n != 0), "{word} is no bevel name");
        assert_eq!(bevel_tile(word), Some(*size), "{word}");
    }
    for (word, format) in ROTATION_3D_TILES {
        assert_eq!(rotation_3d_preset(word), Some(*format), "{word}");
    }
}

/// Until the reference's values are measured, every gallery holds only its "No ..." item.
#[test]
fn no_tile_ships_with_values_that_were_not_measured() {
    assert!(
        REFLECTION_TILES.is_empty() && GLOW_TILES.is_empty() && SOFT_EDGES_TILES.is_empty() && BEVEL_TILES.is_empty() && ROTATION_3D_TILES.is_empty()
    );
    for none in [
        reflection_preset("none").is_some(),
        glow_preset("NONE").is_some(),
        soft_edges_preset("none").is_some(),
        rotation_3d_preset("none").is_some(),
    ] {
        assert!(none);
    }
    assert!(glow_preset("glow_5_accent_1").is_none());
}

/// The numbers of the words of the pane, both ways.
#[test]
fn the_words_of_the_pane_and_their_numbers_go_both_ways() {
    for (word, n) in BEVELS {
        assert_eq!((bevel_type(word), bevel_word(n)), (Some(n), Some(word)));
    }
    for n in [8, 12, 13, u8::MAX] {
        assert_eq!(bevel_word(n), None, "{n}");
    }
    for (at, word) in MATERIALS.iter().enumerate() {
        let n = u8::try_from(at + 1).unwrap();
        assert_eq!((material_type(word), material_word(n)), (Some(n), Some(*word)));
    }
    for (at, word) in LIGHTS.iter().enumerate() {
        let n = u8::try_from(at + 1).unwrap();
        assert_eq!((lighting_type(word), lighting_word(n)), (Some(n), Some(*word)));
    }
    assert_eq!((material_word(0), material_word(12), lighting_word(0), lighting_word(16)), (None, None, None, None));
}

/// A number that is not finite never reaches a cell: `held` answers a number in range.
#[test]
fn a_number_that_is_not_finite_is_held_in_range() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let got = held(value, 1.0, 5.0);
        assert!(got.is_finite() && (1.0..=5.0).contains(&got), "{value} {got}");
    }
    assert_eq!((held(-1.0, 0.0, 10.0), held(11.0, 0.0, 10.0), held(5.0, 0.0, 10.0)), (0.0, 10.0, 5.0));
}
