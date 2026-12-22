use super::*;

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

#[test]
fn a_part_that_does_not_scan_is_named_in_the_error() {
    for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
        let failed = scan_part(b"<a><b></a>", kind, &Limits::default(), &mut WriteWork::default());
        match failed {
            Err(WriteError::Original(crate::OdgError::Xml { part, .. })) => assert_eq!(part, name),
            other => panic!("{name}: {:?}", other.map(|_| ())),
        }
    }
}

#[test]
fn the_bytes_of_each_start_tag_are_charged_as_looked_at() {
    let part = b"<a><b x=\"1\"/><c></c></a>";
    let mut work = WriteWork::default();
    assert!(scan_part(part, PartKind::Content, &Limits::default(), &mut work).is_ok());
    // `<a>` 3, `<b x="1"/>` 10 and `<c>` 3: the end tags are not looked at for attributes.
    assert_eq!(work.attribute_bytes, 16);
    assert_eq!(work.scan_bytes, part.len() as u64);
    assert_eq!(work.elements_walked, 3);
}

/// The extension's own prefix is written as it is where the part declares none of that name, and where it does the part gets another that is free; the
/// answer is kept for the part.
#[test]
fn the_extensions_prefix_is_kept_where_the_part_declares_none_and_another_is_made_where_it_does() {
    let prefix = crate::ext::names::PREFIX;
    let mut work = WriteWork::default();
    let mut free = Scopes::default();
    assert_eq!(free.fresh_prefix(prefix, &mut work), prefix);
    assert_eq!(free.fresh_prefix(prefix, &mut work), prefix, "asked again, the same");
    let mut taken = Scopes::default();
    taken.declared.insert(prefix.to_owned());
    assert_eq!(taken.fresh_prefix(prefix, &mut work), format!("{prefix}1"));
    // A prefix of another base always gets its number.
    assert_eq!(Scopes::default().fresh_prefix("svg", &mut work), "svg1");
}

fn content(version: &str, page: &str) -> String {
    format!(
        "<office:document-content xmlns:office=\"{OFFICE}\" xmlns:draw=\"{DRAW_URI}\"{version}><office:body><office:drawing>{page}</office:drawing></office:body></office:document-content>"
    )
}

#[test]
fn a_version_before_1_2_is_legacy_and_so_is_none_and_what_is_no_version() {
    for legacy in [None, Some("1.0"), Some("1.1"), Some(" 1.1 "), Some("1"), Some("0.9"), Some("one"), Some(""), Some("1.x")] {
        assert!(is_legacy(legacy), "{legacy:?}");
    }
    for current in ["1.2", "1.3", "1.4", "1.10", "2.0", "2"] {
        assert!(!is_legacy(Some(current)), "{current}");
    }
}

#[test]
fn the_scan_gives_the_version_the_root_declares_and_where_a_page_that_is_an_empty_element_ends() {
    let scan = |text: &str| {
        scan_part_asking(text.as_bytes(), PartKind::Content, &Ask { styles: true, ..Ask::default() }, &Limits::default(), &mut WriteWork::default())
            .unwrap()
    };
    let pages = "<draw:page draw:name=\"a\"/><draw:page draw:name=\"b\"></draw:page><draw:page draw:name=\"c\"> </draw:page>";
    let whole = content(" office:version=\"1.1\"", pages);
    let found = scan(&whole);
    assert_eq!(found.version.as_deref(), Some("1.1"));
    let pages: Vec<(bool, &str)> = found.pages.iter().map(|p| (p.empty, p.qname.as_str())).collect();
    assert_eq!(pages, [(true, "draw:page"), (false, "draw:page"), (false, "draw:page")]);
    // The empty page's end is its start tag's: nothing is inside it.
    let first = &found.pages[0];
    assert_eq!((first.open.1, first.close_start, first.end), (first.end, first.end, first.end));
    assert_eq!(scan(&content("", "<draw:page/>")).version, None, "no version declared");
    // The body is where an element that is missing goes: its start, its name, and whether its own tag declares a namespace.
    let body = found.body.as_ref().unwrap();
    assert_eq!(body.qname, "office:body");
    assert!(!body.declares);
    assert_eq!(body.start, whole.find("<office:body").unwrap());
    let text = content("", "");
    let declaring = text.replace("<office:body>", "<office:body xmlns:x=\"urn:x\">");
    assert!(scan(&declaring).body.unwrap().declares);
    // A part that holds the element has none to make.
    let with = text.replace("<office:body>", "<office:automatic-styles/><office:body>");
    let scanned = scan(&with);
    assert!(scanned.auto.is_some() && !scanned.auto.unwrap().made);
}

