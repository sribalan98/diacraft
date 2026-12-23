//! An `a:reflection` of an effect entry: each attribute as the part states it, and ECMA-376's default (`CT_ReflectionEffect`) where it states none.

/// An `a:reflection` of an effect entry: each attribute as the part states it, and ECMA-376's default (`CT_ReflectionEffect`) where it states
/// none. Distances are in EMU, angles in 60000ths of a degree, and alphas, positions and scales in 100000ths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectionEntry {
    /// `blurRad`.
    pub blur_emu: i64,
    /// `stA`, `stPos`, `endA` and `endPos`.
    pub start_alpha: i64,
    pub start_pos: i64,
    pub end_alpha: i64,
    pub end_pos: i64,
    /// `dist`.
    pub dist_emu: i64,
    /// `dir` and `fadeDir`.
    pub dir: i64,
    pub fade_dir: i64,
    /// `sx`, `sy`, `kx` and `ky`.
    pub scale_x: i64,
    pub scale_y: i64,
    pub skew_x: i64,
    pub skew_y: i64,
    /// `algn`, as text.
    pub align: String,
    /// `rotWithShape`.
    pub rotate_with_shape: bool,
}

impl Default for ReflectionEntry {
    fn default() -> Self {
        ReflectionEntry {
            blur_emu: 0,
            start_alpha: 100_000,
            start_pos: 0,
            end_alpha: 0,
            end_pos: 100_000,
            dist_emu: 0,
            dir: 0,
            fade_dir: 5_400_000,
            scale_x: 100_000,
            scale_y: 100_000,
            skew_x: 0,
            skew_y: 0,
            align: "b".to_owned(),
            rotate_with_shape: true,
        }
    }
}
