use super::super::super::styles::newstyles::*;

/// The style sheets a model adds, as [`plan`] says them for a model no read made (the file's own markup is not known).
fn planned(doc: &Document, base: &Document, steps: &mut u64) -> Result<Vec<NewStyle>, &'static str> {
    plan(doc, base, &[], steps, false).map(|p| p.new)
}

/// A space is `_20_`, a character an `NCName` does not allow at its place is `_`, its code point in upper-case hexadecimal and `_`; letters, digits, `_`, `-` and
/// `.` stay (the last two not first, and digits not first).
#[test]
fn a_name_is_written_as_says() {
    for (name_u, written) in [
        ("Theme", "Theme"),
        ("My Style", "My_20_Style"),
        ("1st", "_31_st"),
        ("-x", "_2D_x"),
        (".x", "_2E_x"),
        ("a-b.c_d9", "a-b.c_d9"),
        ("a/b", "a_2F_b"),
        ("a:b", "a_3A_b"),
        ("a<b>&\"'", "a_3C_b_3E__26__22__27_"),
        ("\u{e9}t\u{e9}", "\u{e9}t\u{e9}"),
        ("a\u{0}b", "a_0_b"),
        ("x\u{1F600}", "x\u{1F600}"),
        ("x\u{FFFE}", "x_FFFE_"),
        ("x\u{F0}\u{2E80}", "x\u{F0}\u{2E80}"),
        ("\u{AA}", "_AA_"),
        ("a\u{B5}", "a_B5_"),
        ("a\u{B2}\u{BD}", "a_B2__BD_"),
        ("a\u{B7}", "a\u{B7}"),
        ("\u{B7}a", "_B7_a"),
        ("a\u{300}", "a\u{300}"),
        ("\u{300}a", "_300_a"),
        ("\u{3b1}\u{3b2}9", "\u{3b1}\u{3b2}9"),
        ("", ""),
    ] {
        assert_eq!(style_name(name_u), written, "{name_u:?}");
    }
}

fn style(id: u32, name: &str, link: u32) -> std::sync::Arc<Style> {
    let sheet =
        diacraft_doc::Sheet { links: diacraft_doc::Links { line: Some(link), fill: Some(link), text: Some(link) }, ..diacraft_doc::Sheet::default() };
    std::sync::Arc::new(Style {
        id,
        name: Some(std::sync::Arc::from(name)),
        name_u: Some(std::sync::Arc::from(name)),
        sheet: std::sync::Arc::new(sheet),
        ..Style::default()
    })
}

fn document(styles: Vec<std::sync::Arc<Style>>) -> Document {
    let mut doc = Document::empty();
    doc.styles = diacraft_doc::SharedVec::from_vec(styles);
    doc
}

/// **The names of the model writer are made in a linear number of probes** (the k-th of N styles that want one name tried the k names before it, which is N squared
/// probes, uncharged). 50,000 style sheets that all want `Box`, with `Box`, `Box_2` to `Box_50000` already taken in the file: each style is one probe past the first, which steps over the
/// 50,000 taken names once, and the probes come to at most the styles plus the names taken (the old loop made about 1,250 million). A yardstick of 50,000 distinct names costs one probe each.
#[test]
fn fifty_thousand_styles_that_want_one_name_are_named_in_a_linear_number_of_probes() {
    const N: usize = 50_000;
    let mut doc = document(vec![style(0, "No Style", 0)]);
    let more: Vec<std::sync::Arc<Style>> = (1..=N).map(|id| style(id as u32, "Box", 0)).collect();
    for s in more {
        doc.styles.push(s);
    }
    let mut taken: HashSet<String> = HashSet::from(["Box".to_owned()]);
    taken.extend((2..=N).map(|k| format!("Box_{k}")));
    let before = taken.clone();
    let held = taken.len();
    let mut probes = 0u64;
    let names = model_names(&doc, 1, &mut taken, &mut probes);
    assert_eq!(names.len(), N);
    let distinct: HashSet<&String> = names.iter().collect();
    assert_eq!(distinct.len(), N, "every style has a name of its own");
    assert!(names.iter().all(|n| !before.contains(n)), "none is a name that was taken");
    assert!(probes <= (2 * (N + held) + 16) as u64, "{probes} probes for {N} styles beside {held} taken names");
    // The yardstick: as many styles with names of their own, one probe each.
    let mut plain = document(vec![style(0, "No Style", 0)]);
    for id in 1..=N {
        plain.styles.push(style(id as u32, &format!("S{id}"), 0));
    }
    let mut yard = 0u64;
    model_names(&plain, 1, &mut HashSet::new(), &mut yard);
    assert_eq!(yard, N as u64);
    assert!(probes <= 4 * yard + (2 * held) as u64 + 16, "within a small constant of the yardstick: {probes} against {yard}");
}

