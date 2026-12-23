//! The browser's way of adding a dictionary, chosen on a desktop by the tests.

use super::Session;

impl Session {
    /// Whether `language.add_dictionary` gives the pair to the checker as bytes, to last until the session ends, instead of writing it into the person's folder. A browser keeps
    /// no folder and is always so; a host on another target may ask for it, as a test of the browser's way does.
    pub fn add_dictionaries_for_the_visit(&mut self, on: bool) {
        self.proofing_mut().set_dictionaries_last_a_visit(on);
    }
}
