//! Kani harness of what two steps of the model writer left out, added up (`Left::plus`).

/// `Left::plus` (what a step of the model writer left out, by kind, added up) for **every** two counts: each kind the two added, the largest number where that
/// passes it; and the order of the two does not matter, and nothing added is the count itself.
#[kani::proof]
fn what_two_steps_left_out_adds_up_by_kind_and_never_wraps() {
    use super::Left;
    let any_left = || Left { definitions: kani::any(), layers: kani::any(), styles: kani::any(), containers: kani::any() };
    let (a, b) = (any_left(), any_left());
    let sum = a.plus(b);
    let add = |x: usize, y: usize| (x as u128 + y as u128).min(usize::MAX as u128) as usize;
    assert!(sum.definitions == add(a.definitions, b.definitions) && sum.layers == add(a.layers, b.layers));
    assert!(sum.styles == add(a.styles, b.styles) && sum.containers == add(a.containers, b.containers));
    assert!(sum == b.plus(a) && a.plus(Left::default()) == a);
}