fn base() -> Document {
    document(vec![style(0, "No Style", 0), style(1, "Standard", 0), style(2, "Heading", 1)])
}

/// Only styles added at the end, in the form a save writes, are planned; each other change of the styles is refused in words, and a style the file holds is
/// compared by value.
#[test]
fn only_a_style_added_last_in_the_form_the_file_can_say_is_planned() {
    let mut steps = 0;
    assert_eq!(planned(&base(), &base(), &mut steps), Ok(Vec::new()), "nothing new");
    assert_eq!(steps, 3 + 1, "a step for each style and one more");
    one_new_style_on_the_root_one_on_an_earlier_style_one_on_a_new_one();
    changes_of_the_files_own_styles_a_style_taken_away_and_a_root_that_changed_are_refused();
    a_baseline_whose_ids_are_not_its_places_is_the_files_own();
    a_style_sheet_of_the_file_whose_id_changed_is_a_change_of_it();
    a_new_style_whose_form_is_not_the_one_the_file_can_say();
    what_the_styles_element_kept_rides_in_diacrafts_document_file();
    two_new_styles_that_would_be_one_name();
    a_character_xml_cannot_hold_in_the_display_name();
}

fn with(extra: Vec<std::sync::Arc<Style>>) -> Document {
    let mut all: Vec<std::sync::Arc<Style>> = base().styles.iter().cloned().collect();
    all.extend(extra);
    document(all)
}

/// One new style on the root, one on an earlier style, one on a new one: parents by the names the file holds them by.
fn one_new_style_on_the_root_one_on_an_earlier_style_one_on_a_new_one() {
    let made = planned(&with(vec![style(3, "Theme", 0), style(4, "My Theme", 3), style(5, "Third", 2)]), &base(), &mut 0).unwrap();
    assert_eq!(
        made,
        [
            NewStyle { id: 3, place: 3, name: "Theme".to_owned(), display: None, parent: None },
            NewStyle { id: 4, place: 4, name: "My_20_Theme".to_owned(), display: Some("My Theme".to_owned()), parent: Some("Theme".to_owned()) },
            NewStyle { id: 5, place: 5, name: "Third".to_owned(), display: None, parent: Some("Heading".to_owned()) },
        ]
    );
}

/// Changes of the file's own styles, a style taken away and a root that changed are the old refusal.
fn changes_of_the_files_own_styles_a_style_taken_away_and_a_root_that_changed_are_refused() {
    let base = base();
    let mut changed: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
    changed[1] = style(1, "Standard", 2);
    assert_eq!(planned(&document(changed), &base, &mut 0), Err(WORDS_CHANGED));
    assert_eq!(
        planned(&document(base.styles.iter().take(2).cloned().collect()), &base, &mut 0),
        Err(WORDS_TAKEN),
        "a style taken away that the file's markup is not known to leave empty"
    );
    assert_eq!(planned(&document(Vec::new()), &document(Vec::new()), &mut 0), Ok(Vec::new()), "no style sheet on either side");
    assert_eq!(
        planned(&with(vec![style(0, "No Style", 0)]), &document(Vec::new()), &mut 0),
        Err(WORDS_CHANGED),
        "a baseline with no root has none to add after"
    );
}

