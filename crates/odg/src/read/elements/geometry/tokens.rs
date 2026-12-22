//! A reader of SVG path data's tokens.

use crate::read::elements::geometry::Malformed;

/// A reader of SVG path data's tokens. **The writer reads a path with this one too** (`write/splice/shapes/route.rs`, `shifted`): what the reader
/// reads as a path the writer reads as one, and a path the reader refuses the writer leaves as it is.
pub(crate) struct Tokens<'a> {
    bytes: &'a [u8],
    /// Where the next token begins: the bytes before it are read.
    pub(crate) at: usize,
}

impl<'a> Tokens<'a> {
    /// The tokens of `text`, from its first byte.
    pub(crate) fn new(text: &'a str) -> Tokens<'a> {
        Tokens { bytes: text.as_bytes(), at: 0 }
    }

    /// Passes over white space and commas.
    pub(crate) fn skip(&mut self) {
        self.at += self.count_from(self.at, |b| b.is_ascii_whitespace() || b == b',');
    }

    /// How many bytes from `at` on are `is`.
    fn count_from(&self, at: usize, is: impl Fn(u8) -> bool) -> usize {
        self.bytes.get(at..).map_or(0, |rest| rest.iter().take_while(|b| is(**b)).count())
    }

    /// The next command letter, if the next token is one.
    pub(crate) fn command(&mut self) -> Option<u8> {
        self.skip();
        let b = *self.bytes.get(self.at)?;
        if b.is_ascii_alphabetic() && !matches!(b, b'e' | b'E') {
            self.at += 1;
            Some(b)
        } else {
            None
        }
    }

    /// The next number (SVG's grammar: a sign, digits, a fraction, an exponent; numbers may run together, `1-2` and `.5.5`).
    pub(crate) fn number(&mut self) -> Result<f64, Malformed> {
        self.number_at().map(|(_, value)| value)
    }

    /// [`Tokens::number`], and the place its text has in the data: the byte it begins at and the byte after it ends.
    pub(crate) fn number_at(&mut self) -> Result<((usize, usize), f64), Malformed> {
        self.skip();
        let start = self.at;
        let mut i = self.at;
        if matches!(self.bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let whole = self.count_from(i, |b| b.is_ascii_digit());
        i += whole;
        let mut fraction = 0;
        if self.bytes.get(i) == Some(&b'.') {
            fraction = self.count_from(i + 1, |b| b.is_ascii_digit());
            i += 1 + fraction;
        }
        if whole + fraction == 0 {
            return Err(Malformed);
        }
        if matches!(self.bytes.get(i), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.bytes.get(i + 1), Some(b'+' | b'-')));
            let exponent = self.count_from(i + 1 + sign, |b| b.is_ascii_digit());
            if exponent > 0 {
                i += 1 + sign + exponent;
            }
        }
        let text = std::str::from_utf8(self.bytes.get(start..i).ok_or(Malformed)?).map_err(|_| Malformed)?;
        self.at = i;
        text.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| ((start, i), n)).ok_or(Malformed)
    }

    /// An arc's flag: one `0` or `1`, which may run into what follows.
    pub(crate) fn flag(&mut self) -> Result<bool, Malformed> {
        self.skip();
        let b = self.bytes.get(self.at).copied().ok_or(Malformed)?;
        self.at += 1;
        match b {
            b'0' => Ok(false),
            b'1' => Ok(true),
            _ => Err(Malformed),
        }
    }

    pub(super) fn done(&mut self) -> bool {
        self.skip();
        self.at >= self.bytes.len()
    }
}
