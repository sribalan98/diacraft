use super::super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
}

/// A list style of two levels: `name` for the list style, and the widths of the two levels.
fn list(name: Option<&str>, widths: [&str; 2]) -> RawNode {
    let level = |n: &str, w: &str| {
        el("text:list-level-style-bullet", &[("text:level", n)], vec![el("style:list-level-properties", &[("text:min-label-width", w)], Vec::new())])
    };
    let attrs: Vec<(&str, &str)> = name.map(|n| vec![("style:name", n)]).unwrap_or_default();
    el("text:list-style", &attrs, vec![level("1", widths[0]), level("2", widths[1])])
}

/// A style's kept graphic properties holding `lists`.
fn kept_of(lists: Vec<RawNode>) -> Passthrough {
    Passthrough::from_nodes(vec![Placed { after: 0, node: el("style:graphic-properties", &[], lists) }])
}

fn kept(name: Option<&str>, widths: [&str; 2]) -> Passthrough {
    kept_of(vec![list(name, widths)])
}

fn style(kept: Passthrough) -> OdfStyle {
    OdfStyle { kept: diacraft_doc::Kept { raw: RawAttrs::new(), kept }, ..OdfStyle::default() }
}

fn index_of(older: &Older) -> Index {
    let mut index = Index::default();
    older.dropped.iter().for_each(|(k, v)| index.dropped(k.clone(), v.clone()));
    older.named.iter().for_each(|n| index.named(n.clone()));
    older.labels.iter().for_each(|(l, lv, w)| index.label(l.clone(), lv.clone(), w.clone()));
    index
}

fn free(_: usize) -> Result<(), ()> {
    Ok(())
}

/// Each form of an earlier version is written in 1.4's, and the record puts the source's back; what is in 1.4's form already is let be.
#[test]
fn the_forms_of_an_earlier_version_are_written_in_1_4_s_and_come_back() {
    let mut work = WriteWork::default();
    let mut odf = style(kept(None, ["-0.4cm", "0.4cm"]));
    odf.unmapped.push("style:paragraph-properties/text:enable-numbering", "false");
    odf.unmapped.push("style:paragraph-properties/fo:hyphenate", "true");
    let form = of(&odf, &mut work).unwrap();
    let (written, older) = (form.kept.unwrap(), form.older);
    assert_eq!(written, kept(Some("DiaCraft_20_list_20_1"), ["0cm", "0.4cm"]), "named, and the negative width at 0 in its unit");
    assert_eq!(older.dropped, vec![("style:paragraph-properties/text:enable-numbering".to_owned(), "false".to_owned())], "only what 1.4 refuses");
    assert_eq!(older.named, vec!["DiaCraft_20_list_20_1".to_owned()]);
    assert_eq!(older.labels, vec![("DiaCraft_20_list_20_1".to_owned(), "1".to_owned(), "-0.4cm".to_owned())]);
    // A read of what was written, with the record put over it, is the source again.
    let mut read = style(written);
    read.unmapped.push("style:paragraph-properties/fo:hyphenate", "true");
    restore(&mut read, &index_of(&older), free).unwrap();
    assert_eq!(read.kept.kept, odf.kept.kept);
    assert_eq!(read.unmapped.get("style:paragraph-properties/text:enable-numbering"), Some("false"));
    // In 1.4's form already: nothing is changed.
    let form = of(&style(kept(Some("Tally"), ["0.4cm", "0.5cm"])), &mut work).unwrap();
    assert!(form.kept.is_none() && form.older.is_empty());
    // A name given is no name the style's list styles hold.
    let both = kept_of(vec![list(Some("DiaCraft_20_list_20_1"), ["0cm", "0cm"]), list(None, ["0cm", "0cm"])]);
    let form = of(&style(both), &mut work).unwrap();
    assert_eq!(form.older.named, vec!["DiaCraft_20_list_20_2".to_owned()]);
    assert!(negative("-0.4cm") && negative(" -.5in") && !negative("0.4cm") && !negative("-"));
    assert_eq!((zero_of("-0.4cm"), zero_of("-5")), ("0cm".to_owned(), "0".to_owned()));
}

