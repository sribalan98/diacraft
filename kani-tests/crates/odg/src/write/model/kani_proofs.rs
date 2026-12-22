//! Kani harnesses of what the model writer charges kept markup: a list of nodes within a cap (`bounded`), one node (`node_total`) and a start tag (`head_total`);
//! and of the connector's type it writes back (`shapes_as_read::type_agrees`, whose own file is at its size limit).
//!
//! **Not proved here** (self-holding drops, a trap of `docs/proofs.md`): an element's `node_total`. The unit tests hold it.

/// The texts the harness of `bounded` draws a node from: no characters, one, and four. Each costs its length and at least a byte.
const TEXTS: [&str; 3] = ["", "a", "abcd"];

/// The text the names and values of `head_total`'s harness are cut from.
const LETTERS: &str = "abcdefgh";

/// `bounded` on two text nodes of any of [`TEXTS`] and **any** cap: the markup is within the cap exactly when the two nodes' costs (each its length, and at
/// least a byte) add up to no more than it, so a cap of 0 takes no list that has a node; and it does not panic or wrap at the largest cap.
#[kani::proof]
#[kani::unwind(4)]
fn kept_markup_is_within_the_cap_exactly_when_its_nodes_costs_are() {
    let (a, b): (usize, usize) = (kani::any(), kani::any());
    kani::assume(a < TEXTS.len() && b < TEXTS.len());
    let cap: usize = kani::any();
    let text = |i: usize| diacraft_doc::RawNode::Text(std::sync::Arc::from(TEXTS[i]));
    let nodes = [text(a), text(b)];
    let cost = |i: usize| TEXTS[i].len().max(1);
    let within = super::bounded(nodes.iter(), cap);
    assert!(within == (cost(a) + cost(b) <= cap));
    assert!(!super::bounded(nodes.iter().take(1), 0));
    kani::cover!(within & (cost(a) + cost(b) == cap), "markup that fills the cap");
    kani::cover!(!within & (cap > 0), "markup past the cap");
}

/// `node_total` (what a node of kept markup is charged before it is copied, from what is left) for a text node of any of [`TEXTS`] and **any** cap: its cost (its
/// length, and at least a byte) when that is within the cap, and none when it is past it; and the same answer as `bounded` gives of the node alone, so a caller that takes several
/// nodes from one budget and the check of a list agree.
#[kani::proof]
#[kani::unwind(4)]
fn a_text_of_kept_markup_is_charged_its_cost_exactly_when_the_cap_holds_it() {
    use super::{bounded, node_total};
    let a: usize = kani::any();
    kani::assume(a < TEXTS.len());
    let cap: usize = kani::any();
    let alone = diacraft_doc::RawNode::Text(std::sync::Arc::from(TEXTS[a]));
    let cost = TEXTS[a].len().max(1);
    let got = node_total(&alone, cap);
    assert!(got == (cost <= cap).then_some(cost));
    assert!(got.is_some() == bounded(std::iter::once(&alone), cap));
    kani::cover!(got == Some(cap), "a text that fills the cap");
    kani::cover!(got.is_none() & (cap > 0), "a text past the cap");
    std::mem::forget(alone);
}

/// `head_total` (the charge of a page's or a master page's start tag, made of pieces the model holds apart) for a name and two attributes of any lengths up to 8 and
/// **any** cap: the name twice and 5, and each attribute's name, value and 4, when that is within the cap, and none past it (the sum is past the cap as soon as a part of it is).
#[kani::proof]
#[kani::unwind(7)]
fn a_start_tag_is_charged_its_name_twice_and_its_attributes_exactly_when_the_cap_holds_them() {
    use super::head_total;
    let lens: [usize; 5] = kani::any();
    kani::assume(lens.iter().all(|n| *n <= LETTERS.len()));
    let cut = |n: usize| LETTERS.get(..n).unwrap_or("");
    let cap: usize = kani::any();
    let attrs = [(cut(lens[1]), cut(lens[2])), (cut(lens[3]), cut(lens[4]))];
    let got = head_total(cut(lens[0]), attrs.iter().copied(), cap);
    let whole = 2 * lens[0] + 5 + lens[1] + lens[2] + 4 + lens[3] + lens[4] + 4;
    assert!(got == (whole <= cap).then_some(whole));
    kani::cover!(got == Some(cap), "a tag that fills the cap");
}

/// `type_agrees` (whether a connector's `draw:type` as read is written back) for **every** two route cells, each a number or none, beside each type the reader tells
/// apart (none, `standard`, `line`, `lines`, `curve`, and one the standard does not define): it agrees exactly when the cells are the reader's for that type (`read::connectors::route_cells`:
/// 1 and 1 for none, `standard` and an unknown type, 2 and 1 for `line` and `lines`, 1 and 2 for `curve`), or when the file wrote no type and the cells say nothing. A cell that is no
/// number never agrees.
#[kani::proof]
#[kani::unwind(10)]
fn a_connectors_type_is_written_back_exactly_when_its_cells_are_what_the_reader_reads_from_it() {
    use super::shapes_as_read::type_agrees;
    let (style, ext): (Option<f64>, Option<f64>) = (kani::any(), kani::any());
    let reads = |want: (f64, f64)| style == Some(want.0) && ext == Some(want.1);
    assert!(type_agrees(None, (style, ext)) == (reads((1.0, 1.0)) || (style.is_none() && ext.is_none())));
    assert!(type_agrees(Some("standard"), (style, ext)) == reads((1.0, 1.0)));
    assert!(type_agrees(Some("line"), (style, ext)) == reads((2.0, 1.0)));
    assert!(type_agrees(Some("lines"), (style, ext)) == reads((2.0, 1.0)));
    assert!(type_agrees(Some("curve"), (style, ext)) == reads((1.0, 2.0)));
    assert!(type_agrees(Some("polyline"), (style, ext)) == reads((1.0, 1.0)));
    if style.is_some_and(f64::is_nan) {
        assert!(!type_agrees(Some("curve"), (style, ext)) && !type_agrees(None, (style, ext)));
    }
    kani::cover!(type_agrees(Some("curve"), (style, ext)), "a curve");
}
