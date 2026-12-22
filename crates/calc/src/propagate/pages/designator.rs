//! How a formula names a page: `Pages[Site-2]` is the name `Site-2` (a page by its `NameU` or its `Name`), and `Pages[2]` the number 2 (a page by its `NameU`, which is the digits, `names.rs`).

use std::sync::Arc;

use diacraft_doc::Page;
use diacraft_formula::Index;

/// How a formula names a page: `Pages[Site-2]` is the name `Site-2` (a page by its `NameU` or its `Name`), and `Pages[2]` the number 2 (a page by its `NameU`, which is the digits,
/// `names.rs`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Designator {
    number: bool,
    text: Arc<str>,
}

impl Designator {
    pub(super) fn of(index: &Index) -> Designator {
        match index {
            Index::Name(name) => Designator { number: false, text: Arc::clone(name) },
            Index::Number(n) => Designator { number: true, text: Arc::from(n.to_string()) },
        }
    }

    /// The designators that can name `page`: its `NameU` and its `Name` as names, and its `NameU` as a number.
    pub(super) fn naming(page: &Page) -> Vec<Designator> {
        let mut out: Vec<Designator> = Vec::with_capacity(3);
        for (number, text) in [(false, page.name_u.as_ref()), (false, Some(&page.name)), (true, page.name_u.as_ref())] {
            if let Some(text) = text {
                let one = Designator { number, text: Arc::clone(text) };
                if !out.contains(&one) {
                    out.push(one);
                }
            }
        }
        out
    }
}
