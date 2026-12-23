//! [`OpenedStencils::try_add`]: what it checks, and what it leaves alone when it refuses.

use diacraft_doc::Document;

use super::*;
use crate::stencil::bundled_rows;

fn stencil(id: &str) -> OpenedStencil {
    OpenedStencil::new(id.to_owned(), "A".to_owned(), None, 0, ModelCost::default(), Document::empty())
}

fn past_the_limit() -> ModelCost {
    ModelCost { xml_bytes: MAX_OPEN_XML_BYTES + 1, ..ModelCost::default() }
}

fn full() -> OpenedStencils {
    let mut list = OpenedStencils::new();
    for _ in 0..MAX_OPEN_STENCILS {
        let id = list.next_id();
        list.try_add(stencil(&id), None).unwrap();
    }
    list
}

#[test]
fn a_list_that_is_full_takes_no_more_and_says_so_before_it_looks_at_the_cost() {
    let mut list = full();
    assert_eq!(list.try_add(stencil("extra"), None).err(), Some(AddError::TooMany));
    assert_eq!(list.try_add(stencil("extra"), Some(&past_the_limit())).err(), Some(AddError::TooMany));
    assert_eq!(list.len(), MAX_OPEN_STENCILS);
    assert!(list.get("extra").is_none());
}

#[test]
fn a_cost_past_the_limit_is_refused_and_no_cost_is_not_looked_at() {
    let mut list = OpenedStencils::new();
    assert_eq!(list.try_add(stencil("heavy"), Some(&past_the_limit())).err(), Some(AddError::TooMuch));
    assert!(list.is_empty());
    assert_eq!(list.try_add(stencil("unchecked"), None).map(|held| held.id().to_owned()), Ok("unchecked".to_owned()));
    assert_eq!(list.len(), 1);
}

#[test]
fn a_bundled_stencil_stands_among_the_built_in_ones_and_one_that_is_open_stays_as_it_was_in_a_full_list() {
    let row = bundled_rows::rows().first().unwrap();
    let mut list = OpenedStencils::new();
    let first = list.try_add(stencil("x").into_bundled(row), None).unwrap();
    assert!(list.open_builtins().contains(&row.id));
    while list.len() < MAX_OPEN_STENCILS {
        let id = list.next_id();
        list.try_add(stencil(&id), None).unwrap();
    }
    let again = list.try_add(stencil("y").into_bundled(row), Some(&past_the_limit())).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(list.len(), MAX_OPEN_STENCILS);
}