/// A baseline whose IDs are not its places (a file whose document file restored them) is the file's own, and is no change when the model holds it as it is.
fn a_baseline_whose_ids_are_not_its_places_is_the_files_own() {
    let mut gap: Vec<std::sync::Arc<Style>> = base().styles.iter().cloned().collect();
    gap[2] = style(5, "Heading", 1);
    assert_eq!(planned(&document(gap.clone()), &document(gap.clone()), &mut 0), Ok(Vec::new()), "the file's IDs are its own");
}

/// A style sheet of the file whose ID changed is a change of it.
fn a_style_sheet_of_the_file_whose_id_changed_is_a_change_of_it() {
    let mut gap: Vec<std::sync::Arc<Style>> = base().styles.iter().cloned().collect();
    gap[2] = style(5, "Heading", 1);
    let mut moved = gap.clone();
    moved[2] = style(6, "Heading", 1);
    assert_eq!(planned(&document(moved), &document(gap), &mut 0), Err(WORDS_CHANGED));
}

/// A new style whose form is not the one the file can say.
fn a_new_style_whose_form_is_not_the_one_the_file_can_say() {
    let base = base();
    for bad in [
        style(9, "Theme", 0),
        style(3, "Standard", 0),
        style(3, "Theme", 3),
        style(3, "Theme", 7),
        {
            let mut s = (*style(3, "Theme", 0)).clone();
            let sheet = std::sync::Arc::make_mut(&mut s.sheet);
            sheet.links.fill = Some(1);
            std::sync::Arc::new(s)
        },
        {
            let mut s = (*style(3, "Theme", 0)).clone();
            let sheet = std::sync::Arc::make_mut(&mut s.sheet);
            sheet.links.text = Some(2);
            std::sync::Arc::new(s)
        },
        style(3, &"x".repeat(MOST_NAME_BYTES + 1), 0),
        style(3, "", 0),
    ] {
        assert_eq!(planned(&with(vec![bad]), &base, &mut 0), Err(WORDS_FORM));
    }
}

/// What the style's element kept (attributes, elements) rides in DiaCraft's document file: it is no reason to refuse the style.
fn what_the_styles_element_kept_rides_in_diacrafts_document_file() {
    let kept = {
        let mut s = (*style(3, "Theme", 0)).clone();
        s.passthrough.push(0, diacraft_doc::RawNode::Comment(std::sync::Arc::from("kept")));
        s.raw = diacraft_doc::RawAttrs::from_pairs([("IsCustomName", "1")]);
        std::sync::Arc::new(s)
    };
    assert!(planned(&with(vec![kept]), &base(), &mut 0).is_ok());
}

/// Two new styles that would be one name.
fn two_new_styles_that_would_be_one_name() {
    assert_eq!(planned(&with(vec![style(3, "A B", 0), style(4, "A_20_B", 0)]), &base(), &mut 0), Err(WORDS_FORM));
}

/// A character XML cannot hold in the display name.
fn a_character_xml_cannot_hold_in_the_display_name() {
    let mut shown = (*style(3, "Theme", 0)).clone();
    shown.name = Some(std::sync::Arc::from("a\u{1}b"));
    assert_eq!(planned(&with(vec![std::sync::Arc::new(shown)]), &base(), &mut 0), Err(super::super::super::WORDS_XML_CHAR));
}

