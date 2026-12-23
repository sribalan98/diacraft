//! Bringing an element's attributes from the one model's list to the other's: only what differs changes, every other attribute stays, and the
//! names compared grow with the number of the attributes and not with its square.

use diacraft_container::xml::El;
use diacraft_sheetxml::patch::{attribute_compares, sync_attrs};
use proptest::prelude::*;

type Attrs = Vec<(String, String)>;

fn element(attrs: Attrs) -> El {
    El { name: "Cell".to_owned(), attrs, children: Vec::new() }
}

/// What the patch does, written the long way round.
fn long_way(el: &mut El, base: &[(String, String)], now: &[(String, String)]) {
    for (name, _) in base {
        if !now.iter().any(|(n, _)| n == name) {
            el.attrs.retain(|(n, _)| n != name);
        }
    }
    for (name, value) in now {
        if base.iter().find(|(n, _)| n == name).map(|(_, v)| v) != Some(value) {
            el.set_attr(name, value);
        }
    }
}

/// Attributes of up to sixty names in any order, no name twice.
fn attrs() -> impl Strategy<Value = Attrs> {
    let names = prop::sample::subsequence((0..60u32).collect::<Vec<_>>(), 0..60).prop_shuffle();
    (names, prop::collection::vec(0..3u8, 60))
        .prop_map(|(names, values)| names.iter().zip(values).map(|(n, v)| (format!("a{n}"), v.to_string())).collect())
}

#[test]
fn a_list_of_many_attributes_with_one_taken_out_is_compared_a_few_times_for_each() {
    let base: Attrs = (0..10_000).map(|i| (format!("a{i}"), "1".to_owned())).collect();
    let mut now = base[1..].to_vec();
    now[9_000].1 = "2".to_owned();
    now.push(("new".to_owned(), "3".to_owned()));
    let mut el = element(base.clone());
    let before = attribute_compares();
    sync_attrs(&mut el, &base, &now);
    let compared = attribute_compares() - before;
    assert_eq!(el.attrs, now);
    assert!(compared <= 100_000, "{compared} names compared for 10,000 attributes");
}

proptest! {
    /// Whatever the two lists hold, short or long, the element ends as the long way leaves it, the attributes of neither list among it.
    #[test]
    fn an_element_is_patched_to_what_the_long_way_gives(base in attrs(), now in attrs(), kept in attrs()) {
        let held: Attrs = base.iter().cloned().chain(kept.iter().map(|(n, v)| (format!("x{n}"), v.clone()))).collect();
        let (mut patched, mut wanted) = (element(held.clone()), element(held));
        sync_attrs(&mut patched, &base, &now);
        long_way(&mut wanted, &base, &now);
        prop_assert_eq!(patched.attrs, wanted.attrs);
    }
}
