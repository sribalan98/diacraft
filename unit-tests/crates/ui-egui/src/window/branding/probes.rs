use super::Artwork;

impl Artwork {
    /// Makes the splash picture a decode that failed with `why`: for the test of what the window does with a picture it cannot read.
    pub(crate) fn break_splash_for_test(&mut self, why: &str) {
        self.splash = Some(Err(why.to_owned()));
    }
}