/// **The numbering**: the places of the `ID`s are found by one map (an `ID` of 4,000,000 is a key, never a place), the links of a new style are `ID`s, the markup's parent is the
/// `ID` of the style the first link names when that is a style before it, and two style sheets of one `ID` are refused in words.
#[test]
fn the_places_of_the_ids_are_one_map_and_the_markups_parent_is_an_id() {
    let doc = document(vec![
        style(0, "No Style", 0),
        style(1, "Standard", 0),
        style(4_000_000, "Far", 1),
        style(9, "Later", 4_000_000),
        style(30, "Last", 9),
    ]);
    let places = places_of(&doc).unwrap();
    assert_eq!(places.len(), 5);
    assert_eq!((places[&0], places[&1], places[&4_000_000], places[&9], places[&30]), (0, 1, 2, 3, 4));
    let one = |l: u32| Links { line: Some(l), fill: Some(l), text: Some(l) };
    // The parent of each: the ID of the style its first link names (an earlier place), else the root.
    assert_eq!(markup_links(&doc, 2, &places), one(1));
    assert_eq!(markup_links(&doc, 3, &places), one(4_000_000));
    assert_eq!(markup_links(&doc, 4, &places), one(9));
    // A link to a style that is later, to itself, to none, and no link at all.
    let mut odd = document(vec![style(0, "No Style", 0), style(5, "A", 6), style(6, "B", 6), style(7, "C", 99)]);
    std::sync::Arc::make_mut(&mut std::sync::Arc::make_mut(odd.styles.get_mut(2).unwrap()).sheet).links =
        Links { line: None, fill: Some(5), text: None };
    let places = places_of(&odd).unwrap();
    assert_eq!(markup_links(&odd, 1, &places), one(0), "a link to a later style names the root");
    assert_eq!(markup_links(&odd, 2, &places), one(5), "the first link that names one");
    assert_eq!(markup_links(&odd, 3, &places), one(0), "a link to no style");
    // An ID held twice: the map holds the first, and has fewer entries than there are style sheets.
    let twice = document(vec![style(0, "No Style", 0), style(6, "A", 0), style(6, "B", 0)]);
    let places = places_of(&twice).unwrap();
    assert_eq!((places.len(), places[&6]), (2, 1));
    assert_eq!(planned(&twice, &document(vec![style(0, "No Style", 0)]), &mut 0), Err(WORDS_DUP));
    assert_eq!(plan(&twice, &document(vec![style(0, "No Style", 0)]), &[], &mut 0, true).err(), Some(WORDS_DUP));
}

/// The model writer takes any `ID`s, in the model's order, with the place each is written at; the splice writer takes them only onto a file whose own numbering is not its places.
#[test]
fn new_style_sheets_take_any_unused_id_on_the_model_path_and_on_a_file_with_gaps() {
    let base = base();
    let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
    all.extend([style(6, "Box", 2), style(7, "Accent", 6), style(30, "Last", 7)]);
    let doc = document(all);
    // The splice writer, onto a file numbered by its places: the old refusal.
    assert_eq!(planned(&doc, &base, &mut 0), Err(WORDS_FORM));
    // The model writer: each is at its place, with its ID, and its parent is the style its first link names, by the name it is written under.
    let made = plan(&doc, &base, &[], &mut 0, true).unwrap().new;
    assert_eq!(made.iter().map(|s| (s.id, s.place)).collect::<Vec<_>>(), [(6, 3), (7, 4), (30, 5)]);
    assert_eq!(made.iter().map(|s| s.parent.as_deref()).collect::<Vec<_>>(), [Some("Heading"), Some("Box"), Some("Accent")]);
    // The splice writer onto a file whose own numbering has gaps: any unused ID, and the parent is found by its ID.
    let gapped = {
        let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
        all[2] = style(6, "Heading", 1);
        document(all)
    };
    let mut grown: Vec<std::sync::Arc<Style>> = gapped.styles.iter().cloned().collect();
    grown.push(style(31, "Added", 6));
    let made = planned(&document(grown), &gapped, &mut 0).unwrap();
    assert_eq!(made, [NewStyle { id: 31, place: 3, name: "Added".to_owned(), display: None, parent: Some("Heading".to_owned()) }]);
    // An ID the file holds is no ID for a new one, and a link must name a style sheet by its ID, as it is.
    let mut clash: Vec<std::sync::Arc<Style>> = gapped.styles.iter().cloned().collect();
    clash.push(style(6, "Added", 0));
    assert_eq!(planned(&document(clash), &gapped, &mut 0), Err(WORDS_DUP));
    let mut by_place: Vec<std::sync::Arc<Style>> = gapped.styles.iter().cloned().collect();
    by_place.push(style(31, "Added", 2));
    assert_eq!(
        planned(&document(by_place), &gapped, &mut 0),
        Err(WORDS_FORM),
        "2 is a place of the file and no ID of it: the link names no style sheet"
    );
}