/// **The security scan of round 2, finding 1: a style of many unnamed list styles.** The names are a set, so a style of 4,096 unnamed list styles is named in steps of the order of its
/// nodes; each walk is charged to the save before it is made, and a style of more records than [`MOST_RECORDS`] is refused in words, after the first walk's charge.
#[test]
fn many_unnamed_list_styles_are_named_in_charged_linear_steps_and_too_many_are_refused() {
    let lists = |n: usize| kept_of((0..n).map(|_| list(None, ["0cm", "0cm"])).collect());
    let mut work = WriteWork::default();
    let form = of(&style(lists(MOST_RECORDS)), &mut work).unwrap();
    assert_eq!(form.older.named.len(), MOST_RECORDS);
    assert_eq!(form.older.named.iter().collect::<HashSet<_>>().len(), MOST_RECORDS, "each name is its own");
    // Two walks of 1 + 5n nodes, and a try for each name.
    let nodes = (1 + 5 * MOST_RECORDS) as u64;
    assert!(work.steps_used() >= 2 * nodes + MOST_RECORDS as u64, "charged: {}", work.steps_used());
    assert!(work.steps_used() <= 2 * nodes + 2 * MOST_RECORDS as u64 + 8, "linear: {}", work.steps_used());
    let mut work = WriteWork::default();
    assert_eq!(of(&style(lists(MOST_RECORDS + 1)), &mut work).err(), Some(WriteError::Unsupported(WORDS_TOO_MANY)));
    assert!(work.steps_used() >= (1 + 5 * (MOST_RECORDS + 1)) as u64, "the first walk is charged before the refusal: {}", work.steps_used());
    // Under a cap of steps, the walk is refused as a save past its steps.
    let mut tight = WriteWork { step_cap: 1_000, ..WriteWork::default() };
    assert!(matches!(of(&style(lists(MOST_RECORDS)), &mut tight), Err(WriteError::Limit { .. })));
}

/// **Finding 3, in the small: the restore is charged, finds by maps, and walks nothing when no list style is one a record names.**
#[test]
fn a_restore_is_charged_and_walks_nothing_for_a_record_of_no_list_style_of_the_tree() {
    let tree = kept_of((0..100).map(|k| list(Some(&format!("L{k}")), ["0cm", "0cm"])).collect());
    let mut index = Index::default();
    for k in 0..100 {
        index.label(format!("L{k}"), "2".to_owned(), "-1cm".to_owned());
    }
    let mut charged = 0usize;
    let mut odf = style(tree.clone());
    restore(&mut odf, &index, |n| {
        charged += n;
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(charged, 1 + 5 * 100, "the tree's nodes, before the walk that makes it anew");
    assert_eq!(format!("{:?}", odf.kept.kept).matches("-1cm").count(), 100, "each width given back");
    let mut other = Index::default();
    other.named("M".to_owned());
    let mut charged = 0usize;
    let mut odf = style(tree.clone());
    restore(&mut odf, &other, |n| {
        charged += n;
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!((charged, &odf.kept.kept), (0, &tree), "no walk, and nothing changed");
    let mut odf = style(kept(Some("M"), ["0cm", "0cm"]));
    assert_eq!(restore(&mut odf, &other, |_| Err("no room")), Err("no room"));
}

/// **Finding 2, in the small: an index keeps only what 1.4 refuses, and the first record of each key.**
#[test]
fn an_index_keeps_the_first_of_each_record_and_only_properties_1_4_refuses() {
    let mut index = Index::default();
    for k in 0..1_000 {
        index.dropped(format!("style:paragraph-properties/fo:x{k}"), "1".to_owned());
        index.dropped("style:paragraph-properties/text:enable-numbering".to_owned(), k.to_string());
    }
    assert_eq!(index.dropped, vec![("style:paragraph-properties/text:enable-numbering".to_owned(), "0".to_owned())]);
    index.label("L".to_owned(), "1".to_owned(), "-1cm".to_owned());
    index.label("L".to_owned(), "1".to_owned(), "-2cm".to_owned());
    assert_eq!(index.labels.get(&("L".to_owned(), "1".to_owned())).map(String::as_str), Some("-1cm"));
}
