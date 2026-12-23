//! What the call has read, of the budgets it shares among its pictures.

use diacraft_svg::read::Limits;

use crate::draw::Problem;

use super::metafile;

/// What the call has read, of the budgets it shares among its pictures.
#[derive(Default)]
pub(super) struct Spent {
    pub(super) bytes: u64,
    pub(super) shapes: u64,
    pub(super) segments: u64,
    pub(super) metafiles: metafile::Budget,
}

impl Spent {
    pub(super) fn check(&self) -> Result<(), Problem> {
        let limits = Limits::CEILING;
        let most = |what: &str, got: u64, max: usize| {
            Problem::failed(format!("the pictures make {got} {what} between them, and Convert to Group makes at most {max} in one step"))
        };
        if self.shapes > limits.max_shapes as u64 {
            return Err(most("shapes", self.shapes, limits.max_shapes));
        }
        if self.segments > limits.max_path_segments as u64 {
            return Err(most("path segments", self.segments, limits.max_path_segments));
        }
        Ok(())
    }
}
