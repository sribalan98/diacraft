//! What the tests ask of opening an address, behind the `test-support` feature.

use super::ActivationTokens;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Gives the window another source of activation tokens than its own (a test's stand-in).
    #[must_use]
    pub fn with_activation_tokens(mut self, tokens: Box<dyn ActivationTokens>) -> DiacraftApp {
        self.ui.insert.links_out.tokens = Some(tokens);
        self
    }

    /// Whether an address is waiting to be handed over, or being opened on its thread. **A caller that waits for an address to open waits on this.**
    pub fn opening_address(&self) -> bool {
        self.ui.insert.links_out.busy() || (self.ui.insert.links_out.opener.is_some() && self.ui.insert.open_url.is_some())
    }
}