/// More style sheets than the reader reads are refused in words before anything is made of them, whatever their numbering; the most is not.
#[test]
fn more_style_sheets_than_a_drawing_holds_are_refused_before_they_are_looked_at() {
    let base = base();
    let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
    all.extend((3..diacraft_doc::MAX_STYLES as u32).map(|id| style(id * 3, &format!("S{id}"), 0)));
    assert_eq!(all.len(), diacraft_doc::MAX_STYLES);
    assert!(plan(&document(all.clone()), &base, &[], &mut 0, true).is_ok(), "the most a drawing holds");
    all.push(style(1_000_000, "One more", 0));
    assert_eq!(plan(&document(all), &base, &[], &mut 0, true).err(), Some(WORDS_MANY));
}

/// The most a name may be, to the byte, for the name R11 writes and for the display name each alone: a `NameU` of spaces is written four times as long, and the sheet's
/// `Name` is a text of its own.
#[test]
fn a_name_is_held_to_the_most_bytes_the_name_written_and_the_display_name_each_alone() {
    let base = base();
    let with = |extra: std::sync::Arc<Style>| {
        let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
        all.push(extra);
        document(all)
    };
    let named = |name_u: &str, shown: &str| {
        let mut s = (*style(3, name_u, 0)).clone();
        s.name = Some(std::sync::Arc::from(shown));
        std::sync::Arc::new(s)
    };
    let most = MOST_NAME_BYTES;
    // Exactly at the most: written (the name and the display name are the same here).
    assert!(planned(&with(named(&"x".repeat(most), &"x".repeat(most))), &base, &mut 0).is_ok(), "at the most");
    assert_eq!(planned(&with(named(&"x".repeat(most + 1), &"x".repeat(most + 1))), &base, &mut 0), Err(WORDS_FORM), "one past");
    // The name written alone: 257 spaces are 1,028 bytes written, with a display name that is short.
    assert_eq!(
        planned(&with(named(&" ".repeat(most / 4 + 1), "short")), &base, &mut 0),
        Err(WORDS_FORM),
        "the name past the most, the display name short"
    );
    assert!(planned(&with(named(&" ".repeat(most / 4), "short")), &base, &mut 0).is_ok(), "the name at the most exactly");
    // The display name alone: a short name with a display name one past the most, which the document file alone holds, and one at it.
    let display = |shown: usize| planned(&with(named("short", &"y".repeat(shown))), &base, &mut 0).unwrap()[0].display.clone();
    assert_eq!(display(most + 1), None, "the display name past the most");
    assert_eq!(display(most), Some("y".repeat(most)), "the display name at the most");
}

/// **A style sheet that lacks a name is written under one**: its `NameU` alone, its `Name` alone, and with neither one made from its place. The model writer makes that one free where another style
/// has it, and the splice writer refuses it as it does any name a style of the file has.
#[test]
fn a_style_sheet_that_lacks_a_name_is_written_under_one() {
    let base = base();
    let with = |names: &[(Option<&str>, Option<&str>)]| {
        let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
        for (at, (name, name_u)) in names.iter().enumerate() {
            let mut s = (*style(3 + u32::try_from(at).unwrap(), "x", 0)).clone();
            (s.name, s.name_u) = (name.map(std::sync::Arc::from), name_u.map(std::sync::Arc::from));
            all.push(std::sync::Arc::new(s));
        }
        document(all)
    };
    let written = |doc: &Document, model_path: bool| -> Result<Vec<(String, Option<String>)>, &'static str> {
        let made = if model_path { plan(doc, &base, &[], &mut 0, true).map(|p| p.new) } else { planned(doc, &base, &mut 0) };
        made.map(|new| new.into_iter().map(|s| (s.name, s.display)).collect())
    };
    let doc = with(&[(None, Some("My Box")), (Some("My Line"), None), (None, None)]);
    let wanted = vec![("My_20_Box".to_owned(), None), ("My_20_Line".to_owned(), Some("My Line".to_owned())), ("Style_5".to_owned(), None)];
    assert_eq!(written(&doc, true), Ok(wanted.clone()));
    assert_eq!(written(&doc, false), Ok(wanted));
    let clash = with(&[(Some("Style_4"), Some("Style_4")), (None, None)]);
    assert_eq!(written(&clash, true), Ok(vec![("Style_4".to_owned(), None), ("Style_4_2".to_owned(), None)]));
    assert_eq!(written(&clash, false), Err(WORDS_FORM));
}

