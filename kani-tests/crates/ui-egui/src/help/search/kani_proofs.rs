//! The list of recent searches.
//!
//! **Not proved here:** a list of symbolic ids (picked by symbolic numbers, kept apart by `contains` on bytes) ran out of 20 GB even at a cap of two; one
//! concrete list per harness instead, with the id searched for symbolic.
use super::*;

/// `push_recent` of **every** one of four ids on the list `$kept` (newest first), at the cap `$cap`: the id is first, the list holds no id twice and no more
/// than the cap, and the others keep their order.
macro_rules! recent {
    ($name:ident, [$($kept:literal),*], $cap:literal) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let kept: &[&str] = &[$($kept),*];
            let mut list: Vec<String> = kept.iter().map(|id| (*id).to_owned()).collect();
            let at: usize = kani::any();
            kani::assume(at < IDS.len());
            let id = IDS[at];
            push_recent(&mut list, id, $cap);
            let others = || kept.iter().filter(|other| **other != id);
            assert!(list.len() == (others().count() + 1).min($cap));
            assert!(list[0] == id);
            assert!(list.iter().enumerate().all(|(i, x)| !list[..i].contains(x)));
            assert!(list[1..].iter().zip(others()).all(|(listed, other)| listed == other));
            kani::cover!(kept.contains(&id), "an id searched for again");
            kani::cover!(!kept.contains(&id), "a new id");
        }
    };
}

recent!(a_recent_search_on_a_full_list_of_three_comes_first_once_and_the_oldest_goes, ["c", "b", "a"], 3);
recent!(a_recent_search_on_a_full_list_of_two_comes_first_once_and_the_oldest_goes, ["b", "a"], 2);
recent!(a_recent_search_on_a_list_of_one_comes_first_once, ["a"], 3);

/// The ids searched for.
const IDS: [&str; 4] = ["a", "b", "c", "d"];
