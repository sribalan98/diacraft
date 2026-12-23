use super::*;
use crate::read::values::cells::{Forms, share};

#[test]
fn a_text_is_charged_once_on_each_axis_while_it_is_kept() {
    let mut texts = ShareTexts::default();
    assert_eq!(texts.items(false, Some(0.25)), NEW);
    assert_eq!(texts.items(false, Some(0.25)), 0);
    assert_eq!(texts.items(false, Some(0.25 + 1.0e-12)), 0, "the same to nine places");
    assert_eq!(texts.items(true, Some(0.25)), NEW, "the text names the height");
    assert_eq!(texts.items(false, Some(-0.25)), NEW_BELOW_ZERO);
    assert_eq!(texts.items(false, Some(-0.25)), 0);
}

#[test]
fn a_share_of_zero_is_a_constant_and_one_not_known_is_charged_each_time() {
    let mut texts = ShareTexts::default();
    for zero in [0.0, -0.0, 1.0e-12, -1.0e-12] {
        assert_eq!(texts.items(true, Some(zero)), 0, "{zero:?}");
    }
    assert_eq!([texts.items(true, None), texts.items(true, None)], [NEW_BELOW_ZERO; 2]);
}

#[test]
fn a_text_past_the_most_kept_is_charged_at_every_use() {
    let mut texts = ShareTexts::default();
    let at = |n: usize| Some(f64::from(u32::try_from(n).unwrap() + 1) / 10_000.0);
    assert!((0..MOST_KEPT).all(|n| texts.items(false, at(n)) == NEW));
    assert!((0..MOST_KEPT).all(|n| texts.items(false, at(n)) == 0));
    assert_eq!([texts.items(false, at(MOST_KEPT)), texts.items(false, at(MOST_KEPT))], [NEW; 2]);
}

/// The figures hold what the reader charges for the texts it makes, the longest among them, kept and not.
#[test]
fn a_text_costs_a_read_no_more_than_is_counted() {
    for k in [0.4804, 1.0, 0.123_456_789, 123_456.123_456_789, 98_765_432.123_456_7] {
        for (k, most) in [(k, NEW), (-k, NEW_BELOW_ZERO)] {
            let mut forms = Forms::default();
            share(&mut forms, "Height", k, 1.0, None);
            let (bytes, nodes) = forms.settle();
            assert!(nodes > 0 && bytes.div_ceil(ITEM_BYTES) <= most, "{k}: {bytes} bytes, {nodes} nodes");
        }
    }
}
