//! What ties a label to the route of its connector: the room a page has for tied labels, and the pin that follows a point of the path.

use diacraft_doc::{Cell as DocCell, Value as DocValue, round9};

use super::{Ex, Made, Page};
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::drawing::groups;
use crate::read::cells::Cell;
use crate::read::geom::{Pt, anchor_t};
use crate::report::{Reading, page_case};

impl Builder {
    /// Whether the page has room for another label tied to a route: one past it is counted, and holds plain values.
    pub(super) fn tie(&mut self, reading: &mut Reading<'_>, page: &mut Page, cell: &Cell) -> bool {
        let tied = page.tied < reading.limits.max_tied_labels;
        if tied {
            page.tied = page.tied.saturating_add(1);
        } else {
            let label = &self.label;
            reading.note_lazy(crate::model::warn::LABEL_NOT_TIED, || page_case(label, &cell.id));
        }
        tied
    }

    /// `PinX` and `PinY` of a shape on the connector `made`, at `at` in the connector's frame: tied, the point of the path at the label's place (`gx`, `gy`) with its offset from that
    /// point; not tied, the values alone.
    pub(super) fn anchor_pin(
        &mut self,
        ex: &Ex<'_, '_>,
        made: &Made<'_>,
        tied: bool,
        (gx, gy): (f64, f64),
        offset: Pt,
        (ax, ay): (f64, f64),
    ) -> Result<(DocCell, DocCell), DrawioError> {
        if !tied {
            return Ok((DocCell::inches(ax), DocCell::inches(ay)));
        }
        let call = format!("POINTALONGPATH(Sheet.{}!Geometry1.Path,{},{})", made.place.id, arg(anchor_t(gx)), arg(round9(gy / 100.0)));
        // PAR returns the anchor in the label's parent frame. Carry the page-axis offset into the same axes.
        let offset = ex.space.group.map_or(offset, |group| groups::turn(offset, -group.rotation));
        let fx = plus(&format!("PNTX(PAR({call}))"), offset.x / 100.0);
        let fy = plus(&format!("PNTY(PAR({call}))"), -offset.y / 100.0);
        let mut f = self.forms();
        Ok((f.length(&fx, ax)?, f.length(&fy, ay)?))
    }
}

/// `base` plus `inches`, as a formula text (a sum, or a difference for a negative number); `base` alone for 0.
fn plus(base: &str, inches: f64) -> String {
    let v = round9(inches);
    if v == 0.0 {
        base.to_owned()
    } else if v < 0.0 {
        format!("{base}-{}", DocValue::number9(-v).text())
    } else {
        format!("{base}+{}", DocValue::number9(v).text())
    }
}

/// The text of a number as a formula's argument.
fn arg(n: f64) -> String {
    DocValue::number9(n).text().to_owned()
}
