//! The run of shapes that kept their order (`longest_increasing`).
use super::*;

macro_rules! run_harnesses {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            /// `longest_increasing` for **every** list of this many places from 0 to 7, repeats included: it marks one mark for each member, the members marked rise
            /// strictly in order, and no rising run of the list is longer.
            #[kani::proof]
            #[kani::unwind(18)]
            fn $name() {
                let seq: [usize; $n] = kani::any();
                kani::assume(seq.iter().all(|v| *v < 8));
                let keep = longest_increasing(&seq);
                assert!(keep.len() == $n);
                let marked = (0..$n).fold(0u32, |bits, at| if keep[at] { bits | 1 << at } else { bits });
                assert!(rises(&seq, marked));
                let longest = (0u32..1 << $n).filter(|&chosen| rises(&seq, chosen)).map(u32::count_ones).max().unwrap_or(0);
                assert!(marked.count_ones() == longest);
                kani::cover!(marked.count_ones() == $n, "the whole list kept its order");
                kani::cover!(marked.count_ones() == 1, "no two kept their order");
            }
        )*
    };
}

run_harnesses! {
    the_longest_run_that_kept_its_order_is_marked_in_any_list_of_three: 3,
    the_longest_run_that_kept_its_order_is_marked_in_any_list_of_four: 4,
}

/// Whether the members of `seq` that `chosen` (a bit for each) picks rise strictly in order.
fn rises(seq: &[usize], chosen: u32) -> bool {
    let mut last: Option<usize> = None;
    for (at, value) in seq.iter().enumerate() {
        if chosen & (1 << at) != 0 {
            if last.is_some_and(|last| last >= *value) {
                return false;
            }
            last = Some(*value);
        }
    }
    true
}
