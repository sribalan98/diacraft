//! What the check leaves out as done on purpose is no wider than the rule that makes it.

use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, RawAttrs, RawElement};

use crate::io::check::{Class, Rewritten, Said};

/// A drawing that holds one style of the family `family` beside it.
fn holding(family: &str) -> Document {
    let element = RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: Vec::new() };
    let mut doc = Document::new_blank();
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from(family), name: Arc::from("Held"), element: Arc::new(element) });
    doc
}

#[test]
fn of_the_styles_a_file_lacks_after_a_splice_only_an_unnamed_paragraph_or_text_style_is_no_difference() {
    let after = Document::new_blank();
    let families = [
        ("unused:paragraph", 0),
        ("unused:text", 0),
        ("unused-styles:paragraph", 0),
        ("unused-styles:text", 0),
        ("unused:graphic", 1),
        ("common:paragraph", 1),
        ("repeat:paragraph", 1),
    ];
    for (family, told) in families {
        let before = holding(family);
        let budget = super::super::budget(&before, &after);
        let mut walk = super::super::Compare::new(&before, &after, false, budget).for_splice(Some(&after), &Rewritten::default(), &Said::default());
        assert_eq!(walk.run(), Ok(()), "{family}");
        assert_eq!(walk.tally.count(Class::StyleContent), told, "{family}");
    }
}
