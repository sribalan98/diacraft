//! A pool's box, how wide the strip of its name is and how thick each of its lanes.

use diacraft_bpmn::model::Frame;

/// A pool's box, how wide the strip of its name is and how thick each of its lanes.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::io::formats::bpmnfile) struct PoolFrame {
    pub(in crate::io::formats::bpmnfile) frame: Frame,
    pub(in crate::io::formats::bpmnfile) strip: f64,
    pub(in crate::io::formats::bpmnfile) lanes: Vec<f64>,
    pub(in crate::io::formats::bpmnfile) is_vertical: bool,
}

impl PoolFrame {
    /// The box of the lane at `lane`.
    pub(in crate::io::formats::bpmnfile) fn lane(&self, lane: usize) -> Option<Frame> {
        let thickness = self.lanes.get(lane)?;
        let middle = self.lanes.iter().take(lane).sum::<f64>() + thickness / 2.0;
        let Frame { centre, size } = self.frame;
        Some(if self.is_vertical {
            Frame { centre: (self.frame.left() + middle, centre.1 - self.strip / 2.0), size: (*thickness, size.1 - self.strip) }
        } else {
            Frame { centre: (centre.0 + self.strip / 2.0, self.frame.top() - middle), size: (size.0 - self.strip, *thickness) }
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/grid/pool_frame/tests.rs"]
mod tests;
