//! The lines of a text, each ended by LF, CR LF or a CR alone.

/// The lines of a text, each ended by LF, CR LF or a CR alone.
pub(super) struct Lines<'a> {
    pub(super) rest: Option<&'a str>,
    /// The number of the line given last.
    pub(super) number: u32,
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        self.number = self.number.saturating_add(1);
        let Some(end) = rest.find(['\r', '\n']) else {
            self.rest = None;
            return Some(rest);
        };
        let (line, after) = rest.split_at_checked(end)?;
        self.rest = after.strip_prefix("\r\n").or_else(|| after.get(1..));
        Some(line)
    }
}
