//! What a read of a file's package data holds, by the cost of the ordinary read of the same file.

use super::{ITEM_BYTES, ReadCost};
use crate::figures::Figures;

/// The cost of a read of 12 shapes: 800 items of 1,000 are the shapes', 150 of them the largest's.
fn cost() -> ReadCost {
    let figures = Figures { shapes: 12, cells: 90, ..Figures::default() };
    ReadCost {
        items: 1_000,
        media_bytes: 5_000,
        tree_nodes: 40,
        inflated_bytes: 6_000,
        figures,
        shape_items: 800,
        largest_shape_items: 150,
        shape_figures: figures,
    }
}

#[test]
fn the_package_data_read_holds_the_largest_shape_and_none_of_the_others() {
    let cost = cost();
    assert_eq!(cost.package_data_bytes(), cost.transient_bytes() + (1_000 - 800 + 150) * ITEM_BYTES + 5_000);
    let more = ReadCost { items: 9_000, shape_items: 8_800, ..cost };
    assert_eq!(more.package_data_bytes(), cost.package_data_bytes(), "8,000 items more of shapes no larger than the largest hold nothing more");
}

#[test]
fn a_cost_that_says_nothing_of_its_shapes_counts_every_item_as_held() {
    let cost = ReadCost { shape_items: 0, largest_shape_items: 0, ..cost() };
    assert_eq!(cost.package_data_bytes(), cost.transient_bytes() + cost.model_bytes());
}

#[test]
fn a_cost_with_the_figures_of_another_drawing_counts_every_item_as_held() {
    let cost = ReadCost { figures: Figures { shapes: 3, ..cost().figures }, ..cost() };
    assert_eq!(cost.package_data_bytes(), cost.transient_bytes() + cost.model_bytes());
}

#[test]
fn it_is_never_less_than_what_every_read_holds_nor_more_than_that_and_a_model_whatever_the_figures_say() {
    for (items, shape_items, largest_shape_items) in
        [(0, 0, 0), (10, 20, 0), (10, 5, 9), (10, u64::MAX, 0), (u64::MAX, 1, 0), (u64::MAX, u64::MAX, u64::MAX)]
    {
        for inflated_bytes in [0, 6_000, u64::MAX] {
            let cost = ReadCost { items, shape_items, largest_shape_items, inflated_bytes, ..cost() };
            let (need, beside) = (cost.package_data_bytes(), cost.transient_bytes());
            assert!(need >= beside && need <= beside.saturating_add(cost.model_bytes()), "{cost:?}: {need}");
        }
    }
}
