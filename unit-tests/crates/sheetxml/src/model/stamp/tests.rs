use diacraft_container::xml::{XmlLimits, parse_with};

use super::*;
use crate::model::URN;

/// The body with the codec's own prefix (the walk reads the parts the codec writes).
fn ours_prefix(body: &str) -> String {
    body.replace("<d:", "<diacraft:").replace("</d:", "</diacraft:")
}

fn walk(body: &str, items: u64) -> Result<u64, CodecError> {
    let text = format!("<diacraft:page xmlns:diacraft=\"{URN}\">{}</diacraft:page>", ours_prefix(body));
    let tree = parse_with(text.as_bytes(), &XmlLimits { max_depth: 512, ..XmlLimits::default() }).unwrap();
    let mut budget = Budget::new(items, u64::MAX, u64::MAX);
    feed_tree(&mut Digest::new("t"), &tree, &mut budget)
}

#[test]
fn a_hostile_page_has_a_bounded_walk_a_name_is_given_when_its_unit_is_closed_and_a_same_stands_only_where_a_unit_does() {
    // The input: a section that holds a `same` for a name that a later unit gives, and a `same` for the section: no walk comes round to itself, at any
    // budget (the walk of the part is a tree of what was named before).
    let cycle = "<d:shape id=\"1\"><d:sheet><d:Section N=\"U\" def=\"5\"><d:same of=\"1\"/></d:Section></d:sheet></d:shape>\
                     <d:shape id=\"2\"><d:sheet def=\"1\"><d:same of=\"5\"/></d:sheet></d:shape>\
                     <d:shape id=\"3\"><d:sheet><d:same of=\"5\"/></d:sheet></d:shape>";
    let full = walk(cycle, u64::MAX).expect("a bounded walk");
    // Every budget below what the walk is refuses it, in words, and the walk at that budget is that many items and no more.
    assert_eq!(walk(cycle, full), Ok(full));
    assert!(matches!(walk(cycle, full - 1), Err(CodecError::Limit { what: "items in the drawing", .. })));
    // A unit that holds itself by name: the name is given when the unit is closed, so the `same` inside it names nothing and is an element like any other.
    let itself = "<d:shape id=\"1\"><d:sheet def=\"1\"><d:Section N=\"U\" def=\"2\"><d:same of=\"2\"/></d:Section></d:sheet></d:shape>\
                      <d:shape id=\"2\"><d:same of=\"1\"/></d:shape>";
    let (inside, once) = (
        walk(itself, u64::MAX).unwrap(),
        walk("<d:shape id=\"1\"><d:sheet def=\"1\"><d:Section N=\"U\" def=\"2\"><d:same of=\"2\"/></d:Section></d:sheet></d:shape>", u64::MAX)
            .unwrap(),
    );
    assert!(inside > once, "the `same` of the second shape is the whole sheet, walked again: {inside} against {once}");
    // A `same` stands where a unit does and for a unit of the kind the place holds, as the decoder reads one: not for a section where a sheet stands, not in a row.
    let kind = "<d:shape id=\"1\"><d:sheet><d:Section N=\"U\" def=\"1\"/></d:sheet></d:shape><d:shape id=\"2\"><d:same of=\"1\"/></d:shape>";
    let plain = "<d:shape id=\"1\"><d:sheet><d:Section N=\"U\" def=\"1\"/></d:sheet></d:shape><d:shape id=\"2\"/>";
    assert!(walk(kind, u64::MAX).unwrap() > walk(plain, u64::MAX).unwrap(), "an element like any other, one item and its attribute, is still walked");
    let in_a_row = "<d:shape id=\"1\"><d:sheet def=\"1\"/></d:shape><d:shape id=\"2\"><d:sheet><d:Section N=\"U\"><d:Row><d:same of=\"1\"/></d:Row></d:Section></d:sheet></d:shape>";
    let row_without = "<d:shape id=\"1\"><d:sheet def=\"1\"/></d:shape><d:shape id=\"2\"><d:sheet><d:Section N=\"U\"><d:Row><d:other of=\"1\"/></d:Row></d:Section></d:sheet></d:shape>";
    assert_eq!(walk(in_a_row, u64::MAX).unwrap(), walk(row_without, u64::MAX).unwrap(), "a `same` in a row is not a unit's place");
    // A unit's `fp` is no attribute of the content, as its `def` is not.
    let plain_unit = "<d:shape id=\"1\"><d:sheet><d:Cell N=\"A\"/></d:sheet></d:shape>";
    let named = "<d:shape id=\"1\"><d:sheet def=\"1\" fp=\"0123456789abcdef\"><d:Cell N=\"A\"/></d:sheet></d:shape>";
    let (a, b) = (walk(plain_unit, u64::MAX).unwrap(), walk(named, u64::MAX).unwrap());
    assert_eq!(a, b);
    // Only a unit that names itself drops them: an attribute that is called `fp` or `def` on a shape, on a sheet that gives no name, on a section that has an `fp` and no `def`, and a
    // `def` that no `fp` follows, are what they say, and are walked (one item for the element and one for each attribute).
    let items = |body: &str| walk(body, u64::MAX).unwrap();
    let base = items("<d:shape id=\"1\"/>");
    assert_eq!(items("<d:shape id=\"1\" fp=\"0123456789abcdef\"/>"), base + 1, "an attribute of a shape that is called `fp`");
    assert_eq!(items("<d:shape id=\"1\"><d:sheet fp=\"0123456789abcdef\"/></d:shape>"), base + 2, "a sheet that gives no name has its `fp`");
    assert_eq!(
        items("<d:shape id=\"1\"><d:sheet><d:Section N=\"U\" fp=\"0\"/></d:sheet></d:shape>"),
        base + 4,
        "a section that gives no name has its `fp`"
    );
    assert_eq!(
        items("<d:shape id=\"1\"><d:sheet def=\"1\"/></d:shape>"),
        base + 1,
        "a unit that names itself is walked as the element, and not its name"
    );
    assert_eq!(items("<d:shape id=\"1\"><d:sheet def=\"1\" fp=\"0\" other=\"x\"/></d:shape>"), base + 2, "and the attribute it has besides");
    let digest_of = |body: &str| {
        let text = format!("<diacraft:page xmlns:diacraft=\"{URN}\">{}</diacraft:page>", ours_prefix(body));
        let tree = parse_with(text.as_bytes(), &XmlLimits { max_depth: 512, ..XmlLimits::default() }).unwrap();
        let mut digest = Digest::new("t");
        feed_tree(&mut digest, &tree, &mut Budget::new(u64::MAX, u64::MAX, u64::MAX)).unwrap();
        digest.finish()
    };
    assert_eq!(digest_of(plain_unit), digest_of(named), "the same stamp with and without a name and a fingerprint");
}
