//! Two-sided printing.

/// Two-sided printing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Duplex {
    /// Whatever the printer's own setting is.
    #[default]
    PrinterDefault,
    OneSided,
    LongEdge,
    ShortEdge,
}

impl Duplex {
    /// The word `print.set` takes and gives.
    pub const fn word(self) -> &'static str {
        match self {
            Duplex::PrinterDefault => "default",
            Duplex::OneSided => "off",
            Duplex::LongEdge => "long",
            Duplex::ShortEdge => "short",
        }
    }

    /// What the Print view calls it.
    pub const fn label(self) -> &'static str {
        match self {
            Duplex::PrinterDefault => "Printer default",
            Duplex::OneSided => "One-sided",
            Duplex::LongEdge => "Two-sided, flip on long edge",
            Duplex::ShortEdge => "Two-sided, flip on short edge",
        }
    }

    pub const ALL: [Duplex; 4] = [Duplex::PrinterDefault, Duplex::OneSided, Duplex::LongEdge, Duplex::ShortEdge];

    pub(super) fn from_word(word: &str) -> Option<Duplex> {
        Duplex::ALL.into_iter().find(|d| d.word().eq_ignore_ascii_case(word))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/duplex/tests.rs"]
mod tests;
