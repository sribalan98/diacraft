//! The layers of a picture: each path goes into the nearest earlier layer of its look that nothing painted in between covers, else into a new one.

use super::{Layer, Look, Seg};

/// The most `Geometry` sections of one member.
const SECTIONS_PER_MEMBER: usize = 8;

/// The layers of a picture: each path goes into the nearest earlier layer of its look that nothing painted in between covers, else into a new one.
#[derive(Default)]
pub(super) struct Layers(pub(super) Vec<Layer>);

impl Layers {
    pub(super) fn add(&mut self, look: Look, fills: bool, segs: Vec<Seg>, cover: ((f64, f64), (f64, f64))) {
        for layer in self.0.iter_mut().rev() {
            if layer.look == look && layer.paths.len() < SECTIONS_PER_MEMBER {
                layer.paths.push((fills, segs));
                layer.covers.push(cover);
                return;
            }
            if layer.covers.iter().any(|c| meets(c, &cover)) {
                break;
            }
        }
        self.0.push(Layer { look, paths: vec![(fills, segs)], covers: vec![cover] });
    }
}

/// Whether two boxes share an area.
fn meets(a: &((f64, f64), (f64, f64)), b: &((f64, f64), (f64, f64))) -> bool {
    let ((al, ab), (ar, at)) = *a;
    let ((bl, bb), (br, bt)) = *b;
    al < br - 1e-9 && bl < ar - 1e-9 && ab < bt - 1e-9 && bb < at - 1e-9
}
