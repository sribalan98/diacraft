use super::*;
use crate::write::trees::build::element;

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[test]
fn the_declaration_goes_with_the_line_end_after_it() {
    assert_eq!(without_declaration(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n"), b"");
    assert_eq!(without_declaration(b"<?xml version='1.0'?>\n"), b"");
    assert_eq!(without_declaration(b"<?xml version=\"1.0\"?>\r"), b"");
    assert_eq!(without_declaration(b"<?xml version=\"1.0\"?>"), b"");
    assert_eq!(without_declaration(b"<?xml\tversion=\"1.0\"?>\r\n\r\n"), b"\r\n", "one line end goes, and no more");
}

#[test]
fn what_else_stands_before_the_root_stays() {
    assert_eq!(without_declaration(b"<?xml version=\"1.0\"?>\r\n<!-- mine -->"), b"<!-- mine -->");
    assert_eq!(without_declaration(b"<?xml version=\"1.0\"?><!--a--><?target data?>"), b"<!--a--><?target data?>");
    let with_mark = [BOM, b"<?xml version=\"1.0\"?>\r\n<!-- mine -->"].concat();
    assert_eq!(without_declaration(&with_mark), [BOM, b"<!-- mine -->"].concat(), "the byte order mark is the file's own");
    assert_eq!(without_declaration(BOM), BOM);
}

#[test]
fn a_prolog_with_no_declaration_is_as_it_was() {
    let none: [&[u8]; 7] =
        [b"", b"\r\n", b"<!-- c -->", b"<?xml-stylesheet href=\"a.xsl\"?>", b"<?xmlfoo bar?>", b"<?target ?>\r\n<?xml version=\"1.0\"?>", BOM];
    for prolog in none {
        assert_eq!(without_declaration(prolog), prolog, "{}", String::from_utf8_lossy(prolog));
    }
}

#[test]
fn a_declaration_that_never_closes_is_left_as_it_is() {
    // A part like this does not parse, so none is patched; the helper does not cut what it cannot find the end of.
    let open: [&[u8]; 4] = [b"<?xml version=\"1.0\"", b"<?xml ", b"<?xml", b"<?xml version=\"1.0\"?"];
    for prolog in open {
        assert_eq!(without_declaration(prolog), prolog, "{}", String::from_utf8_lossy(prolog));
    }
}

#[test]
fn the_span_is_the_declaration_and_the_line_end_after_it() {
    // `<?xml version="1.0"?>` is 21 bytes.
    assert_eq!(declaration_span(b"<?xml version=\"1.0\"?>\r\n<a/>"), Some(0..23));
    assert_eq!(declaration_span(b"<?xml version=\"1.0\"?>\n<a/>"), Some(0..22));
    assert_eq!(declaration_span(b"<?xml version=\"1.0\"?><a/>"), Some(0..21));
    assert_eq!(declaration_span(&[BOM, b"<?xml version=\"1.0\"?>\r\n<a/>"].concat()), Some(3..26));
    for none in [&b"<a/>"[..], b"", b"<?xml", b"<?xml version=\"1.0\"", b"<?xml-stylesheet a?><a/>", b"\r\n<?xml version=\"1.0\"?><a/>", BOM] {
        assert_eq!(declaration_span(none), None, "{}", String::from_utf8_lossy(none));
    }
}

#[test]
fn the_span_lies_in_the_bytes_and_cutting_it_leaves_the_rest() {
    // Every prefix of a part, so that each place the declaration or the line end after it can end is met.
    let whole = [BOM, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<a/>"].concat();
    for end in 0..=whole.len() {
        let bytes = &whole[..end];
        match declaration_span(bytes) {
            Some(span) => {
                assert!(span.start <= span.end && span.end <= bytes.len(), "{end}: {span:?}");
                assert_eq!(without_declaration(bytes), [&bytes[..span.start], &bytes[span.end..]].concat(), "{end}");
            }
            None => assert_eq!(without_declaration(bytes), bytes, "{end}"),
        }
    }
}

#[test]
fn it_never_makes_a_prolog_longer_and_is_the_same_again() {
    // Every prefix of a prolog, so that each cut point of the declaration and of the line end after it is met.
    let whole = [BOM, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<!-- c -->\r\n"].concat();
    for end in 0..=whole.len() {
        let prolog = &whole[..end];
        let once = without_declaration(prolog);
        assert!(once.len() <= prolog.len());
        assert_eq!(without_declaration(&once), once, "{end}");
    }
}

#[test]
fn a_tree_made_bare_or_with_its_declaration_dropped_is_written_with_none() {
    let root = || element("SolutionXML", vec![("Name".to_owned(), "DiaCraft".to_owned())], Vec::new());
    let standard = Tree::new(root()).bytes("p").unwrap();
    assert!(standard.starts_with(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n"));
    assert_eq!(Tree::bare(root()).bytes("p").unwrap(), b"<SolutionXML Name=\"DiaCraft\"/>");
    // Parsed with a declaration, or with none: dropping it writes none either way.
    for text in ["<?xml version=\"1.0\"?>\r\n<SolutionXML Name=\"DiaCraft\"/>", "<SolutionXML Name=\"DiaCraft\"/>"] {
        let mut tree = Tree::parse("p", text.as_bytes()).unwrap();
        tree.drop_declaration();
        assert_eq!(tree.bytes("p").unwrap(), b"<SolutionXML Name=\"DiaCraft\"/>", "{text}");
    }
    // What follows the root stays too.
    let mut tree = Tree::parse("p", b"<?xml version=\"1.0\"?>\n<SolutionXML Name=\"DiaCraft\"/>\n<!-- after -->").unwrap();
    tree.drop_declaration();
    assert_eq!(tree.bytes("p").unwrap(), b"<SolutionXML Name=\"DiaCraft\"/>\n<!-- after -->");
}
