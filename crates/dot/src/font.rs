//! A font name taken apart into a family and a style.

/// Most characters of a family's name.
const MOST_CHARS: usize = 255;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    pub family: String,
    pub bold: bool,
    pub italic: bool,
}

impl Font {
    /// The font a label has when the file names none.
    pub(crate) fn times() -> Font {
        Font { family: "Times".to_owned(), bold: false, italic: false }
    }
}

/// What a word says of the style: bold, italic. `None` for a word that says nothing of it.
fn style_word(word: &str) -> Option<(bool, bool)> {
    let styles = [
        ("roman", (false, false)),
        ("regular", (false, false)),
        ("bold", (true, false)),
        ("italic", (false, true)),
        ("oblique", (false, true)),
        ("bolditalic", (true, true)),
        ("boldoblique", (true, true)),
    ];
    styles.iter().find(|(name, _)| word.eq_ignore_ascii_case(name)).map(|(_, style)| *style)
}

/// The font `name` names: a PostScript name (`Helvetica-BoldOblique`), a name with its style after a colon (`times:italic`) or with the style as its last words (`Arial Bold Italic`).
/// `None` for a name no font has: one that is too long or holds a control character.
pub(crate) fn read(name: &str) -> Option<Font> {
    if name.chars().take(MOST_CHARS + 1).count() > MOST_CHARS || name.chars().any(char::is_control) {
        return None;
    }
    let (family, words): (&str, Vec<&str>) =
        if let Some((family, style)) = name.rsplit_once('-').filter(|(_, style)| style_word(style.trim()).is_some()) {
            (family, vec![style.trim()])
        } else if let Some((family, style)) = name.split_once(':') {
            (family, style.split([':', ' ', '=', ',']).collect())
        } else {
            last_words(name)
        };
    let family = family.trim();
    let font = words.into_iter().filter_map(style_word).fold(Font::times(), |font, (bold, italic)| Font {
        bold: font.bold || bold,
        italic: font.italic || italic,
        ..font
    });
    // A name that is all style is a style of the usual family.
    Some(if family.is_empty() { font } else { Font { family: family.to_owned(), ..font } })
}

/// The name without the words of style it ends with, and those words.
fn last_words(name: &str) -> (&str, Vec<&str>) {
    let mut family = name.trim();
    let mut words = Vec::new();
    while let Some(word) = family.rsplit(' ').next().filter(|word| style_word(word).is_some() && !word.eq_ignore_ascii_case("roman")) {
        words.push(word);
        family = family.get(..family.len() - word.len()).unwrap_or_default().trim_end();
    }
    (family, words)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/font/tests.rs"]
mod tests;