#[test]
fn the_font_faces_are_scanned_only_when_the_styles_are_asked_for() {
    let part = format!(
        "<office:document-content xmlns:office=\"{OFFICE}\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\"><office:font-face-decls><style:font-face style:name=\"Mono\" svg:font-family=\"&apos;DejaVu Sans Mono&apos;\"/></office:font-face-decls></office:document-content>"
    );
    let limits = Limits::default();
    let plain = scan_part(part.as_bytes(), PartKind::Content, &limits, &mut WriteWork::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(plain.faces.is_empty(), "no faces were asked for");
    let ask = Ask { styles: true, ..Ask::default() };
    let asked = scan_part_asking(part.as_bytes(), PartKind::Content, &ask, &limits, &mut WriteWork::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(asked.faces.len(), 1);
    assert_eq!((asked.faces[0].name.as_str(), asked.faces[0].family.as_str()), ("Mono", "DejaVu Sans Mono"), "the quotes are taken off the family");
}

/// The bindings a new shape's kept markup is written against are those in force on the element that holds the pages (the first `office:drawing`: the root's declarations under the
/// containers'), with each page's own declarations beside them; a declaration that another element of the part makes (a style, a page's kept child) is in neither, though the part
/// declares the prefix somewhere (the scan answered `true` for any prefix declared anywhere, and a shape's kept name was written unbound under it).
#[test]
fn the_holder_s_bindings_and_each_page_s_own_are_what_a_new_shape_is_written_against() {
    let part = format!(
        "<o:document-content xmlns:o=\"{OFFICE}\" xmlns:draw=\"{DRAW_URI}\" xmlns:my=\"urn:one\" xmlns:gone=\"urn:g\"><o:automatic-styles><x:s xmlns:x=\"urn:x\"/></o:automatic-styles><o:body xmlns:b=\"urn:b\"><o:drawing xmlns:gone=\"\"><draw:page draw:name=\"p1\" xmlns:my=\"urn:two\"><sib:e xmlns:sib=\"urn:sib\"/></draw:page><draw:page draw:name=\"p2\"/></o:drawing><o:drawing xmlns:late=\"urn:late\"><draw:page draw:name=\"p3\"/></o:drawing></o:body></o:document-content>"
    );
    let model = || WriteWork { model_path: true, ..WriteWork::default() };
    let mut work = model();
    let scan = scan_part(part.as_bytes(), PartKind::Content, &Limits::default(), &mut work).unwrap_or_else(|e| panic!("{e}"));
    let s = &scan.scopes;
    assert_eq!(s.holder_binding("my"), Some("urn:one"), "the root's, not the first page's");
    assert_eq!(s.holder_binding("b"), Some("urn:b"), "a container's");
    assert_eq!(s.holder_binding("x"), None, "a style's own declaration binds nothing where the pages are");
    assert_eq!(s.holder_binding("sib"), None, "nor does a page's kept child's");
    assert_eq!(s.holder_binding("gone"), None, "a binding undone on the way is none");
    assert_eq!(s.holder_binding("late"), None, "only the first drawing's");
    assert_eq!(s.holder_binding(""), Some(""), "no default namespace is the empty name");
    assert_eq!(s.holder_binding("xml"), Some(super::super::kept::XML_URI));
    assert!(s.declared.contains("sib") && s.declared.contains("x"), "the part declares both somewhere");
    assert_eq!(scan.pages[0].ns, Some(vec![("my".to_owned(), "urn:two".to_owned())]), "the first page's own");
    assert_eq!(scan.pages[1].ns, Some(Vec::new()));
    assert_eq!(scan.pages[2].ns, None, "a page of another drawing is written against nothing the scan took");
    // In `styles.xml` the master styles hold the pages.
    let styles = format!(
        "<o:document-styles xmlns:o=\"{OFFICE}\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:my=\"urn:one\"><o:master-styles xmlns:m=\"urn:m\"><style:master-page style:name=\"Default\"/></o:master-styles></o:document-styles>"
    );
    let scan = scan_part(styles.as_bytes(), PartKind::Styles, &Limits::default(), &mut model()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((scan.scopes.holder_binding("m"), scan.scopes.holder_binding("my")), (Some("urn:m"), Some("urn:one")));
    assert_eq!(scan.pages[0].ns, Some(Vec::new()));
    // A part with no element that holds pages has no bindings to write against.
    let bare = format!("<o:document-content xmlns:o=\"{OFFICE}\" xmlns:my=\"urn:one\"/>");
    let scan = scan_part(bare.as_bytes(), PartKind::Content, &Limits::default(), &mut model()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((scan.scopes.holder_binding("my"), scan.scopes.holder_binding("")), (None, None));
    // A save into a file takes none of it: its scan costs what it did.
    let mut plain = WriteWork::default();
    let scan = scan_part(part.as_bytes(), PartKind::Content, &Limits::default(), &mut plain).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((scan.scopes.holder_binding("my"), scan.pages[0].ns.as_ref()), (None, None));
    assert!(plain.scope_steps < work.scope_steps, "{} steps, and {} on the model path", plain.scope_steps, work.scope_steps);
}

/// Taking the holder's bindings is a step for each prefix in force, charged: a part of many declarations above its pages is refused at the step cap, not walked past it.
#[test]
fn the_holder_s_bindings_are_charged_a_step_each() {
    let many: String = (0..2_000).map(|k| format!(" xmlns:p{k}=\"urn:{k}\"")).collect();
    let part = format!("<o:document-content xmlns:o=\"{OFFICE}\"{many}><o:body><o:drawing/></o:body></o:document-content>");
    let mut work = WriteWork { model_path: true, ..WriteWork::default() };
    let _ = scan_part(part.as_bytes(), PartKind::Content, &Limits::default(), &mut work).unwrap_or_else(|e| panic!("{e}"));
    let counted = work.scope_steps;
    // Two for each of the 2,001 declarations (made and undone), and one for each binding in force on the drawing.
    assert!(counted >= 2 * 2_001 + 2_001, "a step for each binding in force on the drawing, beside the declarations' own: {counted}");
    // A cap the declarations pass and the holder's bindings do not.
    let mut tight = WriteWork { step_cap: 5_000, model_path: true, ..WriteWork::default() };
    assert!(matches!(scan_part(part.as_bytes(), PartKind::Content, &Limits::default(), &mut tight), Err(WriteError::Limit { .. })));
    let mut file = WriteWork { step_cap: 5_000, ..WriteWork::default() };
    assert!(scan_part(part.as_bytes(), PartKind::Content, &Limits::default(), &mut file).is_ok(), "a save into a file takes no holder");
}
