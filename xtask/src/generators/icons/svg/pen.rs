//! Where the pen is while the data of one `path` is read.

use super::{MAX_COORD, Run};
use crate::generators::icons::svg::builder::Builder;
use crate::generators::icons::svg::pt::Pt;
use crate::generators::icons::svg::seg::Seg;

/// Where the pen is while the data of one `path` is read.
pub(super) struct Pen {
    pub(super) at: Pt,
    /// Where the current subpath started.
    pub(super) start: Pt,
    /// The run being drawn: `None` after a close or before the first segment of a subpath.
    pub(super) run: Option<Run>,
    /// Whether a moveto has drawn nothing yet.
    pub(super) fresh: bool,
    /// The last control point of the command before, for `S` and `T`: a cubic's or a quadratic's.
    pub(super) cubic: Option<Pt>,
    pub(super) quad: Option<Pt>,
}

impl Pen {
    /// Draws `seg` from the pen, starting a run when none is open.
    pub(super) fn add(&mut self, seg: Seg, builder: &mut Builder) -> Result<(), String> {
        if seg.points().into_iter().flatten().any(|p| !(p.x.abs() <= MAX_COORD && p.y.abs() <= MAX_COORD)) {
            return Err("path data: a number out of range".to_owned());
        }
        if self.run.is_none() {
            builder.row()?;
            self.run = Some(Run { start: self.at, segs: Vec::new() });
        }
        builder.row()?;
        self.fresh = false;
        if let Some(run) = self.run.as_mut() {
            run.segs.push(seg);
        }
        if let Some(end) = seg.points().into_iter().flatten().last() {
            self.at = end;
        }
        Ok(())
    }

    /// Ends the run being drawn: closed when a `Z` ends it.
    pub(super) fn end(&mut self, builder: &mut Builder, closed: bool) -> Result<(), String> {
        match self.run.take() {
            Some(run) => builder.push(run, closed),
            None => Ok(()),
        }
    }

    /// `Z`: back to the start of the subpath, with a line there when the pen is not there.
    pub(super) fn close(&mut self, builder: &mut Builder) -> Result<(), String> {
        if self.run.is_none() {
            // A second `Z` is nothing. A subpath closed before it draws anything is a dot, which a round cap draws.
            if self.fresh {
                self.add(Seg::Line(self.at), builder)?;
                self.end(builder, true)?;
            }
            return Ok(());
        }
        if !self.at.near(self.start) {
            self.add(Seg::Line(self.start), builder)?;
        }
        self.end(builder, true)?;
        self.at = self.start;
        Ok(())
    }
}
