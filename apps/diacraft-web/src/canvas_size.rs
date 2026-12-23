//! The size the canvas's backing store must have, decided without a browser.
//!
//! The web runner sizes the canvas from the `devicePixelContentBoxSize` its `ResizeObserver` reports, and takes the window's size in points
//! to be that over `window.devicePixelRatio`. Chrome's device emulation (DevTools' device mode, Lighthouse's mobile runs, test tools that set
//! a device scale factor) reports that box in CSS pixels where the ratio is over 1, so a 1200 by 700 page at a ratio of 2 got a window of 600
//! by 350 points, drawn twice too big. A real scale factor is reported right (measured in Chrome and Firefox), so only the emulation shows it.
//!
//! The canvas is laid out to the page's size (`page.css`), so its CSS size times the ratio is its size in device pixels. [`correction`]
//! compares the two and, past the browser's own rounding ([`TOLERANCE`]), says what the canvas's pixels must be. `web.rs` beside it applies
//! that before every frame, so a browser that reports the box right never meets it.

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

/// The most pixels the canvas is given on a side: past what any graphics surface takes, so that a size the browser makes up (a page of a million CSS pixels) cannot ask for more than a surface can
/// have. The largest surface of the common GPUs is 16,384 pixels.
pub const MAX_SIDE: u32 = 16_384;

/// The most a side's pixels may differ from the page's size times the ratio before the canvas is thought wrong: the browser rounds its box to whole device pixels (one pixel), the page's size is
/// fractional under browser zoom (a pixel more when it is rounded again), and a margin besides. A canvas that is more than this out is not the browser's rounding.
pub const TOLERANCE: u32 = 3;

/// The pixels the canvas must have for a page of `css` size (width and height, in CSS pixels) at `pixel_ratio` device pixels to the CSS pixel: each side rounded to a whole pixel, at least 1 and at
/// most [`MAX_SIDE`]. `None` for a size that is not one (not a number, not finite, no room) or a ratio that is not one, which are left to the browser.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a finite rounded side is clamped from 1 to MAX_SIDE")]
pub fn wanted(css: (f64, f64), pixel_ratio: f64) -> Option<(u32, u32)> {
    let side = |css: f64| -> Option<u32> {
        let pixels = (css * pixel_ratio).round();
        if !css.is_finite() || css <= 0.0 || !pixel_ratio.is_finite() || pixel_ratio <= 0.0 || !pixels.is_finite() {
            return None;
        }
        // Clamped before the cast, so that a value past a `u32` is the limit and not a wrapped number.
        Some(pixels.clamp(1.0, f64::from(MAX_SIDE)) as u32)
    };
    Some((side(css.0)?, side(css.1)?))
}

/// What the canvas's pixels must be set to, when the canvas has `have` pixels and the page's size is `css` at `pixel_ratio`: `Some` when either side is more than [`TOLERANCE`] pixels from
/// [`wanted`], and then both sides, as [`wanted`] gives them; `None` when the canvas is right, or when nothing can be said ([`wanted`] has no answer).
pub fn correction(have: (u32, u32), css: (f64, f64), pixel_ratio: f64) -> Option<(u32, u32)> {
    let want = wanted(css, pixel_ratio)?;
    let out = |have: u32, want: u32| have.abs_diff(want) > TOLERANCE;
    (out(have.0, want.0) || out(have.1, want.1)).then_some(want)
}
