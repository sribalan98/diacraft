use super::*;
use diacraft_sheetxml::model::cost::chunk;

fn string(text: &str, capacity: usize) -> String {
    let mut s = String::with_capacity(capacity);
    s.push_str(text);
    s
}

#[test]
fn the_bytes_of_a_tree_are_its_nodes_and_every_allocation_behind_them_at_the_capacity_each_has() {
    let c = |n: usize| chunk(n) as u64;
    // A bare element: the node, and the name's allocation.
    let bare = El { name: "a".into(), attrs: vec![], children: vec![] };
    assert_eq!(tree_bytes(&bare), std::mem::size_of::<El>() as u64 + c(1));
    // An element with no name has no allocation for it.
    let nameless = El { name: String::new(), attrs: vec![], children: vec![] };
    assert_eq!(tree_bytes(&nameless), std::mem::size_of::<El>() as u64);
    // One attribute in a list with room for four (as the parser makes it), a name of 40 bytes of capacity, and a value of 3.
    let mut attrs: Vec<(String, String)> = Vec::with_capacity(4);
    attrs.push((string("k", 40), string("vvv", 3)));
    let root = El { name: string("root", 4), attrs, children: Vec::with_capacity(0) };
    let expected = std::mem::size_of::<El>() as u64 + c(4) + c(4 * std::mem::size_of::<(String, String)>()) + c(40) + c(3);
    assert_eq!(tree_bytes(&root), expected);
    // Children: the list holds the room it has (here for eight), and a text, a comment, an instruction and an element in it are each allocations.
    let mut children: Vec<Node> = Vec::with_capacity(8);
    children.push(Node::Text(string("t", 1)));
    children.push(Node::CData(string("cd", 2)));
    children.push(Node::Comment(string("c", 30)));
    children.push(Node::Pi { target: string("x", 1), data: string("y", 1) });
    children.push(Node::El(El { name: "b".into(), attrs: vec![], children: vec![] }));
    let root = El { name: "r".into(), attrs: vec![], children };
    // The root's node and name, the list of eight nodes, the allocations of the text, the CDATA, the comment and the two strings of the instruction, and the name of
    // the element among them (its node is a slot of the list).
    let expected = std::mem::size_of::<El>() as u64 + c(1) + c(8 * std::mem::size_of::<Node>()) + c(1) + c(2) + c(30) + c(1) + c(1) + c(1);
    assert_eq!(tree_bytes(&root), expected);
}

/// The structure of `doc`'s tree beyond the characters in it, for each item: what [`tree_bytes`] says less twice the text the parse reads (the strings may have grown by
/// doubling), over the items the container counts. [`TREE_ITEM_BYTES`] is what no document makes more than.
fn dearest_item(doc: &[u8]) -> (u64, u64, u64) {
    let root = diacraft_opc::xml::parse(doc).unwrap();
    let mut metrics = XmlMetrics::default();
    let bytes = metrics.note(&root);
    let text = diacraft_opc::xml::parse_size(doc).text_bytes;
    let structure = bytes.saturating_sub(2 * text);
    (structure, metrics.items as u64, structure.div_ceil(metrics.items as u64))
}

fn many(piece: &str, n: usize) -> String {
    piece.repeat(n)
}

#[test]
fn no_tree_costs_more_for_an_item_than_the_price_a_parse_is_bounded_by() {
    let chain = |n: usize, open: &str, close: &str, bottom: &str| format!("{}{bottom}{}", open.repeat(n), close.repeat(n));
    let docs: Vec<(&str, String)> = vec![
        // An element that has one child holds the room of four: a chain of them, 190 deep, many times in a root (the dearest tree of elements).
        ("chains of 190 elements", format!("<r>{}</r>", many(&chain(190, "<a>", "</a>", ""), 300))),
        ("chains of 195 elements", format!("<r>{}</r>", many(&chain(195, "<a>", "</a>", ""), 300))),
        ("one chain of 195 elements", format!("<r>{}</r>", chain(195, "<a>", "</a>", ""))),
        ("chains that end in a text", format!("<r>{}</r>", many(&chain(190, "<a>", "</a>", "x"), 300))),
        ("chains that end in a comment", format!("<r>{}</r>", many(&chain(190, "<a>", "</a>", "<!--c-->"), 300))),
        ("chains that end in an instruction", format!("<r>{}</r>", many(&chain(190, "<a>", "</a>", "<?p d?>"), 300))),
        ("chains that end in a CDATA section", format!("<r>{}</r>", many(&chain(190, "<a>", "</a>", "<![CDATA[x]]>"), 300))),
        ("chains of elements of one attribute each", format!("<r>{}</r>", many(&chain(190, "<a k=\"v\">", "</a>", ""), 300))),
        ("chains of elements of two attributes each", format!("<r>{}</r>", many(&chain(190, "<a k=\"v\" l=\"w\">", "</a>", ""), 300))),
        ("elements that hold one instruction", format!("<r>{}</r>", many("<a><?p d?></a>", 20_000))),
        ("elements that hold one text", format!("<r>{}</r>", many("<a>x</a>", 20_000))),
        ("elements that hold one comment", format!("<r>{}</r>", many("<a><!--c--></a>", 20_000))),
        ("empty elements", format!("<r>{}</r>", many("<z/>", 50_000))),
        ("empty elements of one attribute", format!("<r>{}</r>", many("<z k=\"v\"/>", 50_000))),
        ("empty elements of five attributes", format!("<r>{}</r>", many("<z a=\"1\" b=\"2\" c=\"3\" d=\"4\" e=\"5\"/>", 20_000))),
        (
            "empty elements of nine attributes",
            format!("<r>{}</r>", many("<z a=\"1\" b=\"2\" c=\"3\" d=\"4\" e=\"5\" f=\"6\" g=\"7\" h=\"8\" i=\"9\"/>", 10_000)),
        ),
        ("one element of 20,000 attributes", format!("<r {}/>", (0..20_000).map(|i| format!("k{i}=\"v\"")).collect::<Vec<_>>().join(" "))),
        ("a text that is many pieces and references", format!("<r>{}</r>", many("ab&amp;", 50_000))),
        ("texts between elements", format!("<r>{}</r>", many("t<z/>", 30_000))),
        ("two elements, then three, then five", format!("<r>{}</r>", many("<a><b/><c/></a><d><e/><f/><g/></d>", 5_000))),
        ("a root of four children, each of two", format!("<r>{}</r>", many("<a><b/><b/></a>", 4))),
        ("a lone root", "<r/>".to_owned()),
    ];
    let mut dearest = 0;
    for (name, doc) in &docs {
        let (structure, items, per_item) = dearest_item(doc.as_bytes());
        eprintln!("[tree] {name}: {items} items, {structure} bytes beyond the text, {per_item} an item");
        assert!(per_item <= crate::cost::TREE_ITEM_BYTES, "{name}: {per_item} bytes an item, the bound is {}", crate::cost::TREE_ITEM_BYTES);
        dearest = dearest.max(per_item);
    }
    // The price is the dearest a tree can be: it was not far over the dearest here (322, the chains: 335 with the text counted once) when the container's lists grew by
    // doubling. They grow by an eighth now (`diacraft_container::xml`: an element's list of children is made tight), so a tree costs about a third of it
    // (110 an item at the dearest here) and the price is an upper bound with room: a bound that is over by that is retuned by the pool's own arithmetic, not by this test.
    assert!(
        dearest > 0 && dearest <= crate::cost::TREE_ITEM_BYTES,
        "the dearest tree here is {dearest} bytes an item, the bound is {}",
        crate::cost::TREE_ITEM_BYTES
    );
}
