//! The Italian catalog against the list of the window's words: the ribbon, the mini toolbar and Options, Language.

use diacraft_i18n::test_support::OFFERED_AT_PERCENT;
use diacraft_i18n::{Catalogs, Lang};

/// The list of the words to translate, as `cargo xtask i18n extract` writes it.
const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));

/// The English text of each row of the list that has the context `ribbon`.
fn ribbon_words() -> Vec<&'static str> {
    let rows = LIST.lines().filter(|line| !line.starts_with('#'));
    rows.filter_map(|line| line.strip_prefix("ribbon\t")).filter_map(|rest| rest.split('\t').next()).collect()
}

fn italian() -> (&'static Catalogs, Lang) {
    let catalogs = Catalogs::embedded();
    (catalogs, catalogs.lang("it").expect("Italian is offered"))
}

/// A length as the fields read it, or a percentage: digits, then `in`, `mm`, `pt` or `%`.
fn is_a_size(text: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '/' | ' '));
    ["in", "mm", "pt"].iter().any(|unit| text.strip_suffix(unit).and_then(|rest| rest.strip_suffix(' ')).is_some_and(number))
        || text.strip_suffix('%').is_some_and(number)
}

/// The share of the ribbon's words a language is offered at has a row in Italian, so that the ribbon in Italian is whole but for a label added after the translation.
#[test]
fn the_ribbons_words_have_italian_rows() {
    let (catalogs, italian) = italian();
    let words = ribbon_words();
    assert!(words.len() >= 700, "the list holds the ribbon's words: {}", words.len());
    let missing: Vec<&str> = words.iter().copied().filter(|word| catalogs.get(italian, "ribbon", word).is_none()).collect();
    let share = (words.len() - missing.len()) * 100 / words.len();
    assert!(share >= OFFERED_AT_PERCENT as usize, "{share}% of {} words have a row; none for {missing:?}", words.len());
}

/// What the style note asks of every row: a length stays as the fields read it, a command that opens a dialog keeps its three dots, a sentence keeps its full stop and a
/// label has none, and a text that starts in lower case still does.
#[test]
fn the_italian_rows_keep_sizes_dots_and_full_stops() {
    let (catalogs, italian) = italian();
    for word in ribbon_words() {
        let Some(row) = catalogs.get(italian, "ribbon", word) else { continue };
        if is_a_size(word) {
            assert_eq!(row, word, "a size stays as the fields read it");
        }
        assert_eq!(row.ends_with("..."), word.ends_with("..."), "{word}: {row}");
        assert_eq!(row.ends_with('.'), word.ends_with('.'), "{word}: {row}");
        let lower = |text: &str| text.chars().next().is_some_and(char::is_lowercase);
        assert_eq!(lower(row), lower(word), "{word}: {row}");
        assert_eq!(row.trim(), row, "{word}");
    }
}

/// The page that offers the languages says, in Italian, which parts of the window are translated, and names the language the system picks.
#[test]
fn the_language_page_has_its_italian_words() {
    let (catalogs, italian) = italian();
    assert_eq!(
        catalogs.get(
            italian,
            "ribbon",
            "The ribbon, the mini toolbar, the drawing's right-click menu, this page and some dialogs are translated so far. The rest is in English."
        ),
        Some(
            "Finora sono tradotti la barra dei comandi, la mini barra degli strumenti, il menu contestuale del disegno, questa pagina e alcune finestre di dialogo. Il resto è in inglese."
        )
    );
    assert_eq!(catalogs.get(italian, "ribbon", "Use the system's language (now: {name})"), Some("Usa la lingua del sistema (ora: {name})"));
    assert_eq!(catalogs.get(italian, "ribbon", "Translated with AI; corrections welcome"), Some("Tradotto con l'IA; le correzioni sono benvenute"));
    assert_eq!(catalogs.tc(italian, "ribbon", "Paste Special..."), "Incolla speciale...");
    assert_eq!(catalogs.tc(italian, "ribbon", "0.5 in"), "0.5 in");
}
