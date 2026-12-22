//! A page being read: the read it belongs to, the page's name for the cases of its warnings, and the two warnings that count every cell of the page in one.

use super::warn;
use crate::read::decode::warn as file_warn;
use crate::read::geom::{clamp_to, parse_px};
use crate::report::{Reading, page_case};

/// A page being read: the read it belongs to, the page's name for the cases of its warnings, and the two warnings that count every cell of the page in one.
pub(crate) struct PageReading<'a, 'l> {
    /// The read.
    pub(crate) reading: &'a mut Reading<'l>,
    /// The page's name as the warnings name it, not escaped.
    pub(crate) label: String,
    unknown: Vec<String>,
    unknown_more: bool,
    unknown_any: bool,
    numbers: u64,
}

impl<'a, 'l> PageReading<'a, 'l> {
    pub(crate) fn new(reading: &'a mut Reading<'l>, label: String) -> Self {
        PageReading { reading, label, unknown: Vec::new(), unknown_more: false, unknown_any: false, numbers: 0 }
    }

    /// Counts an attribute that is not listed: its name goes in the case of the page's warning when there is room (`MAX_UNKNOWN_NAMES`), each once.
    pub(crate) fn unknown_attr(&mut self, name: &str) {
        self.unknown_any = true;
        if self.unknown.iter().any(|known| known == name) {
            return;
        }
        if self.unknown.len() < crate::limits::MAX_UNKNOWN_NAMES {
            self.unknown.push(name.chars().take(24).collect());
        } else {
            self.unknown_more = true;
        }
    }

    /// Counts an element that is not read, by its name: a case of its own, and no page named.
    pub(crate) fn unknown_element(&mut self, name: &str) {
        self.reading.note(file_warn::UNKNOWN_ELEMENT, name);
    }

    /// Counts a number that was repaired.
    pub(crate) fn bad_number(&mut self) {
        self.numbers = self.numbers.saturating_add(1);
    }

    /// Notes a warning of `class` with the case `<page>: <subject>`.
    pub(crate) fn note(&mut self, class: &'static str, subject: &str) {
        let label = &self.label;
        self.reading.note_lazy(class, || page_case(label, subject));
    }

    /// `text` as a number of the file: the value of a decimal number within the cap, or 0 for anything else, each repair counted.
    pub(crate) fn number(&mut self, text: &str) -> f64 {
        let limits = self.reading.limits;
        match parse_px(text, limits.max_number_bytes) {
            Some(v) => {
                let held = clamp_to(v, limits.max_coord_px);
                if held != v {
                    self.bad_number();
                }
                held
            }
            None => {
                self.bad_number();
                0.0
            }
        }
    }

    /// [`number`](PageReading::number) for a width or a height: below 0 is 0, counted.
    pub(crate) fn size(&mut self, text: &str) -> f64 {
        let v = self.number(text);
        if v < 0.0 {
            self.bad_number();
            0.0
        } else {
            v
        }
    }

    /// Ends the page: the two warnings that it counted in one each.
    pub(crate) fn finish(self) {
        let PageReading { reading, label, unknown, unknown_more, unknown_any, numbers } = self;
        if unknown_any {
            let mut names = unknown.join(", ");
            if unknown_more {
                names.push_str(", \u{2026}");
            }
            reading.note_lazy(warn::UNKNOWN_ATTRIBUTE, || page_case(&label, &names));
        }
        if numbers > 0 {
            let words = if numbers == 1 { "1 number".to_owned() } else { format!("{numbers} numbers") };
            reading.note_lazy(warn::BAD_NUMBER, || page_case(&label, &words));
        }
    }
}
