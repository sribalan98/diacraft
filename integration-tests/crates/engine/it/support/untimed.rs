//! A renderer with no time limit, for the tests that hold one picture of a drawing against another.

use diacraft_render::{Limits, Renderer};

/// A renderer that draws all of a page however long the machine takes ([`Limits::unlimited_time`]).
///
/// The limits of a window's frame stop it after a stretch of wall-clock time, so on a busy machine a page of many points loses shapes, and two pictures of one page lose different ones. The
/// counts that bound a frame still hold: they depend on the drawing alone.
pub(crate) fn renderer() -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    renderer
}
