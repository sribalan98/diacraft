//! Kani harness of the flags a layer of the layer set is declared with (`chosen_flags`).

/// A layer row's flags, `Visible`, `Print` and `Lock`.
type Flags3 = (bool, bool, bool);

/// `write::model::layer_set::chosen_flags` (the flags a layer of the layer set is written with, `chosen`'s) for **every** three rows (the first row of the layer on
/// each of three pages) and every declaration, or none: a row of the three; with no declaration the first; with one, its own flags exactly when no row differs from them, else
/// the flags of the last row that differs, the page that changed them; and a visible, printed, unlocked layer for no row. (A symbolic count of rows up to three took 206 s:
/// `chosen` collects the rows into a list of that length.)
#[kani::proof]
#[kani::unwind(5)]
fn a_layer_is_declared_as_the_last_page_that_changed_it_says_and_as_the_first_page_with_no_declaration() {
    use super::chosen_flags;
    let rows: [Flags3; 3] = kani::any();
    let was: Option<Flags3> = kani::any();
    assert!(chosen_flags(&[], was) == (true, true, false));
    let got = chosen_flags(&rows, was);
    let n = rows.len();
    assert!(rows.contains(&got));
    match was {
        None => {
            assert!(got == rows[0]);
        }
        Some(w) => {
            let mut last_differing = None;
            for (i, row) in rows.iter().enumerate() {
                if *row != w {
                    last_differing = Some(i);
                }
            }
            match last_differing {
                None => {
                    assert!(got == w);
                }
                Some(i) => {
                    assert!(got == rows[i] && got != w);
                }
            }
        }
    }
    let differs = was.is_some_and(|w| got != w);
    kani::cover!(differs & (n == 3), "a page of three changed the layer");
    kani::cover!(was.is_some_and(|w| got == w) & (n == 3), "no page changed it");
}
