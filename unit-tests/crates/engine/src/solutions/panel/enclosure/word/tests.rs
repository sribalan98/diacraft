use super::*;

#[test]
fn the_marker_words_are_the_designs() {
    for (word, part) in [
        ("enclosure-8", Word::Enclosure),
        ("enclosure-12", Word::Enclosure),
        ("enclosure-24", Word::Enclosure),
        ("breaker-1", Word::Breaker1),
        ("breaker-2", Word::Breaker2),
        ("filler", Word::Filler),
        ("symbol-1", Word::Symbol1),
        ("symbol-2", Word::Symbol2),
        ("load", Word::Load),
        ("directory", Word::Directory),
    ] {
        assert_eq!(Word::parse(word), Some(part), "{word}");
    }
    for other in ["plant", "bed", "planting-key", "enclosure-6", "Breaker-1", ""] {
        assert_eq!(Word::parse(other), None, "{other}");
    }
}
