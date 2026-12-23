use super::*;
use crate::limits::Limits;

/// The scope a tag nested in elements declaring `svg`, `draw` and `other` sees.
fn scoped() -> (Scopes, u32) {
    Scopes::with_scope(&[("svg", Ns::Svg), ("draw", Ns::Draw), ("other", Ns::Other)], Some("draw"), Some("svg"))
}

fn edit<'a>(tag: &'a [u8], scope: u32, work: &mut WriteWork) -> TagEdit<'a> {
    match TagEdit::new(tag, (0, tag.len()), scope, work) {
        Ok(edit) => edit,
        Err(e) => panic!("the tag did not read: {e}"),
    }
}

/// The attributes of a namespace are listed in the order written, and a declaration and an attribute with no prefix are none of them and cost no step: a
/// step is the look of one prefix.
#[test]
fn the_attributes_of_a_namespace_are_listed_and_a_declaration_costs_no_step() {
    let (mut scopes, scope) = scoped();
    let mut work = WriteWork::default();
    let tag = br#"<d:e xmlns:foo="urn:f" xmlns="urn:g" svg:x="1" x="2" draw:y="3" other:z="4" svg:w="5"/>"#;
    let tag = edit(tag, scope, &mut work);
    let before = work.scope_steps;
    assert_eq!(tag.in_namespace(&mut scopes, Ns::Svg, &mut work), vec![(2, "x".to_owned()), (6, "w".to_owned())]);
    assert_eq!(
        work.scope_steps - before,
        4,
        "a step for each of the four attributes with a prefix, none for the two declarations and the one with none"
    );
}

#[test]
fn an_attribute_is_found_by_its_namespace_and_never_by_its_prefix_or_by_a_declaration() {
    let (mut scopes, scope) = scoped();
    let mut work = WriteWork::default();
    let tag = br#"<d:e xmlns:foo="urn:f" foo="9" other:x="3" svg:x="1" draw:x="2" x="4" svg:y="5"/>"#;
    let tag = edit(tag, scope, &mut work);
    let mut find = |ns, local: &str| tag.find(&mut scopes, ns, local, &mut work);
    assert_eq!(find(Ns::Svg, "x"), Some(3));
    assert_eq!(find(Ns::Draw, "x"), Some(4));
    assert_eq!(find(Ns::None, "x"), Some(5));
    assert_eq!(find(Ns::Svg, "y"), Some(6));
    assert_eq!(find(Ns::Svg, "z"), None);
    assert_eq!(find(Ns::Draw, "y"), None);
    // A declaration is no attribute: `xmlns:foo` names the prefix `foo` and is not the attribute `foo`.
    assert_eq!(find(Ns::None, "foo"), Some(1));
    assert_eq!(find(Ns::None, "xmlns"), None);
    assert_eq!(find(Ns::None, "xmlns:foo"), None);
    // An attribute with no prefix is in no namespace, and is not found as one of the SVG's even when it comes first.
    let (mut scopes, scope) = scoped();
    let tag = br#"<d:e x="4" svg:x="1"/>"#;
    let tag = edit(tag, scope, &mut work);
    assert_eq!(tag.find(&mut scopes, Ns::Svg, "x", &mut work), Some(1));
    assert_eq!(tag.find(&mut scopes, Ns::None, "x", &mut work), Some(0));
    assert_eq!(tag.find(&mut scopes, Ns::None, "svg", &mut work), None);
}

/// The value of an attribute as the reader reads it (XML 1.0 section 3.3.3): each literal tab, line feed and carriage return a space (a `CR LF` one), the references
/// resolved after, so `&#9;` stays a tab; `text` keeps a literal tab a tab, which is not the name the reader gives.
#[test]
fn an_attribute_is_read_as_the_reader_reads_it_white_space_made_spaces_and_references_kept() {
    let mut work = WriteWork::default();
    let (_, scope) = scoped();
    let tag = b"<d:e a=\"x\ty\" b=\"x\nz\" c=\"x\r\nz\" d=\"x\rz\" e=\"x&#9;y&#10;z&#13;w\" f=\"a&amp;b&lt;&#x41;\" g=\"\" h=\"\t\t\"/>";
    let tag = edit(tag, scope, &mut work);
    let read: Vec<String> = (0..8).map(|at| tag.read_text(at)).collect();
    assert_eq!(read, ["x y", "x z", "x z", "x z", "x\ty\nz\rw", "a&b<A", "", "  "]);
    // `text` is the text of the bytes: a literal tab stays one.
    assert_eq!(tag.text(0), "x\ty");
    assert_eq!(tag.read_text(99), "", "an attribute the tag does not have");
}

#[test]
fn an_attribute_the_tag_already_has_is_never_added_again() {
    let (mut scopes, scope) = scoped();
    let mut work = WriteWork::default();
    let bytes = br#"<d:e svg:x="oops" draw:transform="t"/>"#;
    let mut tag = edit(bytes, scope, &mut work);
    let mut splicer = Splicer::new(bytes);
    for (ns, local) in [(Ns::Svg, "x"), (Ns::Draw, "transform")] {
        assert!(matches!(tag.add(&mut splicer, &mut scopes, &mut work, ns, local, "1cm"), Err(WriteError::Mismatch(_))), "{local}");
    }
    assert!(tag.add(&mut splicer, &mut scopes, &mut work, Ns::Svg, "y", "1cm").is_ok(), "an attribute it lacks is added");
}

