//! What the person has chosen in the Print view.

use diacraft_engine::print::PrintColor;

use super::{Destination, Duplex, PageRange};

/// What the person has chosen in the Print view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrintChoices {
    /// `None` until the printers are listed and one is chosen for the person (the default printer, else the first, else a PDF).
    pub destination: Option<Destination>,
    pub copies: u32,
    pub collate: bool,
    pub duplex: Duplex,
    pub grayscale: bool,
    pub range: PageRange,
    /// Custom Print's Pages and to: the first and the last page, counted from 1 among the pages that print. Both are 1 at first.
    pub from: u32,
    pub to: u32,
}

impl PrintChoices {
    /// The colours the print is drawn in: the preview's, and the PDF's that a printer is given or a file saved.
    pub fn color(&self) -> PrintColor {
        if self.grayscale { PrintColor::Grayscale } else { PrintColor::Color }
    }
}

impl Default for PrintChoices {
    fn default() -> PrintChoices {
        PrintChoices {
            destination: None,
            copies: 1,
            collate: true,
            duplex: Duplex::PrinterDefault,
            grayscale: false,
            range: PageRange::All,
            from: 1,
            to: 1,
        }
    }
}
