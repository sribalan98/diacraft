//! Alt with an arrow key clicks the AutoConnect arrow once for each press, also when several presses come in one frame.

use crate::edit::autoconnect::autoconnect::rectangle_at;
use crate::edit::text::editing::{edit_window, key, shape_ids};
use crate::support::{Rest, Window};
use egui::{Event, Key, Modifiers};

/// The connectors on the first page.
fn connectors(w: &Window) -> usize {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().filter(|c| c.from_cell.as_deref() == Some("EndX")).count()
}

/// One press and release of `key` with `modifiers`, all in one frame.
pub(crate) fn press_in_one_frame(w: &mut Window, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        w.input_mut().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
    }
}

#[test]
fn every_alt_arrow_press_in_one_frame_clicks_the_arrow_once() {
    let mut slow = edit_window([1100.0, 800.0]);
    let a = rectangle_at(&mut slow, 4.0, 4.0);
    slow.state_mut().select(&[a]);
    slow.rest();
    for _ in 0..2 {
        key(&mut slow, Key::ArrowRight, Modifiers::ALT);
    }
    let mut fast = edit_window([1100.0, 800.0]);
    let b = rectangle_at(&mut fast, 4.0, 4.0);
    fast.state_mut().select(&[b]);
    fast.rest();
    for _ in 0..2 {
        press_in_one_frame(&mut fast, Key::ArrowRight, Modifiers::ALT);
    }
    fast.step();
    fast.rest();
    assert_eq!(connectors(&slow), 2, "two presses one by one make two connectors");
    assert_eq!(connectors(&fast), 2, "two presses in one frame are two clicks, each making a connector");
    assert_eq!(shape_ids(&fast).len(), shape_ids(&slow).len(), "the same shapes as two presses one by one");
}