/// What the splice of `bytes` makes after the edits `edits` (each a `TagEdit` of its own on the one start tag, as `Editor::tag` makes one for each edit of a shape): the tag, as text.
fn spliced(bytes: &[u8], scope: u32, scopes: &mut Scopes, edits: &[&[(Ns, &str)]]) -> String {
    let mut work = WriteWork::default();
    let mut splicer = Splicer::new(bytes);
    for names in edits {
        let mut tag = edit(bytes, scope, &mut work);
        for (ns, local) in *names {
            tag.add(&mut splicer, scopes, &mut work, *ns, local, "1").unwrap_or_else(|e| panic!("{local}: {e}"));
        }
    }
    String::from_utf8(splicer.apply(&mut work, &Limits::default()).unwrap()).unwrap()
}

/// A name the writer adds in an ODF namespace that the place binds under no prefix is written under a prefix of its own, declared on the tag; **the tag
/// is edited by one `TagEdit` for each edit made to it** (a connector's ends, then its path), and each declared the prefix again, so the tag held `xmlns:svg1` twice (not XML).
/// The declaration is made once for a tag, whichever of the six namespaces it is for and however many edits add names to the tag.
#[test]
fn a_prefix_declared_on_a_tag_for_a_namespace_the_place_does_not_bind_is_declared_once_however_many_edits_add_names() {
    let bytes = br#"<d:e a="1"/>"#;
    let cases: [(Ns, &str, &str, &str); 5] = [
        (Ns::Svg, "x", "y", "svg1"),
        (Ns::Draw, "transform", "z-index", "draw1"),
        (Ns::Fo, "color", "font-size", "fo1"),
        (Ns::Style, "display-name", "font-name", "style1"),
        (Ns::Diacraft, "id", "name", crate::ext::names::PREFIX),
    ];
    for (ns, first, second, prefix) in cases {
        let (mut scopes, scope) = Scopes::with_scope(&[], None, None);
        let after = spliced(bytes, scope, &mut scopes, &[&[(ns, first)], &[(ns, second)]]);
        assert_eq!(after.matches(&format!("xmlns:{prefix}=")).count(), 1, "{ns:?}: {after}");
        for local in [first, second] {
            assert_eq!(after.matches(&format!(" {prefix}:{local}=\"1\"")).count(), 1, "{ns:?} {local}: {after}");
        }
        let tag = after.replace("/>", "></d:e>");
        assert!(diacraft_container::xml::parse(tag.as_bytes()).is_ok(), "{ns:?}: {after}");
    }
    // Three edits, the names of two namespaces among them: one declaration for each prefix, and each name once.
    let (mut scopes, scope) = Scopes::with_scope(&[], None, None);
    let edits: [&[(Ns, &str)]; 3] =
        [&[(Ns::Svg, "x1"), (Ns::Draw, "transform")], &[(Ns::Svg, "d"), (Ns::Svg, "viewBox")], &[(Ns::Draw, "z-index"), (Ns::Svg, "y1")]];
    let after = spliced(bytes, scope, &mut scopes, &edits);
    for prefix in ["svg1", "draw1"] {
        assert_eq!(after.matches(&format!("xmlns:{prefix}=")).count(), 1, "{after}");
    }
    for name in ["svg1:x1", "svg1:y1", "svg1:d", "svg1:viewBox", "draw1:transform", "draw1:z-index"] {
        assert_eq!(after.matches(&format!(" {name}=")).count(), 1, "{name}: {after}");
    }
    let tag = after.replace("/>", "></d:e>");
    assert!(diacraft_container::xml::parse(tag.as_bytes()).is_ok(), "{after}");
}

#[test]
fn only_an_attribute_the_table_owns_is_replaced_or_taken_out() {
    let (_, scope) = scoped();
    let mut work = WriteWork::default();
    let bytes = br#"<d:e draw:name="n" svg:x="1" draw:transform="t" svg:width="2" xlink:href="h" draw:style-name="s"/>"#;
    let tag = edit(bytes, scope, &mut work);
    // `draw:name` is a page's (a page renamed); `xlink:href` is the file's own.
    for (at, owned) in [(0, true), (1, true), (2, true), (3, true), (4, false), (5, true)] {
        let mut splicer = Splicer::new(bytes);
        assert_eq!(tag.set(&mut splicer, at, "9").is_ok(), owned, "set {at}");
        assert_eq!(tag.remove(&mut splicer, at).is_ok(), owned, "remove {at}");
    }
    let mut splicer = Splicer::new(bytes);
    assert!(matches!(tag.set(&mut splicer, 99, "9"), Err(WriteError::Mismatch(_))), "an attribute the tag does not have");
    assert!(matches!(tag.remove(&mut splicer, 99), Err(WriteError::Mismatch(_))));
}

/// The rest of the tag is as the file writes it, whatever a value holds; the attributes may be named in any order, and none at all is the tag.
#[test]
fn a_tag_without_some_of_its_attributes_keeps_the_rest_as_the_file_writes_it() {
    let (_, scope) = scoped();
    let mut work = WriteWork::default();
    let made = edit(br#"<d:e  svg:x="1" other:x='a > "b"'  draw:x="3" >"#, scope, &mut work);
    assert_eq!(made.without(&[]).as_deref(), Some(r#"<d:e  svg:x="1" other:x='a > "b"'  draw:x="3" >"#));
    assert_eq!(made.without(&[2, 0]).as_deref(), Some(r#"<d:e other:x='a > "b"' >"#));
    assert_eq!(made.without(&[0, 1, 2]).as_deref(), Some("<d:e >"));
    let last = edit(br#"<d:e other:x="a>b"/>"#, scope, &mut work);
    assert_eq!(last.without(&[]).as_deref(), Some(r#"<d:e other:x="a>b"/>"#));
    assert_eq!(last.without(&[0]).as_deref(), Some("<d:e/>"));
}
