//! What a solid's style says that the fit needs (`dr3d:depth`, `dr3d:end-angle`, `dr3d:horizontal-segments`, `dr3d:back-scale`), with LibreOffice's defaults.

/// What a solid's style says that the fit needs (`dr3d:depth`, `dr3d:end-angle`, `dr3d:horizontal-segments`, `dr3d:back-scale`), with LibreOffice's defaults.
#[derive(Clone, Copy, Debug)]
pub(super) struct SolidStyle {
    pub(super) depth: f64,
    pub(super) end_angle: f64,
    pub(super) segments: usize,
    pub(super) back_scale: f64,
}

impl Default for SolidStyle {
    fn default() -> SolidStyle {
        SolidStyle { depth: 1000.0, end_angle: 360.0, segments: 24, back_scale: 100.0 }
    }
}
