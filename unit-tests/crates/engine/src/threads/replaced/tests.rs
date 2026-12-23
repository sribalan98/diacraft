use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::Replaced;

thread_local! {
    static HELD: RefCell<Option<u32>> = const { RefCell::new(None) };
}

fn held() -> Option<u32> {
    HELD.with(|held| *held.borrow())
}

#[test]
fn a_guard_holds_the_value_entered_and_dropping_it_puts_back_what_was_there() {
    assert_eq!(held(), None);
    let outer = Replaced::enter(&HELD, Some(1));
    assert_eq!(held(), Some(1));
    {
        let _inner = Replaced::enter(&HELD, Some(2));
        assert_eq!(held(), Some(2));
        let _cleared = Replaced::enter(&HELD, None);
        assert_eq!(held(), None);
    }
    assert_eq!(held(), Some(1), "one inside another puts back the outer one's value");
    drop(outer);
    assert_eq!(held(), None);
}

#[test]
fn a_guard_puts_back_what_was_there_while_a_panic_unwinds() {
    let _outer = Replaced::enter(&HELD, Some(1));
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let _inner = Replaced::enter(&HELD, Some(2));
        assert_eq!(held(), Some(2));
        panic!("unwinds through the guard");
    }));
    assert!(caught.is_err());
    assert_eq!(held(), Some(1));
}
