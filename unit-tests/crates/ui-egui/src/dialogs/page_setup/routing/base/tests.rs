use super::super::tests::root;
use super::super::{Routing, Shown};

#[test]
fn what_the_engine_says_that_the_lists_do_not_have_is_shown_as_the_first_row() {
    let mut odd = root();
    odd.style = "hexagonal".to_owned();
    odd.separate = "sideways".to_owned();
    odd.jump_code = 9;
    odd.jump_style = 77;
    let r = Routing::from_base(odd, Shown::Inches);
    assert_eq!((r.style, r.separate, r.jump_to, r.jump_style), ("right_angle", "unrelated", "0", "arc"));
}
