//! What is left of the caps of one master ([`cap_shape`](super::cap_shape)).

use std::sync::Arc;

use diacraft_doc::{Section, Shape};

/// What is left of the caps of one master ([`cap_shape`](super::cap_shape)).
pub(super) struct Room {
    pub(super) geometry: usize,
    pub(super) geometry_rows: usize,
    pub(super) points: usize,
}

impl Room {
    pub(super) fn cut(&mut self, shape: &mut Shape) {
        let sheet = Arc::make_mut(&mut shape.sheet);
        // The `Geometry` sections past the room are taken out, the first ones kept.
        let geometry: Vec<*const Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(Arc::as_ptr).collect();
        if geometry.len() > self.geometry {
            let past = geometry.get(self.geometry..).unwrap_or_default();
            sheet.remove_sections(|s| past.contains(&std::ptr::from_ref(s)));
        }
        self.geometry = self.geometry.saturating_sub(geometry.len());
        for section in &mut sheet.sections {
            let left = match section.name.as_str() {
                "Geometry" => &mut self.geometry_rows,
                "Connection" => &mut self.points,
                _ => continue,
            };
            if section.rows.len() > *left {
                let past: Vec<usize> = (*left..section.rows.len()).collect();
                Arc::make_mut(section).remove_rows(&past);
            }
            *left = left.saturating_sub(section.rows.len());
        }
    }
}