/// A package of one empty page whose `office:styles` holds `common`: what a save made, with the parts the reader needs and no other.
fn package(common: &str) -> Vec<u8> {
    package_with(common, "", "")
}

/// [`package`] with `auto` in the automatic styles of `content.xml` and `shapes` on the page.
pub(super) fn package_with(common: &str, auto: &str, shapes: &str) -> Vec<u8> {
    use diacraft_container::zip::{ArchiveWriter, Method};
    const MEDIA: &str = "application/vnd.oasis.opendocument.graphics";
    const NS: &str = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
        r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
    );
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content {NS} office:version=\"1.3\"><office:automatic-styles>{auto}</office:automatic-styles><office:body><office:drawing><draw:page draw:name=\"p\" draw:master-page-name=\"Default\">{shapes}</draw:page></office:drawing></office:body></office:document-content>"
    );
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-styles {NS} office:version=\"1.3\"><office:styles>{common}</office:styles><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/></draw:layer-set><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles></office:document-styles>"
    );
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{MEDIA}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>"
    );
    let mut w = ArchiveWriter::new();
    w.add("mimetype", MEDIA.as_bytes(), Method::Stored).unwrap();
    w.add("content.xml", content.as_bytes(), Method::Deflated).unwrap();
    w.add("styles.xml", styles.as_bytes(), Method::Deflated).unwrap();
    w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

