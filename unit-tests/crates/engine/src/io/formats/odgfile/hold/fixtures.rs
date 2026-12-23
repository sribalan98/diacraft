//! Test entry points of the hold's walk.

use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::held_beside;
use crate::history::History;

pub(crate) fn walked_steps(current: &Arc<Document>, history: Option<&History>, saved: &[Arc<Page>]) -> (u64, u64) {
    let mut steps = 0;
    let bytes = held_beside(current, current, history, saved, &[], u64::MAX, &mut steps);
    (bytes, steps)
}
