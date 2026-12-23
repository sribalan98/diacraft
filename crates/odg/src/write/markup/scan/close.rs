//! The phases of closing one element in the scan.

use super::{Frame, Kid, Role, Scanner};

/// What the element's role closes.
pub(super) fn roles(sc: &mut Scanner<'_>, frame: &Frame, (close_start, end, empty): (usize, usize, bool)) {
    match frame.role {
        Role::Page | Role::Shape(_) | Role::Link | Role::Annotation | Role::PageLayerSet => pages(sc, frame, (close_start, end, empty)),
        Role::Common
        | Role::MasterStyles
        | Role::LayerSet
        | Role::FontFaces
        | Role::AutoStyles
        | Role::Style
        | Role::Layout
        | Role::Props(_)
        | Role::Marker
        | Role::CommonStyle => styles(sc, frame, (close_start, end, empty)),
        _ => {}
    }
}

/// The page's own elements, the shapes on it and its annotations close.
fn pages(sc: &mut Scanner<'_>, frame: &Frame, (close_start, end, empty): (usize, usize, bool)) {
    match frame.role {
        Role::Page => {
            if let Some(page) = sc.scan.pages.last_mut() {
                page.close_start = close_start;
                page.end = end;
                page.empty = empty;
            }
        }
        Role::Shape(_) => {
            if let Some(page) = frame.numbered.and_then(|at| sc.scan.pages.get_mut(at))
                && let Some(shape) = page.shapes.get_mut((frame.shape as usize).saturating_sub(1))
            {
                shape.close_start = close_start;
                shape.end = end;
                if let Some((key, from)) = sc.inside
                    && Some(key.0) == frame.numbered
                    && key.1 == frame.shape
                {
                    shape.kids = (from, u32::try_from(sc.scan.kids.len()).unwrap_or(u32::MAX));
                    sc.inside = None;
                }
            }
        }
        Role::Link => {
            if let Some(page) = sc.scan.pages.last_mut()
                && let Some(link) = frame.link.and_then(|at| page.links.get_mut(at as usize))
            {
                link.end = end;
            }
        }
        Role::Annotation => {
            let at = sc.scan.pages.len().saturating_sub(1);
            if sc.ask.annotation_pages.contains(&at)
                && let Some(last) = sc.scan.pages.last_mut().and_then(|p| p.annotations.last_mut())
            {
                last.1 = end;
            }
        }
        // The page's first layer set is closed: a later one's layers are no rows of the page.
        Role::PageLayerSet => {
            if let Some(page) = sc.scan.pages.last_mut()
                && page.layer_sets == 1
            {
                page.layer_sets = 2;
            }
        }
        _ => {}
    }
}

/// The styles of the part, its auto styles, its fonts, its markers and its layers close.
fn styles(sc: &mut Scanner<'_>, frame: &Frame, (close_start, end, empty): (usize, usize, bool)) {
    match frame.role {
        Role::Common => {
            if let Some(common) = sc.scan.common.as_mut() {
                (common.close_start, common.end, common.empty) = (close_start, end, empty);
            }
        }
        // The first of each, whose start tag the scan noted: a later one closing leaves it alone.
        Role::MasterStyles => {
            if let Some(held) = sc.scan.master_styles.as_mut().filter(|h| h.close_start == h.open.1 && !h.empty && h.end == h.open.1) {
                (held.close_start, held.end, held.empty) = (close_start, end, empty);
            }
        }
        Role::LayerSet => {
            if let Some(held) = sc.scan.layer_set.as_mut().filter(|h| h.close_start == h.open.1 && !h.empty && h.end == h.open.1) {
                (held.close_start, held.end, held.empty) = (close_start, end, empty);
            }
        }
        Role::FontFaces => {
            if let Some(fonts) = sc.scan.fonts.as_mut() {
                (fonts.close_start, fonts.end, fonts.empty) = (close_start, end, empty);
            }
        }
        Role::AutoStyles => {
            if let Some(auto) = sc.scan.auto.as_mut() {
                auto.close_start = close_start;
                auto.end = end;
                auto.empty = empty;
            }
        }
        Role::Style => {
            if let Some(def) = frame.def.and_then(|at| sc.scan.defs.get_mut(at)) {
                (def.close_start, def.end, def.empty) = (close_start, end, empty);
            }
        }
        Role::Layout => {
            if let Some(layout) = frame.def.and_then(|at| sc.scan.layouts.get_mut(at)) {
                (layout.end, layout.empty) = (end, empty);
            }
        }
        Role::Props(kind) => sc.close_props(kind, end, empty),
        Role::Marker => {
            if let Some(marker) = sc.scan.markers.last_mut() {
                marker.end = end;
            }
        }
        Role::CommonStyle => {
            if let Some(style) = sc.scan.common_styles.last_mut() {
                style.end = end;
            }
        }
        _ => {}
    }
}

/// The kid of a shape the scan looks inside closes.
pub(super) fn kid(sc: &mut Scanner<'_>, frame: &Frame, (close_start, end, empty): (usize, usize, bool)) {
    match frame.kid.and_then(|at| sc.scan.kids.get_mut(at)) {
        Some(Kid::Geometry { empty: e, end: en, .. }) => (*e, *en) = (empty, end),
        Some(Kid::Para { empty: e, close_start: cs, end: en, .. }) => (*e, *cs, *en) = (empty, close_start, end),
        Some(Kid::Item { end: en, .. } | Kid::List { end: en, .. } | Kid::Break { end: en, .. } | Kid::Glue { end: en, .. }) => *en = end,
        Some(Kid::Child { close_start: cs, end: en, .. }) => (*cs, *en) = (close_start, end),
        Some(Kid::Alt { plain, end: en, content, .. }) => {
            *en = end;
            content.1 = close_start;
            // An element written empty has no text, and is no row.
            *plain &= !empty;
        }
        None => {}
    }
}
