use super::*;

use crate::layout::items::tests::{items, shape};

#[test]
fn each_kind_of_item_is_split_and_named() {
    let text = "\
//! Docs.
#![forbid(unsafe_code)]

mod a;
pub mod b;
use std::fmt;
pub use a::{B, C};
extern crate alloc;

macro_rules! twice {
    ($e:expr) => {
        $e + $e
    };
}

const ONE: u8 = { 1 };
static mut TWO: [u8; 2] = [1, 2];
thread_local! { static T: u8 = const { 0 }; }
struct S(u8);
pub(crate) enum E { X }
union U { a: u8 }
pub trait Tr: Sized {}
type Alias<T> = Vec<T>;
impl S {}
impl<T: Fn(u8) -> u8> Tr for S where T: Into<u8> {}
pub const unsafe fn f() -> Option<Box<dyn Fn() -> u8>> { None }
some::helper!(a, b);
#[cfg(test)]
mod tests;
";
    assert_eq!(
        shape(text),
        [
            "preamble",
            "mod a",
            "mod b",
            "use std::fmt",
            "use a::{B, C}",
            "use alloc",
            "macro_rules twice",
            "const ONE",
            "const TWO",
            "const thread_local",
            "type S",
            "type E",
            "type U",
            "type Tr",
            "type alias Alias",
            "impl S",
            "impl S",
            "fn f",
            "macro call some::helper",
            "test mod tests",
        ]
    );
    let found = items(text);
    let by_name = |name: &str, kind: Kind| found.iter().find(|i| i.name == name && i.kind == kind).unwrap();
    assert!(by_name("b", Kind::Mod).public);
    assert!(!by_name("E", Kind::Type).public, "pub(crate) is not a bare pub");
    assert_eq!(found.iter().filter(|i| i.kind == Kind::Impl && i.trait_impl).count(), 1);
    assert_eq!(by_name("f", Kind::Fn).line, 26);
}

#[test]
fn test_and_kani_modules_are_told_from_the_rest() {
    let text = "\
#[cfg(test)]
mod a;
#[cfg(all(kani, unix))]
mod b;
#[cfg(not(test))]
mod c;
#[cfg(any(test, feature = \"test-support\"))]
pub mod d;
#[cfg(feature = \"test\")]
mod e;
#[cfg(test)]
mod tests {
    fn x() {}
}
mod plain {}
";
    let found = items(text);
    let kinds: Vec<(Kind, bool)> = found.iter().map(|i| (i.kind, i.test)).collect();
    assert_eq!(
        kinds,
        [
            (Kind::TestMod, true),
            (Kind::TestMod, true),
            (Kind::Mod, false),
            (Kind::TestMod, true),
            (Kind::TestMod, true),
            (Kind::InlineMod, true),
            (Kind::InlineMod, false),
        ]
    );
}
