//! Which sections are open, and the one to bring into view the next time the tab is drawn.

use super::EffectSection;

/// Which sections are open, and the one to bring into view the next time the tab is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sections {
    open: [bool; EffectSection::ALL.len()],
    pub(super) reveal: Option<EffectSection>,
}

impl Sections {
    /// Opens `section` and brings it into view; the others stay as they are.
    pub(crate) fn expand(&mut self, section: EffectSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = true;
        }
        self.reveal = Some(section);
    }

    pub(super) fn toggle(&mut self, section: EffectSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = !*open;
        }
    }

    pub(super) fn is_open(&self, section: EffectSection) -> bool {
        self.open.get(section.place()).copied().unwrap_or(false)
    }
}

impl Default for Sections {
    /// Shadow open and the rest closed, as the pane's page pictures it.
    fn default() -> Self {
        let mut open = [false; EffectSection::ALL.len()];
        open[EffectSection::Shadow.place()] = true;
        Sections { open, reveal: None }
    }
}
