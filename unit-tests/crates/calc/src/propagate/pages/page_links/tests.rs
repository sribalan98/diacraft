use std::collections::HashSet;

use crate::eval::{Budget, Evaluator};
use crate::propagate::pages::tests::{context, instances_of_a_master_that_names_pages, listed, page_seven_is_added};
use crate::rules::KEY_BYTES;

use super::*;

/// A commit that cannot hold those places **gives the listing up before it builds them**, within the memory it is given: 2 MiB cannot hold 100,000 places, the commit ends as out of memory,
/// and nothing of the listing is left to hold.
#[test]
fn a_listing_that_passes_the_memory_of_the_commit_is_given_up_before_it_is_built() {
    let (doc, _) = page_seven_is_added(&instances_of_a_master_that_names_pages(200, 0, 500));
    let mut ctx = context(Budget::DEFAULT_STEPS, 2 << 20);
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let mut links = PageLinks::default();
    links.sync(&mut ev, &doc, true);
    assert!(ev.ctx.stats.memory_exhausted, "{:?}", ev.ctx.stats);
    assert!(ev.ctx.stats.bytes_peak <= 2 << 20, "{:?}", ev.ctx.stats);
    assert_eq!((links.bytes, links.by_name.len()), (0, 0), "the listing is let go of, and not built past what the commit holds");
}

/// **The cells an instance inherits are found within the steps of the call**: a master shape of 200 cells that name the page and 500 instances are 100,000 cells to find, a step each, and a walk
/// of 50,000 steps ends as out of budget and hands back no more cells than it had steps for.
#[test]
fn the_cells_instances_inherit_are_found_within_the_steps_of_the_call() {
    let (doc, names) = page_seven_is_added(&instances_of_a_master_that_names_pages(0, 200, 500));
    let links = listed(&doc);
    let mut ctx = context(50_000, Budget::DEFAULT_BYTES);
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let readers = links.readers_naming(&mut ev, &names);
    assert!(ev.ctx.stats.budget_exhausted, "{:?}", ev.ctx.stats);
    assert!(ev.ctx.stats.steps <= 50_000, "{:?}", ev.ctx.stats);
    assert!(readers.len() <= 50_000, "{} cells for 50,000 steps", readers.len());
}

/// The same walk is held to the memory: the cells it finds are each a place held, and a call of 2 MiB ends as out of memory in it, with the cells it could hold.
#[test]
fn the_cells_instances_inherit_are_found_within_the_memory_of_the_call() {
    let (doc, names) = page_seven_is_added(&instances_of_a_master_that_names_pages(0, 200, 500));
    let links = listed(&doc);
    let mut ctx = context(Budget::DEFAULT_STEPS, 2 << 20);
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let readers = links.readers_naming(&mut ev, &names);
    assert!(ev.ctx.stats.memory_exhausted, "{:?}", ev.ctx.stats);
    assert!(ev.ctx.stats.bytes_peak <= 2 << 20, "{:?}", ev.ctx.stats);
    assert!((readers.len() as u64) * KEY_BYTES <= 2 << 20, "{} cells held in 2 MiB", readers.len());
}

/// The cells of a master shape and of each instance of it are each found once.
#[test]
fn the_cells_of_a_master_and_of_its_instances_are_each_found_once() {
    let (doc, names) = page_seven_is_added(&instances_of_a_master_that_names_pages(0, 3, 4));
    let links = listed(&doc);
    let mut ctx = context(Budget::DEFAULT_STEPS, Budget::DEFAULT_BYTES);
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let readers = links.readers_naming(&mut ev, &names);
    let distinct: HashSet<&Reader> = readers.iter().collect();
    assert_eq!(readers.len(), distinct.len());
    // The master's three rows, and each of the four instances' three.
    assert_eq!(readers.len(), 3 + 4 * 3);
}
