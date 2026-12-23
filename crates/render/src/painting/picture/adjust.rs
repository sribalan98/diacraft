//! The adjustments of `Image Properties` for a picture of pixels: `Transparency` is
//! drawn, and the others are named as not drawn. A metafile takes none of them.

use diacraft_doc::SheetRef;
use vello_cpu::Pixmap;

use crate::cells::read::Cx;

/// The opacity of a picture as decoded, of 255.
pub(super) const OPAQUE: u8 = u8::MAX;

/// The opacity `Transparency` leaves the picture of the shape at `sheet`, of 255: one less the share the cell names, which is held
/// to 0 to 1.
pub(super) fn opacity(cx: &Cx<'_, '_>, sheet: &SheetRef) -> u8 {
    let share = cx.num(sheet, "Transparency").clamp(0.0, 1.0);
    ((1.0 - share) * 255.0).round() as u8
}

/// The names of the cells of the shape at `sheet` that ask for an adjustment which is not drawn, or `None` when each leaves a picture as
/// it is.
pub(super) fn left_out(cx: &Cx<'_, '_>, sheet: &SheetRef) -> Option<String> {
    let moved = |name: &str, neutral: f64| (cx.num_or(sheet, name, neutral).clamp(0.0, 1.0) - neutral).abs() > 1.0e-9;
    // `Gamma` has no stated range, and one of 0 or less skips its step.
    let gamma = cx.num_or(sheet, "Gamma", 1.0);
    let names: Vec<&str> = [
        ("Brightness", moved("Brightness", 0.5)),
        ("Contrast", moved("Contrast", 0.5)),
        ("Gamma", gamma > 0.0 && (gamma - 1.0).abs() > 1.0e-9),
        ("Blur", moved("Blur", 0.0)),
        ("Sharpen", moved("Sharpen", 0.0)),
        ("Denoise", moved("Denoise", 0.0)),
    ]
    .into_iter()
    .filter_map(|(name, asked)| asked.then_some(name))
    .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// `byte` times `opacity` of 255, to the nearest.
pub(super) fn scaled(byte: u8, opacity: u8) -> u8 {
    u8::try_from((u16::from(byte) * u16::from(opacity) + 127) / 255).unwrap_or(u8::MAX)
}

/// `image` with the alpha of every pixel scaled to `opacity` of 255. The pixels are premultiplied, so all four bytes of each are
/// scaled, and their colour stays.
pub(super) fn faded_pixmap(image: &Pixmap, opacity: u8) -> Pixmap {
    let mut faded = image.clone();
    for byte in faded.data_as_u8_slice_mut() {
        *byte = scaled(*byte, opacity);
    }
    faded
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/adjust/tests.rs"]
mod tests;
