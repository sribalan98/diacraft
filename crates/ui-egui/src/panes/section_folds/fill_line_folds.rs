//! Which sections are open, and the one to bring into view the next time the tab is drawn.

use super::FillLineSection;

/// Which sections are open, and the one to bring into view the next time the tab is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FillLineFolds {
    open: [bool; FillLineSection::ALL.len()],
    pub(crate) reveal: Option<FillLineSection>,
}

impl FillLineFolds {
    /// Opens `section` and brings it into view; the other stays as it is.
    pub(crate) fn expand(&mut self, section: FillLineSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = true;
        }
        self.reveal = Some(section);
    }

    pub(crate) fn toggle(&mut self, section: FillLineSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = !*open;
        }
    }

    pub(crate) fn is_open(&self, section: FillLineSection) -> bool {
        self.open.get(section.place()).copied().unwrap_or(false)
    }
}

impl Default for FillLineFolds {
    fn default() -> Self {
        FillLineFolds { open: [true; FillLineSection::ALL.len()], reveal: None }
    }
}
