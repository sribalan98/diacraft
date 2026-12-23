//! Save Results of the Compare pane: what is done with the file the chooser gave, and the question about a file that is there.

use diacraft_engine::file_access::ScopeHandle;

use super::Ask;
use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, is_there};

impl DiacraftApp {
    /// The chooser's answer: the comparison again, with its items written to `chosen`. A name without `.csv` gets it here, after the dialog asked about the name as it was, so a file
    /// of the new name is asked about before anything is written.
    pub(super) fn save_chosen_results(&mut self, chosen: String) {
        let Some(run) = self.ui.compare.run.as_ref() else { return };
        let (org, other, newer) = (run.org, run.other.clone(), run.newer);
        let mut path = chosen;
        let added = !path.to_ascii_lowercase().ends_with(".csv");
        if added {
            path.push_str(".csv");
        }
        if added && matches!(is_there(&path), Ok(true)) {
            self.saving.replacing = Some(Replacing::Results { path, org, other, newer });
            self.saving.replacing_scope = ScopeHandle::capture();
        } else {
            self.save_results_to(org, &other, newer, path);
        }
    }

    /// The comparison again, with `results`, under the roots of whoever chose the file or answered the question.
    pub(crate) fn save_results_to(&mut self, org: bool, other: &str, newer: bool, path: String) {
        self.ui.compare.pending = Some(Ask::new(org, other, newer, Some(path), true));
    }

    /// The question about Save Results' file goes with the comparison it would write: the pane is closed, or another drawing replaced the one it is of.
    pub(super) fn drop_results_question(&mut self) {
        self.saving.replacing.take_if(|asked| matches!(asked, Replacing::Results { .. }));
    }
}
