//! A paragraph's text as it is built (the white-space rules of ODF, `docs/diacraft-format.md` 4.3): one string, with the spaces of a run kept as a count until a character or the end comes, so that the text costs what it is long, and not a piece for each word and each run.

use super::{RUN_CLOSE, RUN_OPEN, is_space};

/// A paragraph's text as it is built (the white-space rules of ODF, `docs/diacraft-format.md` 4.3): one string, with the spaces of a run kept as a
/// count until a character or the end comes, so that the text costs what it is long, and not a piece for each word and each run.
pub(super) struct Para {
    pub(super) out: String,
    /// Spaces so far in the run that has not been written (a literal run is one; `text:s` adds its count).
    run: u128,
    /// The last thing was a white-space character that a run already stands for (or the paragraph's start, which drops its leading ones).
    in_run: bool,
    /// The last thing was a space a run of literal white space made.
    trailing: bool,
    /// The run of literal white space that made it holds a tab, a line feed or a carriage return: it lays the file out, and the paragraph's end drops its space.
    lays_out: bool,
}

impl Para {
    pub(super) fn new(outermost: bool) -> Para {
        Para { out: String::new(), run: 0, in_run: outermost, trailing: false, lays_out: false }
    }

    fn space(&mut self, n: u128) {
        // Saturating: a sum of u64 counts of at most six million elements cannot reach u128's end, and no wrap could unmake a difference.
        self.run = self.run.saturating_add(n);
    }

    /// The run, written: nothing for none, a space for one, a counted run for more.
    fn write_run(&mut self) {
        match self.run {
            0 => {}
            1 => self.out.push(' '),
            n => {
                self.out.push(RUN_OPEN);
                self.out.push_str(&n.to_string());
                self.out.push(RUN_CLOSE);
            }
        }
        self.run = 0;
    }

    pub(super) fn text(&mut self, t: &str) {
        for c in t.chars() {
            if is_space(c) {
                if !self.in_run {
                    self.space(1);
                    self.in_run = true;
                    self.trailing = true;
                    self.lays_out = false;
                }
                self.lays_out |= c != ' ';
            } else {
                self.write_run();
                self.out.push(c);
                self.in_run = false;
                self.trailing = false;
            }
        }
    }

    /// `text:s`: spaces that no run absorbs and the end does not drop.
    pub(super) fn explicit(&mut self, n: u128) {
        self.space(n);
        self.in_run = false;
        self.trailing = false;
    }

    /// An element or an instruction ends the run, and the text before it.
    pub(super) fn barrier(&mut self) -> Option<String> {
        self.write_run();
        self.in_run = false;
        self.trailing = false;
        if self.out.is_empty() { None } else { Some(std::mem::take(&mut self.out)) }
    }

    /// The end of an outermost paragraph drops the last space a run made when that run lays the file out.
    pub(super) fn finish(&mut self, outermost: bool) -> Option<String> {
        if outermost && self.trailing && self.lays_out {
            self.run = self.run.saturating_sub(1);
        }
        self.barrier()
    }
}
