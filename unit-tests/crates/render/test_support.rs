//! What the renderer's tests read that the program does not: the parallel walk's counts, the images decoded and the steps a cache spent.

use std::sync::atomic::Ordering;

use crate::painting::picture::Pictures;
use crate::{ParStats, Renderer, WorkedCache};

impl Pictures {
    /// How many images have been decoded to pixels since the cache was made (it does not go back to 0 when the cache is cleared).
    pub(crate) fn decoded(&self) -> u64 {
        self.decoded
    }
}

impl Renderer {
    /// How often frames have been shared out since the renderer was made: a count of work done, for a test to see that a frame it drew on many
    /// threads was drawn on them (and not on one, which gives the same pixels).
    pub fn par_stats(&self) -> ParStats {
        self.stats
    }

    /// How many images this renderer has decoded to pixels since it was made: pictures that are rasters, and each bitmap of a metafile
    /// picture. A picture is decoded once and kept, so a frame that draws only pictures already kept leaves this where it was; a frame
    /// out of time decodes at most the pictures it reaches before the time is gone. It is a count of work done, and clearing the caches
    /// ([`Renderer::clear_caches`]) does not put it back to 0.
    pub fn images_decoded(&self) -> u64 {
        self.caches.pictures.decoded()
    }
}

impl WorkedCache {
    /// The steps the frames have spent so far.
    pub fn steps_spent(&self) -> u64 {
        self.spent.load(Ordering::Relaxed).min(self.steps)
    }
}
