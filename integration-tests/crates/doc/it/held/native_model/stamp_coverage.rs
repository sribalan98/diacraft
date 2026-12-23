//! The attributes, the text and nodes and the slot are covered by a cell's stamp as `cell_same` covers them.

use std::sync::Arc;

use diacraft_doc::package::Kept;
use diacraft_doc::stamp::stamp_cells;
use diacraft_doc::{Cell, CellExtra, Passthrough, RawAttrs, RawElement, RawNode};

use super::{kept_attr, sheet_with, text};

/// Checks a cell's stamp changes for its attributes, the text and nodes it keeps, and its slot: native data, ODF data and VSDX elements
/// are three things, and an empty slot is none.
pub(super) fn stamp_covers(base: &Cell, n: usize) {
    let stamp = |cell: &Cell| stamp_cells(&sheet_with(&[("A", cell.clone())]), &["A"]);
    let before = stamp(base);
    let edited = |edit: &dyn Fn(&mut Cell)| {
        let mut cell = base.clone();
        edit(&mut cell);
        stamp(&cell)
    };
    let node = |after: u32, node: RawNode| {
        let mut kept = Passthrough::new();
        kept.push(after, node);
        Arc::new(CellExtra { passthrough: kept, ..CellExtra::default() })
    };
    assert_ne!(before, edited(&|c| c.raw = RawAttrs::from_pairs([("k", "v")])), "an attribute, cell {n}");
    assert_ne!(
        edited(&|c| c.raw = RawAttrs::from_pairs([("k", "v")])),
        edited(&|c| c.raw = RawAttrs::from_pairs([("k", "w")])),
        "its value, cell {n}"
    );
    assert_ne!(
        edited(&|c| c.raw = RawAttrs::from_pairs([("k", "v")])),
        edited(&|c| c.raw = RawAttrs::from_pairs([("j", "v")])),
        "its name, cell {n}"
    );
    assert_ne!(
        edited(&|c| c.raw = RawAttrs::from_pairs([("a", "b"), ("c", "d")])),
        edited(&|c| c.raw = RawAttrs::from_pairs([("c", "d"), ("a", "b")])),
        "their order, cell {n}"
    );
    assert_ne!(
        before,
        edited(&|c| c.extra = Some(Arc::new(CellExtra::default()))),
        "an empty `extra` is not none, as the derived equality says, cell {n}"
    );
    assert_ne!(before, edited(&|c| c.extra = Some(Arc::new(CellExtra { text: Some(text("t")), ..CellExtra::default() }))), "text inside, cell {n}");
    assert_ne!(
        edited(&|c| c.extra = Some(Arc::new(CellExtra { text: Some(text("t")), ..CellExtra::default() }))),
        edited(&|c| c.extra = Some(Arc::new(CellExtra { text: Some(text("u")), ..CellExtra::default() }))),
        "another text, cell {n}"
    );
    let comment = |t: &str| RawNode::Comment(text(t));
    assert_ne!(before, edited(&|c| c.extra = Some(node(0, comment("c")))), "a node, cell {n}");
    assert_ne!(edited(&|c| c.extra = Some(node(0, comment("c")))), edited(&|c| c.extra = Some(node(1, comment("c")))), "its place, cell {n}");
    assert_ne!(edited(&|c| c.extra = Some(node(0, comment("c")))), edited(&|c| c.extra = Some(node(0, comment("d")))), "its text, cell {n}");
    assert_ne!(
        edited(&|c| c.extra = Some(node(0, comment("c")))),
        edited(&|c| c.extra = Some(node(0, RawNode::Text(text("c"))))),
        "its kind, cell {n}"
    );
    let element = |children: Vec<RawNode>| RawNode::Element(RawElement { name: text("e"), attrs: RawAttrs::new(), children });
    assert_ne!(
        edited(&|c| c.extra = Some(node(0, element(vec![])))),
        edited(&|c| c.extra = Some(node(0, element(vec![comment("c")])))),
        "a child, cell {n}"
    );
    let with_ext = |edit: &dyn Fn(&mut diacraft_doc::ExtData<Kept>)| {
        let mut extra = CellExtra::default();
        edit(extra.ext.make_mut());
        Some(Arc::new(extra))
    };
    assert_ne!(
        edited(&|c| c.extra = with_ext(&|d| d.native = kept_attr("a", "1"))),
        edited(&|c| c.extra = with_ext(&|d| d.odf = kept_attr("a", "1"))),
        "native or ODF, cell {n}"
    );
    assert_ne!(
        edited(&|c| c.extra = with_ext(&|d| d.native = kept_attr("a", "1"))),
        edited(&|c| c.extra = with_ext(&|d| d.vsdx.0.push((text("a"), kept_attr("a", "1"))))),
        "native or VSDX, cell {n}"
    );
    assert_ne!(before, edited(&|c| c.extra = with_ext(&|d| d.native = kept_attr("a", "1"))), "extension data, cell {n}");
    assert_eq!(
        edited(&|c| c.extra = Some(Arc::new(CellExtra::default()))),
        edited(&|c| c.extra = with_ext(&|_| {})),
        "an empty slot is an absent one, as the equality says, cell {n}"
    );
}
