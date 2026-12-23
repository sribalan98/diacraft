use super::*;

#[test]
fn the_work_of_passes_adds_up() {
    let none = StampWork::default();
    let one = none.with(StampCost { parts: 3, items: 40, largest_part_items: 30 });
    assert_eq!(one, StampWork { passes: 1, parts: 3, items: 40 });
    assert_eq!(one.with(StampCost { parts: 2, items: 5, largest_part_items: 4 }), StampWork { passes: 2, parts: 5, items: 45 });
    let big = StampWork { passes: u64::MAX, parts: u64::MAX, items: u64::MAX }.with(StampCost { parts: 1, items: 1, largest_part_items: 1 });
    assert_eq!(big, StampWork { passes: u64::MAX, parts: u64::MAX, items: u64::MAX });
}
