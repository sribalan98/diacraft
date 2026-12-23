//! What a frame spent, for a parallel walk to add up and judge (`share.rs`).

/// What a frame spent, for a parallel walk to add up and judge (`share.rs`). **Every count that can end a frame, or change what it draws, is here**: one that is
/// not is a whole budget for each share, and the picture then depends on how many there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    pub drawn: usize,
    pub rows: usize,
    pub pushed: usize,
    pub blurs: usize,
    pub blur_pixels: u64,
    pub text_chars: usize,
    pub label_chars: usize,
    /// Rows of the copies of pattern tiles and custom line ends (`limits::MAX_PATTERN_PIECES_PER_FRAME`).
    pub pattern_pieces: usize,
    /// Steps recorded, for a target that records (`Target::recorded`).
    pub nodes: usize,
    /// Units of work charged (`Limits::max_work`).
    pub work: u64,
    /// The time budget (or a count) ended the drawing.
    pub stopped: bool,
    /// A newer request ended it.
    pub cancelled: bool,
    pub bailed: bool,
}

impl Counts {
    /// The two counts together, each held at the largest number it holds; how a frame ended is not a count and is left unset.
    pub(crate) fn plus(&self, other: &Counts) -> Counts {
        self.each(other, usize::saturating_add, u64::saturating_add)
    }

    /// What this holds past an `earlier` count of the same frame; how the frame ended is left unset.
    pub(crate) fn since(&self, earlier: &Counts) -> Counts {
        self.each(earlier, usize::saturating_sub, u64::saturating_sub)
    }

    fn each(&self, other: &Counts, of: fn(usize, usize) -> usize, wide: fn(u64, u64) -> u64) -> Counts {
        Counts {
            drawn: of(self.drawn, other.drawn),
            rows: of(self.rows, other.rows),
            pushed: of(self.pushed, other.pushed),
            blurs: of(self.blurs, other.blurs),
            blur_pixels: wide(self.blur_pixels, other.blur_pixels),
            text_chars: of(self.text_chars, other.text_chars),
            label_chars: of(self.label_chars, other.label_chars),
            pattern_pieces: of(self.pattern_pieces, other.pattern_pieces),
            nodes: of(self.nodes, other.nodes),
            work: wide(self.work, other.work),
            stopped: false,
            cancelled: false,
            bailed: false,
        }
    }
}
