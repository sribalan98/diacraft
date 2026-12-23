use super::super::*;
use super::*;

#[test]
fn units_moved_into_units_are_followed_to_the_depth_elements_nest_and_no_further() {
    // `n` units of three bytes each, the first moved to the end of the part and each of the others moved into the one before it: a chain `n`
    // deep, each followed by a pass of its own.
    let chain = |n: usize| {
        let source = vec![b'x'; 3 * n];
        let mut s = Splicer::new(&source);
        s.move_unit((0, 3), 3 * n);
        for k in 1..n {
            s.move_unit((3 * k, 3 * k + 3), 3 * (k - 1) + 1);
        }
        s.apply(&mut WriteWork::default(), &Limits::default()).map(|out| out.len())
    };
    assert_eq!(chain(MOST_NESTING), Ok(3 * MOST_NESTING), "a chain as deep as the limit");
    assert!(matches!(chain(MOST_NESTING + 2), Err(WriteError::Mismatch(_))), "past it");
}