/// The read back of the bytes a save made (the self-check of the style sheets it added): the model's new styles are found as the model has them, by the number the
/// reader gives each, and **each part of the comparison alone** fails it (the ID, the name, the `NameU`, the links, the sheet) and so does a count of styles the
/// file does not have; it is made only when a style was added, and it counts the bytes it reads again.
#[test]
fn the_read_back_of_a_style_sheet_added_last_fails_for_each_difference_alone_and_is_made_only_for_a_new_style() {
    let limits = crate::Limits::default();
    let bytes = package(r#"<style:style style:name="Theme" style:family="graphic"/>"#);
    let (read, _) = crate::read::read(&bytes, &limits).unwrap();
    let at = read.styles.len() - 1;
    let new =
        vec![NewStyle { id: u32::try_from(at).unwrap(), place: u32::try_from(at).unwrap(), name: "Theme".to_owned(), display: None, parent: None }];
    let check = |doc: &Document, new: &[NewStyle]| {
        let mut work = WriteWork::default();
        let plan = Plan { new: new.to_vec(), ..Plan::default() };
        let done =
            check(&mut MadeFile::of(&bytes), doc, &Expect { plan: Some(&plan), links: Vec::new() }, &ShapeIndex::default(), &limits, &mut work);
        (done, work)
    };
    // As the file is read: it passes, and the bytes read again are counted (charged to the scan, too).
    let (done, work) = check(&read, &new);
    assert!(done.is_ok(), "{done:?}");
    assert_eq!(work.read_back_bytes, bytes.len() as u64);
    assert!(work.cells_compared >= 1, "the style is compared");
    // No new style: nothing is read again, whatever the model is.
    let mut other = read.clone();
    let mut model_style = (**other.styles.get(at).unwrap()).clone();
    model_style.name_u = Some(std::sync::Arc::from("Other"));
    other.styles =
        diacraft_doc::SharedVec::from_vec(other.styles.iter().take(at).cloned().chain(std::iter::once(std::sync::Arc::new(model_style))).collect());
    let (done, work) = check(&other, &[]);
    assert!(done.is_ok() && work.read_back_bytes == 0, "no style added, no read back");
    // Each difference alone.
    let differ = |change: &dyn Fn(&mut Style)| {
        let mut model = read.clone();
        let mut style = (**model.styles.get(at).unwrap()).clone();
        change(&mut style);
        model.styles =
            diacraft_doc::SharedVec::from_vec(model.styles.iter().take(at).cloned().chain(std::iter::once(std::sync::Arc::new(style))).collect());
        check(&model, &new).0
    };
    let words = |done: Result<(), WriteError>| match done {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("not a refused save: {other:?}"),
    };
    assert!(words(differ(&|s| s.id += 1)).contains("names and links"), "the ID");
    assert!(words(differ(&|s| s.name = Some(std::sync::Arc::from("Shown")))).contains("names and links"), "the name");
    assert!(words(differ(&|s| s.name_u = Some(std::sync::Arc::from("Other")))).contains("names and links"), "the NameU");
    assert!(
        words(differ(&|s| std::sync::Arc::make_mut(&mut s.sheet).links = diacraft_doc::Links { line: Some(1), fill: Some(1), text: Some(1) }))
            .contains("names and links"),
        "the links"
    );
    assert!(
        words(differ(&|s| {
            std::sync::Arc::make_mut(&mut s.sheet)
                .cells
                .insert(diacraft_doc::CellName::new("Tag"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("t")));
        }))
        .contains("the cells the model has"),
        "the sheet"
    );
    // A model with another number of style sheets than the file.
    let mut more = read.clone();
    more.styles.push(std::sync::Arc::new(Style { id: u32::try_from(more.styles.len()).unwrap(), ..Style::default() }));
    assert!(words(check(&more, &new).0).contains("another number of style sheets"));
    // A style the model has that the file does not (the ID past the end).
    let past = vec![NewStyle {
        id: u32::try_from(at + 5).unwrap(),
        place: u32::try_from(at + 5).unwrap(),
        name: "X".to_owned(),
        display: None,
        parent: None,
    }];
    assert!(words(check(&read, &past).0).contains("is not read again"));
}

/// **A page cell of the root style that the file made does not hold is a refused save**: the cell rides in DiaCraft's document file alone, and a file whose document file lacks it, or is not
/// there, reads with another root than the model's.
#[test]
fn a_root_style_whose_page_cell_is_not_in_the_file_made_is_a_refused_save() {
    let limits = crate::Limits::default();
    let bytes = package("");
    let (read, _) = crate::read::read(&bytes, &limits).unwrap();
    let plan = Plan { changed: vec![0], ..Plan::default() };
    let check = |doc: &Document| {
        check(
            &mut MadeFile::of(&bytes),
            doc,
            &Expect { plan: Some(&plan), links: Vec::new() },
            &ShapeIndex::default(),
            &limits,
            &mut WriteWork::default(),
        )
    };
    assert!(check(&read).is_ok(), "the root the file reads as");
    for name in crate::write::PAGE_CELL_NAMES {
        let mut model = read.clone();
        let mut root = (**model.styles.get(0).unwrap()).clone();
        std::sync::Arc::make_mut(&mut root.sheet)
            .cells
            .insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0.25")));
        model.styles = diacraft_doc::SharedVec::from_vec(vec![std::sync::Arc::new(root)]);
        assert!(matches!(check(&model), Err(WriteError::SelfCheck(words)) if words.contains("the cells the model has")), "{name}");
    }
}

/// The names the shapes' parents are written with: the file's by the name it has them under, a new one by the spec's rule.
#[test]
fn the_names_of_the_styles_by_their_ids_are_the_files_and() {
    let base = base();
    let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
    all.push(style(3, "My Theme", 0));
    let names = names_by_id(&document(all), &base, &[], &[NewStyle { id: 3, place: 3, name: "My_20_Theme".to_owned(), display: None, parent: None }]);
    let mut listed: Vec<(u32, String)> = names.into_iter().collect();
    listed.sort();
    assert_eq!(listed, [(0, "No Style".to_owned()), (1, "Standard".to_owned()), (2, "Heading".to_owned()), (3, "My_20_Theme".to_owned())]);
}
