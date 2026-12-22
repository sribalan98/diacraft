use super::*;
use crate::write::markup::scan::Scopes;
use crate::write::{LenUnit, elements};
use std::collections::HashMap;

/// The definition of a style `source` that is the whole of the part, its name between the quotes at `name_value`.
fn definition(source: &str) -> StyleDef {
    let at = source.find("T1").unwrap_or(0);
    StyleDef {
        family: Fam::Text,
        qname: "style:style".to_owned(),
        name: "T1".to_owned(),
        name_value: (at, at + 2),
        lead: 0,
        open: (0, source.find('>').map_or(0, |e| e + 1)),
        empty: false,
        close_start: source.len(),
        end: source.len(),
        scope: 0,
        props: [None, None, None],
    }
}

/// A copy of a style under another name is the style up to its name and the copy's own edits after it: the name is put in the place the style has it, escaped, and a
/// copy that is not the style up to there is a fault and not a name written into the wrong bytes.
#[test]
fn a_copy_is_given_its_name_in_the_place_the_style_has_it_and_a_copy_that_differs_before_it_is_refused() {
    let source = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="12pt"/></style:style>"#;
    let def = definition(source);
    let copy = source.replace("12pt", "14pt");
    assert_eq!(
        rename_copy(&copy, source.as_bytes(), &def, "T2").ok().as_deref(),
        Some(r#"<style:style style:name="T2" style:family="text"><style:text-properties fo:font-size="14pt"/></style:style>"#)
    );
    let quoted = rename_copy(&copy, source.as_bytes(), &def, "a\"b").unwrap_or_default();
    assert!(quoted.starts_with(r#"<style:style style:name="a&quot;b" style:family="text">"#), "{quoted}");
    // The edits are after the name, and a copy that changed a byte before the end of the name is not the style.
    let before = copy.replacen("<style:style", "<style:Style", 1);
    assert!(matches!(rename_copy(&before, source.as_bytes(), &def, "T2"), Err(WriteError::Mismatch(_))));
    let inside = copy.replacen("T1", "T9", 1);
    assert!(matches!(rename_copy(&inside, source.as_bytes(), &def, "T2"), Err(WriteError::Mismatch(_))));
    // A copy shorter than the name's place has no name to replace.
    assert!(matches!(rename_copy("<style:style", source.as_bytes(), &def, "T2"), Err(WriteError::Mismatch(_))));
}

/// `write_dia` on the start tag `tag` (which declares nothing: the prefix `diacraft` is bound in the scope of the test) to make the attributes of the extension
/// that the writer owns exactly `attrs`: the tag as it is written.
fn written_dia(tag: &str, attrs: &[(&str, &str)]) -> String {
    let (mut scopes, scope) = Scopes::with_scope(&[("diacraft", Ns::Diacraft)], None, None);
    let (mut work, limits) = (WriteWork::default(), Limits::default());
    let bytes = tag.as_bytes();
    let mut edit = TagEdit::new(bytes, (0, bytes.len()), scope, &mut work).unwrap_or_else(|e| panic!("the tag did not read: {e}"));
    let mut splicer = Splicer::new(bytes);
    let attrs: Vec<(String, String)> = attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let mut ctx = Ctx { scopes: &mut scopes, work: &mut work, limits: &limits, unit: LenUnit::Cm };
    if let Err(e) = ctx.write_dia(&mut edit, &mut splicer, &attrs) {
        panic!("write_dia: {e}");
    }
    match splicer.apply(&mut work, &limits) {
        Ok(out) => String::from_utf8(out).unwrap_or_default(),
        Err(e) => panic!("the edits did not apply: {e}"),
    }
}

/// The version of the extension is `1` while any attribute of it is on the tag, and goes with the last: the version alone and the names the writer owns are
/// taken out when nothing is wanted; a name the writer does not own keeps the version where it is; a tag with attributes and no version gets one.
#[test]
fn the_version_goes_with_the_last_attribute_of_the_extension_and_stays_with_one_the_writer_does_not_own() {
    // Nothing wanted: the names the writer owns and the version go.
    let out = written_dia(r#"<p diacraft:version="1" diacraft:name="x"/>"#, &[]);
    assert!(!out.contains("diacraft:"), "{out}");
    // Nothing wanted, but a name the writer does not own is there: it is left, and so is the version.
    let out = written_dia(r#"<p diacraft:version="1" diacraft:name="x" diacraft:filled="1"/>"#, &[]);
    assert!(out.contains(r#"diacraft:version="1""#) && out.contains(r#"diacraft:filled="1""#) && !out.contains("diacraft:name"), "{out}");
    // Something wanted and no version: the version is added, beside the attribute that is written.
    let out = written_dia(r#"<p diacraft:name="x"/>"#, &[("name", "y")]);
    assert!(out.contains(r#"diacraft:version="1""#) && out.contains(r#"diacraft:name="y""#), "{out}");
    // Something wanted and the version there: it is kept, and an attribute that is wanted and not there is added.
    let out = written_dia(r#"<p diacraft:version="1"/>"#, &[("name", "z")]);
    assert!(out.matches("diacraft:version").count() == 1 && out.contains(r#"diacraft:name="z""#), "{out}");
}

fn named(name: &str) -> crate::ext::payload::Tier2 {
    crate::ext::payload::Tier2 { name: Some(name.to_owned()), ..crate::ext::payload::Tier2::default() }
}

/// The shape's `ID` is given to tier 2 that holds something, kept where there is one, and not given to tier 2 that holds nothing.
#[test]
fn the_id_goes_with_tier_2_that_holds_something_and_is_never_replaced() {
    let mut t = named("n");
    give_id(&mut t, 9);
    assert_eq!(t.id, Some(9), "none, and something held");
    let mut t = crate::ext::payload::Tier2::default();
    give_id(&mut t, 9);
    assert_eq!(t.id, None, "none, and nothing held");
    let mut t = crate::ext::payload::Tier2 { id: Some(7), ..named("n") };
    give_id(&mut t, 9);
    assert_eq!(t.id, Some(7), "one is kept");
    let mut t = crate::ext::payload::Tier2 { id: Some(7), ..crate::ext::payload::Tier2::default() };
    give_id(&mut t, 9);
    assert_eq!(t.id, Some(7), "one is kept when nothing else is held");
}

/// What an edit puts takes the removals that name it out, for cells and for sections, and the removals of the others stay.
#[test]
fn what_an_edit_puts_is_no_longer_said_to_be_gone_and_what_it_does_not_put_still_is() {
    use crate::ext::names::Gone;
    use diacraft_doc::{Cell, CellName, Section, SectionKey, Value};
    let mut t1 = crate::ext::payload::Tier2 {
        gone: vec![
            Gone::Cell("A".to_owned()),
            Gone::Cell("B".to_owned()),
            Gone::Section(SectionKey::new("User", None)),
            Gone::Section(SectionKey::new("Property", None)),
            Gone::Name,
        ],
        ..crate::ext::payload::Tier2::default()
    };
    let mut d = elements::own::Tier2Delta::default();
    d.cells.insert(CellName::new("A"), Cell::constant(Value::from_text("1")));
    d.sections.push(std::sync::Arc::new(Section::new("User", None)));
    add_edit(&mut t1, &d);
    assert_eq!(t1.gone, [Gone::Cell("B".to_owned()), Gone::Section(SectionKey::new("Property", None)), Gone::Name]);
    assert!(t1.cells.contains_key("A") && t1.sections.iter().any(|s| s.name.as_str() == "User"));
    // What it takes out is carried as gone, and is no longer carried.
    let mut d = elements::own::Tier2Delta::default();
    d.removed_cells.push("A".to_owned());
    d.removed_sections.push(SectionKey::new("User", None));
    add_edit(&mut t1, &d);
    assert!(!t1.cells.contains_key("A") && t1.sections.is_empty());
    assert!(t1.gone.contains(&Gone::Cell("A".to_owned())) && t1.gone.contains(&Gone::Section(SectionKey::new("User", None))));
}

/// A name the model holds is no longer said to be gone, one it lacks is; and the other removals are left as they are.
#[test]
fn a_name_the_model_holds_is_taken_out_of_the_removals_and_one_it_lacks_is_put_in() {
    use crate::ext::names::Gone;
    let gone = || vec![Gone::Name, Gone::NameU, Gone::Text];
    let (name, left) = names_of(Some("x".to_owned()), gone(), Gone::Name);
    assert_eq!((name.as_deref(), left), (Some("x"), vec![Gone::NameU, Gone::Text]));
    let (name, left) = names_of(None, gone(), Gone::NameU);
    assert_eq!(name, None);
    assert!(left.len() == 3 && left.contains(&Gone::Name) && left.contains(&Gone::NameU) && left.contains(&Gone::Text), "{left:?}");
    let (_, left) = names_of(None, vec![Gone::Text], Gone::Name);
    assert_eq!(left, vec![Gone::Text, Gone::Name]);
}

/// A name or a link to a master that a style carries follows the model, and one it does not carry is taken from the model only when the edit changed the fields.
#[test]
fn the_names_and_links_a_style_carries_follow_the_model_and_the_others_only_when_the_fields_changed() {
    let model = diacraft_doc::Shape {
        name: Some(std::sync::Arc::from("N")),
        name_u: Some(std::sync::Arc::from("U")),
        master: Some(3),
        master_shape: Some(4),
        ..diacraft_doc::Shape::new(1)
    };
    // The fields changed: all four are the model's, carried or not.
    let mut t1 = crate::ext::payload::Tier2::default();
    follow_fields(&mut t1, &model, true);
    assert_eq!((t1.name.as_deref(), t1.name_u.as_deref(), t1.master, t1.master_shape), (Some("N"), Some("U"), Some(3), Some(4)));
    // Nothing changed and nothing is carried: nothing is.
    let mut t1 = crate::ext::payload::Tier2::default();
    follow_fields(&mut t1, &model, false);
    assert_eq!((t1.name.as_deref(), t1.name_u.as_deref(), t1.master, t1.master_shape), (None, None, None, None));
    // Nothing changed, and each one that is carried follows the model by itself.
    let carried = |t: crate::ext::payload::Tier2| {
        let mut t1 = t;
        follow_fields(&mut t1, &model, false);
        (t1.name, t1.name_u, t1.master, t1.master_shape)
    };
    let blank = crate::ext::payload::Tier2::default;
    assert_eq!(carried(crate::ext::payload::Tier2 { name: Some("old".to_owned()), ..blank() }), (Some("N".to_owned()), None, None, None));
    assert_eq!(carried(crate::ext::payload::Tier2 { name_u: Some("old".to_owned()), ..blank() }), (None, Some("U".to_owned()), None, None));
    assert_eq!(carried(crate::ext::payload::Tier2 { master: Some(9), ..blank() }), (None, None, Some(3), None));
    assert_eq!(carried(crate::ext::payload::Tier2 { master_shape: Some(9), ..blank() }), (None, None, None, Some(4)));
}

#[test]
fn a_style_is_an_orphan_once_when_something_named_it_and_nothing_does() {
    let def = |name: &str| StyleDef {
        family: Fam::Graphic,
        qname: "style:style".into(),
        name: name.into(),
        name_value: (0, 0),
        lead: 0,
        open: (0, 0),
        empty: true,
        close_start: 0,
        end: 0,
        scope: 0,
        props: [None, None, None],
    };
    // gr1: named and no longer; gr2: still named; gr3: never named.
    let mut book = StyleBook {
        defs: vec![def("gr1"), def("gr2"), def("gr3")],
        auto: None,
        opened: false,
        by_name: HashMap::new(),
        total: vec![1, 2, 0],
        live: vec![0, 1, 0],
        refs: Vec::new(),
        removed: vec![false; 3],
        names: Names::default(),
        written: Vec::new(),
        held_styles: HashMap::new(),
        held_paragraphs: std::collections::BTreeSet::new(),
        remainders: None,
        remainder_bound: None,
        remainder_cache: HashMap::new(),
        text_remainders: None,
        held_inputs: HashMap::new(),
        said_elements: HashMap::new(),
        tier2: HashMap::new(),
    };
    assert_eq!(book.orphans(), [0]);
    book.mark_removed(0);
    assert!(book.orphans().is_empty(), "a style taken out is not taken out again");
}

/// A shape of a master that holds a text of its own with nothing in it carries that text, because the markup says no text and a shape with a master reads none as its
/// master's; a shape with no master, and a text with something in it, are as they were.
#[test]
fn an_empty_text_of_a_shape_with_a_master_is_carried_and_no_longer_said_to_be_gone() {
    use crate::ext::names::Gone;
    use diacraft_doc::{Shape, Text, TextPart};
    use std::sync::Arc;
    let text = |parts: Vec<TextPart>| Some(Arc::new(Text { parts, ..Default::default() }));
    let carried = |model: &Shape, gone: Vec<Gone>| {
        let mut t1 = crate::ext::payload::Tier2 { gone, ..Default::default() };
        follow_model(&mut t1, model);
        t1
    };
    for (what, parts) in
        [("no part", vec![]), ("empty characters and markers", vec![TextPart::Cp(0), TextPart::Chars(Arc::from("")), TextPart::Pp(0)])]
    {
        for link in [Shape { master: Some(3), ..Shape::new(1) }, Shape { master_shape: Some(4), ..Shape::new(1) }] {
            let model = Shape { text: text(parts.clone()), ..link };
            let t1 = carried(&model, vec![Gone::Text, Gone::Name]);
            assert_eq!(t1.text.as_ref().map(|t| t.parts.clone()), Some(parts.clone()), "{what}: the text is carried");
            assert_eq!(t1.gone, [Gone::Name], "{what}: the text is not gone, and the other removals stay");
        }
    }
    // Nothing to override: no master.
    let plain = Shape { text: text(vec![]), ..Shape::new(1) };
    assert!(carried(&plain, vec![]).text.is_none(), "a shape with no master shows nothing for none or for an empty text");
    // A shape with a master and no text of its own is read as its master's, which is what the model says.
    let none = Shape { master: Some(3), ..Shape::new(1) };
    assert!(carried(&none, vec![]).text.is_none());
    // A text with a character in it is the markup's to say.
    let said = Shape { master_shape: Some(4), text: text(vec![TextPart::Chars(Arc::from("x"))]), ..Shape::new(1) };
    assert!(carried(&said, vec![]).text.is_none());
    let field = Shape { master_shape: Some(4), text: text(vec![TextPart::Fld { ix: 0, text: Arc::from("") }]), ..Shape::new(1) };
    assert!(carried(&field, vec![]).text.is_none(), "a field shows its result: it is no empty text");
}

#[test]
fn a_name_is_split_at_its_trailing_digits() {
    assert_eq!(split_number("gr13"), Some(("gr", 13)));
    assert_eq!(split_number("Default"), None);
    assert_eq!(split_number("7"), Some(("", 7)));
    assert_eq!(split_number("a_5_20"), Some(("a_5_", 20)));
    assert_eq!(split_number(&format!("p{}", "9".repeat(19))), None, "a number that does not fit is no number");
}
