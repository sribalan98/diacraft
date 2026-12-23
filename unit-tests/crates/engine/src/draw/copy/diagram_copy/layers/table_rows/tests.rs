use super::*;

/// A page of 4,096 layers and many shapes on the last of them: each membership is one look at the table, not a walk down it.
#[test]
fn a_membership_is_looked_up_and_not_searched_down_the_table() {
    crate::tally::draw::reset();
    let rows = TableRows::new(0..4_096);
    for _ in 0..100 {
        assert!(!rows.names_none(&[4_095]));
    }
    let looked = crate::tally::draw::rows_looked_at();
    assert!(looked <= 100, "{looked} rows looked at");
    assert!(rows.names_none(&[9_999]) && rows.names_none(&[]));
    assert!(!rows.names_none(&[9_999, 3]), "one row the table has is enough");
}
