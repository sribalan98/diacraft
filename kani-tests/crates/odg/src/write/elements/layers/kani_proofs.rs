//! Kani harness of the row of a layer that decides the flags it is written with (`deciding`).
//!
//! **Not proved here** (maps and sets, strings: traps of `docs/proofs.md`): `PageLayers::of`, `reflagged` and `layers_text`. The unit tests
//! hold them.

/// A layer row's flags, `Visible`, `Print` and `Lock`.
type Flags3 = (bool, bool, bool);

/// `write::layers::deciding` (the row of a layer, among its first row on each page, that decides the flags it is written with) for **every** list of
/// up to four rows of any flags now and as read: the last row whose flags changed, and none exactly when no row changed.
#[kani::proof]
#[kani::unwind(6)]
fn the_row_of_a_layer_that_changed_last_decides_its_flags_and_none_when_none_changed() {
    use super::deciding;
    let all: [(Flags3, Flags3); 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let rows = &all[..n];
    let got = deciding(rows);
    match got {
        Some(i) => {
            assert!(i < n && rows[i].0 != rows[i].1);
            for later in &rows[i + 1..] {
                assert!(later.0 == later.1);
            }
        }
        None => {
            for row in rows {
                assert!(row.0 == row.1);
            }
        }
    }
    kani::cover!(got.is_some_and(|i| i + 1 < n), "a changed row before an unchanged one");
    kani::cover!(got.is_none() & (n == 4), "four rows, none changed");
}
