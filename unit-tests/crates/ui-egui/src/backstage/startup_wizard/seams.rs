//! What the setup of File > New shows the tests, behind the `test-support` feature.

use std::any::Any;

use super::Body;
use crate::app::DiacraftApp;
use crate::features::org::import::Import;

impl DiacraftApp {
    /// Whether a real File > New operation is running or the setup waits for a file; the user may cancel it before installation.
    pub fn wizard_working(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| setup.job.is_some() || setup.reading.is_some())
    }

    /// Whether the setup of an organization chart waits for the file chooser of its employee file.
    pub fn choosing_employee_file(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| {
            let body: &dyn Body = setup.body.as_ref();
            let body: &dyn Any = body;
            body.downcast_ref::<Import>().is_some_and(Import::choosing_file)
        })
    }
}
