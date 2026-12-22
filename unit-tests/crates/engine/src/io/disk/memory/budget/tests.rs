use super::*;

#[test]
fn limits_beside_what_is_held_are_the_budget_less_it_and_never_under_nothing() {
    let budget = diacraft_vsdx::MAX_MEMORY;
    assert_eq!(limits_beside(0).max_memory, budget);
    assert_eq!(limits_beside(1_234).max_memory, budget - 1_234);
    assert_eq!(limits_beside(budget).max_memory, 0);
    assert_eq!(limits_beside(u64::MAX).max_memory, 0);
    // Every other limit is the reader's own.
    assert_eq!(limits_beside(1_000).max_items, diacraft_vsdx::Limits::default().max_items);
}
