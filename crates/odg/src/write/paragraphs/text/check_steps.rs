//! The indexes a save's self-check builds before it walks the paragraphs it wrote.

use std::collections::HashMap;

use super::super::zero;
use crate::write::{PagedStyles, PagedZero, StyleNames, WriteError, WriteWork};

/// The paragraph style each paragraph put in must name, by the shape (indexed once: a look through the list for each shape is quadratic).
pub(super) fn named_styles<'a>(inserted: &'a [PagedStyles], work: &mut WriteWork) -> Result<HashMap<(usize, u32), &'a StyleNames>, WriteError> {
    // The paragraph style each paragraph put in must name, by the shape (indexed once: a look through the list for each shape is quadratic).
    let mut named: HashMap<(usize, u32), &StyleNames> = HashMap::new();
    named
        .try_reserve(inserted.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs a save checks", max: inserted.len() as u64 })?;
    for (page, ord, styles) in inserted {
        named.insert((*page, *ord), styles);
    }
    work.order_steps = work.order_steps.saturating_add(inserted.len() as u64);
    Ok(named)
}

/// What each shape expects of the zero-width elements put in its paragraphs, indexed once.
pub(super) fn expected_zero_elements(zeros: &[PagedZero]) -> Result<HashMap<(usize, u32), &Vec<zero::Expect>>, WriteError> {
    // What each shape expects of the zero-width elements put in its paragraphs, indexed once.
    let mut expected_zero: HashMap<(usize, u32), &Vec<zero::Expect>> = HashMap::new();
    expected_zero
        .try_reserve(zeros.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs a save checks", max: zeros.len() as u64 })?;
    for (page, ord, list) in zeros {
        expected_zero.insert((*page, *ord), list);
    }
    Ok(expected_zero)
}
