//! Test only (`#[cfg(test)]`, never compiled into the library): panics put into a frame's drawing at chosen places, to show that a shape
//! whose drawing panics costs that shape and not the page.
//!
//! A test arms a fault for one shape's `ID` ([`arm`]), draws a page with `Renderer::render`, and reads the result. The drawing calls
//! [`strike`] at four places (placing a shape, drawing it, inside a shadow's blur layer, and the start of a page), and the armed fault
//! panics there, holding one of the frame's `RefCell`s open if the test said so, as the bug of did.

use std::cell::RefCell;

use diacraft_doc::ShapeRef;

use crate::cells::read::Cx;

thread_local! {
    static ARMED: RefCell<Vec<(u32, At, Holding)>> = const { RefCell::new(Vec::new()) };
}

/// The band a test has armed to panic, as the frame's width and the band's first row (the pair is the test's own: no other frame matches it).
static BAND_FAULT: std::sync::Mutex<Option<(u16, u16)>> = std::sync::Mutex::new(None);

/// The share a test has armed to panic, as the frame's width and the share's first top shape.
static SHARE_FAULT: std::sync::Mutex<Option<(u16, usize)>> = std::sync::Mutex::new(None);

/// Where in the drawing a fault strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    /// The start of a page's walk, outside any shape: the whole frame's net catches it.
    Page,
    /// Placing a shape (`Frame::enter`).
    Enter,
    /// Drawing a shape's own geometry and text (`Frame::draw_shape`).
    Draw,
    /// Inside the layer a blurred shadow is drawn in.
    InLayer,
}

/// Which cell of the frame's reading context the panicking code holds open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holding {
    Nothing,
    Skips,
    Themed,
    Eval,
}

/// Arms a fault for shape `shape` (0 for [`At::Page`]). It strikes every time the drawing passes that place, on this thread.
pub(crate) fn arm(shape: u32, at: At, holding: Holding) {
    ARMED.with(|armed| armed.borrow_mut().push((shape, at, holding)));
}

/// Arms a panic in the band of a frame `width` pixels wide that starts at row `first`, on whatever thread draws it (a band is drawn on a
/// thread of its own, which the thread-local list above cannot reach).
pub(crate) fn arm_band(width: u16, first: u16) {
    *BAND_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((width, first));
}

/// Arms a panic in the share of the walk of a frame `width` pixels wide that starts at top shape `first`.
pub(crate) fn arm_share(width: u16, first: usize) {
    *SHARE_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((width, first));
}

/// Takes the share's fault away.
pub(crate) fn disarm_share() {
    *SHARE_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Panics if a fault is armed for this share.
pub(crate) fn strike_share(width: u16, first: usize) {
    let hit = *SHARE_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) == Some((width, first));
    if hit {
        panic!("a test panic in a share of the walk");
    }
}

/// Takes the band's fault away.
pub(crate) fn disarm_band() {
    *BAND_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Panics if a fault is armed for this band.
pub(crate) fn strike_band(width: u16, first: u16) {
    let hit = *BAND_FAULT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) == Some((width, first));
    if hit {
        panic!("a test panic in a band of the frame");
    }
}

/// Takes every fault away.
#[cfg(test)]
pub(crate) fn disarm() {
    ARMED.with(|armed| armed.borrow_mut().clear());
}

/// Panics if a fault is armed for this shape at this place.
fn strike(cx: &Cx<'_, '_>, shape: u32, at: At) {
    let hit = ARMED.with(|armed| armed.borrow().iter().find(|(s, a, _)| *s == shape && *a == at).map(|(_, _, holding)| *holding));
    if let Some(holding) = hit {
        cx.panic_holding(holding);
    }
}

/// Panics if a fault is armed for the start of a page.
pub(crate) fn strike_page(cx: &Cx<'_, '_>) {
    strike(cx, 0, At::Page);
}

/// Panics if a fault is armed for placing this shape.
pub(crate) fn strike_enter(cx: &Cx<'_, '_>, shape: u32) {
    strike(cx, shape, At::Enter);
}

/// Panics if a fault is armed for drawing this shape.
pub(crate) fn strike_draw(cx: &Cx<'_, '_>, shape: u32) {
    strike(cx, shape, At::Draw);
}

/// Panics if a fault is armed for this shape inside the layer of a blurred shadow.
pub(crate) fn strike_in_layer(cx: &Cx<'_, '_>, at: &ShapeRef) {
    strike(cx, cx.res.shape(at).map_or(0, |s| s.id), At::InLayer);
}
