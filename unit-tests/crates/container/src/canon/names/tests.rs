use super::super::Definition;
use super::*;
use crate::canon::Name;
use crate::limits::XmlLimits;
use crate::xml;

pub(super) const S: &str = "urn:s";
const NAME: Name = Name { ns: S, local: "name" };
const DEF: Name = Name { ns: S, local: "def" };
const TAKES: &[Takes] = &[Takes { element: DEF, family: "" }];

pub(super) const RULE: FreeNames = FreeNames {
    container: Name { ns: S, local: "autos" },
    definitions: &[Definition { element: DEF, family: None }],
    name: NAME,
    references: &[],
    definition_references: &[Reference { attr: Name { ns: S, local: "ref" }, on: None, takes: TAKES, list: false }],
    scopes: &[],
};
pub(super) const RULES: Rules = Rules { free_names: &[RULE], ..Rules::NONE };

fn parse(inner: &str) -> El {
    xml::parse_with(format!("<s:doc xmlns:s=\"{S}\"><s:autos>{inner}</s:autos></s:doc>").as_bytes(), &XmlLimits::default()).unwrap()
}

pub(super) fn doc(names: &[&str], body: &str) -> El {
    parse(&names.iter().map(|n| format!("<s:def s:name=\"{n}\"><s:p v=\"{body}\"/></s:def>")).collect::<String>())
}

#[test]
fn a_marker_is_the_character_no_document_holds_and_the_number() {
    assert_eq!(marker(0), "\u{4}0");
    assert_eq!(marker(12), "\u{4}12");
    assert!(xml::parse_with("<a v=\"\u{4}\"/>".as_bytes(), &XmlLimits::default()).is_err(), "a document cannot say the marker itself");
}

fn def_naming(refs: Vec<usize>) -> Def<'static> {
    Def { at: 0, key: ("", "", "", ""), refs, state: 0, height: 0, bad: false }
}

#[test]
fn definitions_are_put_in_order_after_what_they_name_and_a_circle_or_a_long_chain_is_bad() {
    // 0 names 1, which names 2; 3 names 1 too: the order has each after what it names.
    let mut defs = vec![def_naming(vec![1]), def_naming(vec![2]), def_naming(vec![]), def_naming(vec![1])];
    let (order, _) = put_in_order(&mut defs);
    let place = |d: usize| order.iter().position(|&o| o == d);
    assert!(defs.iter().all(|d| !d.bad));
    assert!(place(2) < place(1) && place(1) < place(0) && place(1) < place(3));
    // A circle of two, one that names it, one that is named by it, and a self reference: the first three are bad, and the last is good.
    let mut defs = vec![def_naming(vec![1]), def_naming(vec![0, 3]), def_naming(vec![0]), def_naming(vec![]), def_naming(vec![4])];
    let (order, _) = put_in_order(&mut defs);
    assert_eq!(defs.iter().map(|d| d.bad).collect::<Vec<_>>(), [true, true, true, false, true]);
    assert_eq!(order, [3]);
    // The answer does not depend on the order the definitions stand in.
    let mut reversed = vec![def_naming(vec![]), def_naming(vec![2, 0]), def_naming(vec![3]), def_naming(vec![1])];
    let (_, _) = put_in_order(&mut reversed);
    assert_eq!(reversed.iter().map(|d| d.bad).collect::<Vec<_>>(), [false, true, true, true], "a circle of 1, 2, 3 and the one it does not name");
    // A chain of MAX_CHAIN + 1 names is the longest that is good, and the next is bad, whichever end the walk starts at.
    for n in [MAX_CHAIN + 1, MAX_CHAIN + 2] {
        let chain = |reversed: bool| {
            let mut defs: Vec<Def<'static>> = (0..n).map(|i| def_naming(if i + 1 < n { vec![i + 1] } else { vec![] })).collect();
            if reversed {
                defs = (0..n).map(|i| def_naming(if i > 0 { vec![i - 1] } else { vec![] })).collect();
            }
            put_in_order(&mut defs);
            defs.iter().map(|d| d.bad).collect::<Vec<_>>()
        };
        let (forward, backward) = (chain(false), chain(true));
        assert_eq!(forward.iter().filter(|b| **b).count(), n.saturating_sub(MAX_CHAIN + 1), "{n} names in a chain");
        assert_eq!(backward.iter().filter(|b| **b).count(), n.saturating_sub(MAX_CHAIN + 1));
    }
}
