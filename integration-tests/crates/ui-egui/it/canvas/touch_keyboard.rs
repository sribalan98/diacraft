//! The third tap opens a text, and a browser raises a phone's keyboard only inside the touch that asks for it: the window says so at the finger's press.

use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::canvas::touch::{Hand, later, one_rectangle, settle, text_box};
use crate::edit::text::editing::at;

/// The third tap is what the browser must know of at the touch: the flag is set for it, and the text field has the input method in the frame the box opens.
#[test]
fn the_lift_that_opens_a_text_is_known_at_the_touch() {
    let (mut w, _) = one_rectangle();
    let flag = w.state().touch_keyboard_flag();
    let on = at(&w, 5.0, 4.0);
    let mut hand = Hand::new();
    for tap in 1..=3 {
        hand.down(&mut w, 1, on);
        assert_eq!(flag.load(Ordering::Relaxed), tap == 3, "tap {tap}");
        hand.up(&mut w, 1, on);
        let mut steps = 0;
        while tap == 3 && !text_box(&w) && steps < 8 {
            w.step();
            steps += 1;
        }
        if tap == 3 {
            assert!(text_box(&w), "the box opens");
            assert!(w.output().platform_output.ime.is_some(), "with the input method asked for in its first frame");
        }
        settle(&mut w);
        later(&mut w, Duration::from_secs(1));
    }
}
