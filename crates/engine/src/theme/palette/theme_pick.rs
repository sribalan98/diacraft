//! A colour picked from a theme: the colour and a tint of it, in percent (0 is the colour itself, above 0 lighter, below 0 darker).

use super::{MAX_TINT, PICK_PREFIX, ThemeSlot};

/// A colour picked from a theme: the colour and a tint of it, in percent (0 is the colour itself, above 0 lighter, below 0 darker).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemePick {
    pub slot: ThemeSlot,
    pub tint: i8,
}

impl ThemePick {
    /// The pick a parameter's text names, after its `theme:` prefix: `accent2`, or `accent2:40` with a tint from -100 to 100.
    pub fn parse(text: &str) -> Result<ThemePick, String> {
        let (word, tint) = match text.split_once(':') {
            Some((word, tint)) => (word, Some(tint)),
            None => (text, None),
        };
        let slot = ThemeSlot::parse(word).ok_or_else(|| {
            format!("`{}` names no theme colour: use light, dark, background, accent1 to accent6 or variant1 to variant7", crate::error::shown(word))
        })?;
        let tint = match tint {
            None => 0,
            Some(t) => match t.trim().parse::<i8>() {
                Ok(n) if (-MAX_TINT..=MAX_TINT).contains(&n) => n,
                _ => return Err(format!("the tint `{}` must be a whole number from -100 (darker) to 100 (lighter)", crate::error::shown(t))),
            },
        };
        Ok(ThemePick { slot, tint })
    }

    /// The word a parameter takes for it: `theme:accent2:40`.
    pub fn word(self) -> String {
        if self.tint == 0 { format!("{PICK_PREFIX}{}", self.slot.id()) } else { format!("{PICK_PREFIX}{}:{}", self.slot.id(), self.tint) }
    }

    /// The formula the cell holds: `THEMEGUARD(THEMEVAL("AccentColor2"))`, or with a tint `THEMEGUARD(MSOTINT(THEMEVAL("AccentColor2"),40))`.
    pub fn formula(self) -> String {
        let call = format!("THEMEVAL(\"{}\")", self.slot.themeval_name());
        if self.tint == 0 { format!("THEMEGUARD({call})") } else { format!("THEMEGUARD(MSOTINT({call},{}))", self.tint) }
    }

    /// What its swatch is called: `Accent 2`, `Accent 2, Lighter 40%`, `Accent 2, Darker 25%`.
    pub fn label(self) -> String {
        match shade_label(self.tint) {
            Some(shade) => format!("{}, {shade}", self.slot.label()),
            None => self.slot.label(),
        }
    }
}

/// The shade a tint is: `Lighter 40%`, `Darker 25%`, and none for the colour itself.
fn shade_label(tint: i8) -> Option<String> {
    match tint {
        0 => None,
        t if t > 0 => Some(format!("Lighter {t}%")),
        t => Some(format!("Darker {}%", -i16::from(t))),
    }
}
