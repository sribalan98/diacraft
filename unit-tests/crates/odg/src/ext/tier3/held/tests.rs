use super::super::super::fingerprint::{cell_fp, name_fp, text_fp};
use super::super::*;
use crate::ext::tier3::tests::*;
use diacraft_doc::{Cell, CellName, Section, Text, TextPart, Value};
use std::sync::Arc;

/// Each kind of output changed makes its own item stale, and only it: the text, the names, the outline (the master link and the sections), and a cell.
#[test]
fn an_item_whose_outputs_changed_is_stale_and_taken_out_and_no_other_is() {
    for (what, key) in [("text", Key::Text), ("name", Key::Name), ("outline", Key::Master), ("cell", Key::Cell("EndArrow".to_owned()))] {
        let (mut t, mut natives) = full();
        match what {
            "text" => natives.text = Some(text_fp("hello")),
            "name" => natives.name = Some(name_fp(Some("renamed"))),
            "outline" => natives.outline = Some(whole(2)),
            _ => {
                natives.cells.insert("EndArrow".to_owned(), cell_fp("EndArrow", Some(&cell(5.0))));
            }
        }
        let v = judge(&mut t, &natives, &Sheet::default());
        let stale: HashSet<Key> = v.stale.iter().cloned().collect();
        let want: HashSet<Key> = if what == "outline" { HashSet::from([Key::Master, outline_key(Some(0))]) } else { HashSet::from([key.clone()]) };
        assert_eq!(stale, want, "{what}");
        // The stale items are gone with their fingerprints; the others, and the items that have no output, are as they were.
        assert_eq!(t.text.is_some(), what != "text", "{what}");
        assert_eq!((t.name.is_some()), what != "name", "{what}");
        assert_eq!((t.master.is_some(), t.master_shape.is_some()), (what != "outline", what != "outline"), "{what}");
        assert_eq!(t.cells.contains_key("EndArrow"), what != "cell", "{what}");
        assert!(t.cells.contains_key("Comment"), "{what}: a cell with no native output is never stale");
        assert_eq!(t.sections.iter().any(|s| s.name.as_str() == "Geometry"), what != "outline", "{what}");
        assert!(t.sections.iter().any(|s| s.name.as_str() == "User"), "{what}: a section with no outline is never stale");
        assert_eq!(t.fps.len(), 5 - v.stale.len(), "{what}: a stale item's fingerprint goes with it");
    }
}

/// The fingerprints a new shape's tier 2 is given: each item that rests on native outputs gets the fingerprint of the outputs as written, the text of the plain
/// characters, the name of the `draw:name`, the master link and the geometry that of the outline, a cell that of the cell the reader will rebuild (none, or 4 for
/// the custom end), and an item that rests on no output gets none.
#[test]
fn a_new_shapes_items_are_given_the_fingerprints_of_the_outputs_as_written() {
    let (mut t, natives) = full();
    t.fps.clear();
    t.cells.insert(CellName::new("EndArrow"), cell(254.0));
    t.cells.insert(CellName::new("LinePattern"), cell(7.0));
    t.gone.push(Gone::Section(SectionKey::new("Geometry", Some(3))));
    stamp_new(&mut t, "hi", Some(fp(9)), Some("n"), Some(fp(1)), None, Written::default());
    assert_eq!(t.fps.get("fp-text"), Some(&text_fp("hi").text()));
    assert_eq!(t.fps.get("fp-format"), Some(&fp(9).text()), "the formatting of the markup written");
    assert_eq!(t.fps.get("fp-name"), Some(&name_fp(Some("n")).text()));
    assert_eq!(t.fps.get("fp-master"), Some(&fp(1).text()));
    assert_eq!(t.fps.get("fp-s-Geometry-0"), Some(&fp(1).text()));
    assert_eq!(t.fps.get("fp-s-Geometry-3"), Some(&fp(1).text()), "the removal of a geometry section rests on the outline too");
    assert_eq!(t.fps.get("fp-c-EndArrow"), natives.cells.get("EndArrow").map(|f| f.text()).as_ref(), "the custom end is number 4's marker");
    assert_eq!(t.fps.get("fp-c-LinePattern"), Some(&cell_fp("LinePattern", None).text()), "a carried cell is no attribute written");
    assert!(!t.fps.contains_key("fp-c-Comment") && !t.fps.contains_key("fp-s-User"), "{:?}", t.fps);
    assert_eq!(t.fps.len(), 8);
    // No outline written (a line, a connector): the outline's items are not fingerprinted, the others are.
    let (mut t, _) = full();
    t.fps.clear();
    stamp_new(&mut t, "hi", None, None, None, None, Written::default());
    assert!(!t.fps.contains_key("fp-format"), "a formatting that is not known is not stamped");
    assert!(!t.fps.contains_key("fp-master") && !t.fps.contains_key("fp-s-Geometry-0"));
    assert_eq!(t.fps.get("fp-name"), Some(&name_fp(None).text()));
    assert!(t.fps.contains_key("fp-text") && t.fps.contains_key("fp-c-EndArrow"));
}

/// An item that tier 3 found stale is taken out of what a style will carry, with its fingerprint, and a list of none takes out nothing.
#[test]
fn what_was_found_stale_is_taken_out_of_what_a_style_will_carry() {
    let (mut t, _) = full();
    let before = t.clone();
    drop_stale(&mut t, &[]);
    assert_eq!(t, before);
    drop_stale(&mut t, &[Key::Text, outline_key(Some(0))]);
    assert!(t.text.is_none() && t.sections.iter().all(|s| s.name.as_str() != "Geometry"));
    assert!(!t.fps.contains_key("fp-text") && !t.fps.contains_key("fp-s-Geometry-0") && t.fps.contains_key("fp-master"));
    assert!(t.name.is_some() && t.master.is_some());
}

/// The fingerprints follow an edit, with no natives to say what the file's outputs are: one whose item is as it was stays (its text kept exactly), one whose text
/// changed is made again from the characters the save wrote, and one whose item changed (an output that may be rewritten, or not known) is taken out; a save that
/// writes the outline in a way not known takes out the outline's.
#[test]
fn the_fingerprints_follow_an_edit_of_what_they_stand_for() {
    let (was, _) = full();
    // As it was.
    let mut t = was.clone();
    restamp(&mut t, &was, None, OutlineNow::File);
    assert_eq!(t.fps, was.fps);
    // The text changed: the fingerprint is made again from the characters.
    let mut t = was.clone();
    t.text = Some(Text { parts: vec![TextPart::Cp(0), TextPart::Chars("bye".into())], ..Default::default() });
    restamp(&mut t, &was, None, OutlineNow::File);
    assert_eq!(t.fps.get("fp-text"), Some(&text_fp("bye").text()));
    assert_eq!(t.fps.get("fp-name"), was.fps.get("fp-name"));
    // The name, the link and a cell changed, and nothing says what the file's outputs are: the fingerprints are taken out and the others stay.
    let mut t = was.clone();
    t.name = Some("other".into());
    t.master = Some(9);
    t.cells.insert(CellName::new("EndArrow"), cell(5.0));
    restamp(&mut t, &was, None, OutlineNow::File);
    for gone in ["fp-name", "fp-master", "fp-c-EndArrow"] {
        assert!(!t.fps.contains_key(gone), "{gone}");
    }
    assert!(t.fps.contains_key("fp-text") && t.fps.contains_key("fp-s-Geometry-0"));
    // A geometry section changed, and a removal that appeared.
    let mut t = was.clone();
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), cell(1.0));
    t.sections[0] = Arc::new(section);
    restamp(&mut t, &was, None, OutlineNow::File);
    assert!(!t.fps.contains_key("fp-s-Geometry-0") && t.fps.contains_key("fp-master"));
    let mut t = was.clone();
    t.gone.push(Gone::Text);
    restamp(&mut t, &was, None, OutlineNow::File);
    assert_eq!(t.fps.get("fp-text"), Some(&text_fp(&plain_of(was.text.as_ref().unwrap())).text()), "the removal of the text changed the item");
    // An item that went takes its fingerprint with it, and one that was not there has none to keep.
    let mut t = was.clone();
    t.text = None;
    t.cells.remove("EndArrow");
    restamp(&mut t, &was, None, OutlineNow::File);
    assert!(!t.fps.contains_key("fp-text") && !t.fps.contains_key("fp-c-EndArrow"));
    // The outline written in a way not known: the outline's fingerprints go, whatever the items did.
    let mut t = was.clone();
    restamp(&mut t, &was, None, OutlineNow::Unknown);
    assert!(!t.fps.contains_key("fp-master") && !t.fps.contains_key("fp-s-Geometry-0"));
    assert!(t.fps.contains_key("fp-text") && t.fps.contains_key("fp-name") && t.fps.contains_key("fp-c-EndArrow"));
    // The fingerprints of a key this build does not know are kept as they are, and a fingerprint of an item that is not held goes.
    let mut t = was.clone();
    t.fps.insert("fp-future".to_owned(), "zz".to_owned());
    t.fps.insert("fp-c-LinePattern".to_owned(), fp(3).text());
    restamp(&mut t, &was, None, OutlineNow::File);
    assert_eq!(t.fps.get("fp-future").map(String::as_str), Some("zz"));
    assert!(!t.fps.contains_key("fp-c-LinePattern"));
}

/// The sections an instance inherits are matched by the model's names (`Property`, which a formula writes `Prop`), as the VSDX reader names them: a section matched by
/// the formula's word is one no shape of a model has, and the shape data a stale link left the shape was never copied (SECNAME).
#[test]
fn the_inherited_sections_are_the_models_names_and_not_the_words_a_formula_uses() {
    assert_eq!(INHERITED_SECTIONS, [crate::sections::PROPERTY, crate::sections::USER]);
    assert!(INHERITED_SECTIONS.iter().all(|name| diacraft_doc::SECTION_NAMES.contains(name)), "{INHERITED_SECTIONS:?}");
    // A model as the VSDX reader builds it: the shape data of `Property` and a user row. Each is kept; a section of the formula's word is no shape data.
    let mut model = diacraft_doc::Shape::new(1);
    let sheet = Arc::make_mut(&mut model.sheet);
    for name in ["Property", "Prop", "User"] {
        sheet.sections.push(Arc::new(Section::new(name, None)));
    }
    let mut t = Tier2::default();
    keep_inherited(&mut t, &model);
    let names: Vec<&str> = t.sections.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Property", "User"]);
}

/// A link that went stale leaves the shape its own copies of the sections it inherited, whole, over a section of the name the style carries and added otherwise.
#[test]
fn the_copies_a_stale_link_keeps_replace_the_sections_of_their_names() {
    let mut model = diacraft_doc::Shape::new(1);
    let sheet = Arc::make_mut(&mut model.sheet);
    for name in ["Property", "User", "Other"] {
        let mut section = Section::new(name, None);
        section.cells.insert(CellName::new("Mark"), cell(7.0));
        sheet.sections.push(Arc::new(section));
    }
    let mut t = Tier2::default();
    t.sections.push(Arc::new(Section::new("User", None)));
    t.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    t.gone.push(Gone::Section(SectionKey::new("Property", None)));
    t.gone.push(Gone::Section(SectionKey::new("Other", None)));
    keep_inherited(&mut t, &model);
    let names: Vec<&str> = t.sections.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["User", "Geometry", "Property"], "User replaced where it stood, Property added, Other is not inherited");
    assert!(t.sections.iter().filter(|s| s.name.as_str() != "Geometry").all(|s| s.cells.contains_key("Mark")));
    assert_eq!(t.gone, vec![Gone::Section(SectionKey::new("Other", None))], "the removal of an inherited section no longer holds");
    // A model with neither adds nothing.
    let mut t = Tier2::default();
    keep_inherited(&mut t, &diacraft_doc::Shape::new(2));
    assert!(t.sections.is_empty());
}

/// The index of what a tier 2 holds tells the first section of a key, the removals and the cells, and each key once.
#[test]
fn what_a_tier_2_holds_is_indexed_once_and_each_key_is_listed_once() {
    let mut t = Tier2::default();
    t.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    t.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    t.gone.push(Gone::Section(SectionKey::new("Geometry", Some(0))));
    t.gone.push(Gone::Section(SectionKey::new("Geometry", Some(2))));
    t.gone.push(Gone::Cell("EndArrow".to_owned()));
    t.cells.insert(CellName::new("EndArrow"), cell(1.0));
    t.cells.insert(CellName::new("FillForegnd"), cell(1.0));
    t.cells.insert(CellName::new("Comment"), cell(1.0));
    let held = Held::of(&t);
    let mut keys = held.keys();
    keys.sort_by_key(Key::attr);
    assert_eq!(keys, vec![Key::Cell("EndArrow".to_owned()), Key::Cell("FillForegnd".to_owned()), outline_key(Some(0)), outline_key(Some(2))]);
    assert!(held.holds(&outline_key(Some(2))) && !held.holds(&outline_key(Some(1))) && !held.holds(&Key::Text) && !held.holds(&Key::Master));
    assert!(held.holds(&Key::Cell("Comment".to_owned())) && !held.holds(&Key::Cell("Nothing".to_owned())));
}

/// The names are held when any one of the four things that stand for them is: the name, the universal name, and the removal of either. Each alone is enough, and none
/// is held when none is there (and the same for the link to a master, whose two numbers each stand for it).
#[test]
fn the_names_and_the_link_are_held_when_any_one_of_what_stands_for_them_is() {
    let held = |t: &Tier2, key: &Key| Held::of(t).holds(key);
    assert!(!held(&Tier2::default(), &Key::Name));
    assert!(held(&Tier2 { name: Some("a".into()), ..Tier2::default() }, &Key::Name));
    assert!(held(&Tier2 { name_u: Some("a".into()), ..Tier2::default() }, &Key::Name));
    assert!(held(&Tier2 { gone: vec![Gone::Name], ..Tier2::default() }, &Key::Name));
    assert!(held(&Tier2 { gone: vec![Gone::NameU], ..Tier2::default() }, &Key::Name));
    assert!(!held(&Tier2 { gone: vec![Gone::Text], ..Tier2::default() }, &Key::Name));
    assert!(!held(&Tier2::default(), &Key::Master));
    assert!(held(&Tier2 { master: Some(1), ..Tier2::default() }, &Key::Master));
    assert!(held(&Tier2 { master_shape: Some(1), ..Tier2::default() }, &Key::Master));
    assert!(held(&Tier2 { text: Some(text()), ..Tier2::default() }, &Key::Text));
    assert!(held(&Tier2 { gone: vec![Gone::Text], ..Tier2::default() }, &Key::Text));
    assert!(!held(&Tier2 { name: Some("a".into()), ..Tier2::default() }, &Key::Text));
}

/// The pin of a shape that carries its pin's place is the markup's edge plus the place (the cached value worked out again with the markup's size when the place is a
/// formula of it), a carried pin that does not put the edge where the markup has it is taken out first, and a pin that does is kept.
#[test]
fn the_pin_of_a_shape_that_carries_its_place_is_the_markups_edge_plus_the_place() {
    // The markup: a shape 4 wide whose centre is at 9 and whose left edge is at 7, and 2 high whose centre is at 5 (bottom edge 4); the rebuilt pin is the centre.
    let native = sheet_of(&[("PinX", 9.0), ("LocPinX", 2.0), ("PinY", 5.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    let pinx = |t: &Tier2| number(t.cells.get("PinX"));
    let derive = |mut t: Tier2, native: &Sheet| {
        derive_pins(&mut t, native);
        t
    };
    // A place of 0 carried: the pin is the left edge. A formula of the width is worked out with the markup's width, whatever value it cached.
    assert_eq!(pinx(&derive(carried(&[("LocPinX", 0.0)]), &native)), Some(7.0));
    let quarter = || {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*0.25", Value::from_number(9.0)));
        t
    };
    assert_eq!(pinx(&derive(quarter(), &native)), Some(8.0));
    let spaced = {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinX"), Cell::with_formula(" Width * 1 ", Value::from_number(9.0)));
        t
    };
    assert_eq!(pinx(&derive(spaced, &native)), Some(11.0));
    let plain = {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width", Value::from_number(9.0)));
        t
    };
    assert_eq!(pinx(&derive(plain, &native)), Some(11.0));
    // Another formula, or one of another axis, is the value it holds.
    let other = {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Height*0.5", Value::from_number(0.5)));
        t
    };
    assert_eq!(pinx(&derive(other, &native)), Some(7.5));
    // The pin's place is the markup's when it is not carried: nothing is derived from a pin alone.
    assert_eq!(pinx(&derive(Tier2::default(), &native)), None);
    // The y axis is its own: the bottom edge is 4, and a place of 0.5 puts the pin at 4.5.
    let y = derive(carried(&[("LocPinY", 0.5)]), &native);
    assert_eq!(number(y.cells.get("PinY")), Some(4.5));
    assert_eq!(pinx(&y), None, "the x axis is not touched by a carried y place");
    // The unit is the markup's pin's.
    let mut with_unit = native.clone();
    with_unit.cells.get_mut("PinX").unwrap().unit = Some("IN".into());
    assert_eq!(derive(carried(&[("LocPinX", 0.0)]), &with_unit).cells.get("PinX").and_then(|c| c.unit.as_deref()), Some("IN"));
    // A carried pin that puts the edge where the markup has it (7 less the place 0) is kept as it is, and one that does not is taken out and derived again: the shape
    // was moved 3 further, so the edge is at 10.
    assert_eq!(pinx(&derive(carried(&[("PinX", 7.0), ("LocPinX", 0.0)]), &native)), Some(7.0));
    let moved = sheet_of(&[("PinX", 12.0), ("LocPinX", 2.0), ("PinY", 5.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    assert_eq!(pinx(&derive(carried(&[("PinX", 7.0), ("LocPinX", 0.0)]), &moved)), Some(10.0));
    // Within LibreOffice's grid (0.0004 inch, two roundings) the carried pin is the markup's; past it, it is not.
    assert_eq!(pinx(&derive(carried(&[("PinX", 7.0007), ("LocPinX", 0.0)]), &native)), Some(7.0007));
    assert_eq!(pinx(&derive(carried(&[("PinX", 7.0009), ("LocPinX", 0.0)]), &native)), Some(7.0));
    assert_eq!(pinx(&derive(carried(&[("PinX", 6.9991), ("LocPinX", 0.0)]), &native)), Some(7.0));
    // A pin carried with no place is the pin the markup's centre gives: it stays when it is the markup's and goes (the markup's stands) when it is not.
    assert_eq!(pinx(&derive(carried(&[("PinX", 9.0)]), &native)), Some(9.0));
    assert_eq!(pinx(&derive(carried(&[("PinX", 7.0)]), &native)), None);
}

/// A turn the style carries, a line, a cell the model lacks, and a shape that carries neither the pin nor its place are not touched.
#[test]
fn a_turn_a_line_a_gone_cell_or_nothing_carried_leaves_the_pin_alone() {
    let native = sheet_of(&[("PinX", 9.0), ("LocPinX", 2.0), ("PinY", 5.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    let untouched = |t: Tier2, native: &Sheet| {
        let before = t.cells.clone();
        let mut t = t;
        derive_pins(&mut t, native);
        t.cells == before
    };
    assert!(untouched(Tier2::default(), &native));
    assert!(untouched(carried(&[("Comment", 1.0)]), &native));
    for turn in ["Angle", "FlipX", "FlipY"] {
        // A turn or a flip the style carries is not worked out; one the markup has is (the pin is derived by the map of the turn); a turn of 0 is none.
        let mut held = carried(&[("LocPinX", 0.0)]);
        held.cells.insert(CellName::new(turn), cell(1.0));
        assert!(untouched(held, &native), "{turn} carried");
        let mut turned = native.clone();
        turned.cells.insert(CellName::new(turn), cell(1.0));
        assert!(!untouched(carried(&[("LocPinX", 0.0)]), &turned), "{turn} in the markup is worked out");
        let mut zero = carried(&[("LocPinX", 0.0)]);
        zero.cells.insert(CellName::new(turn), cell(0.0));
        assert!(!untouched(zero, &native), "{turn} of 0 is no turn: the pin is derived as the unturned shape's is");
    }
    let line = sheet_of(&[("BeginX", 1.0), ("EndX", 3.0), ("PinX", 2.0), ("LocPinX", 1.0)]);
    assert!(untouched(carried(&[("LocPinX", 0.0)]), &line), "a line's frame is its ends");
    let mut gone = carried(&[("LocPinX", 0.0)]);
    gone.gone.push(Gone::Cell("PinX".to_owned()));
    assert!(untouched(gone, &native), "a pin the model lacks");
    let mut gone = carried(&[("LocPinX", 0.0)]);
    gone.gone.push(Gone::Cell("PinY".to_owned()));
    assert!(!untouched(gone, &native), "the other axis's cell is no reason");
    // A place that is said to be gone is 0: the pin is at the edge, in the markup's turn too.
    for (angle, wanted) in [(0.0, [7.0, 4.0]), (std::f64::consts::PI, [11.0, 6.0])] {
        let mut native = native.clone();
        native.cells.insert(CellName::new("Angle"), cell(angle));
        let mut t = Tier2 { gone: vec![Gone::Cell("LocPinX".to_owned()), Gone::Cell("LocPinY".to_owned())], ..Tier2::default() };
        derive_pins(&mut t, &native);
        for (name, want) in ["PinX", "PinY"].into_iter().zip(wanted) {
            let pin = number(t.cells.get(name)).unwrap();
            assert!((pin - want).abs() < 1e-9, "a turn of {angle}: {name} {pin}");
        }
    }
    // A place with no value and a markup with no pin are not worked out; one that is no number is at 0.
    let mut valueless = Tier2::default();
    valueless.cells.insert(CellName::new("LocPinX"), Cell::new());
    assert!(untouched(valueless, &native));
    let mut text = Tier2::default();
    text.cells.insert(CellName::new("LocPinX"), Cell::constant(Value::from_text("left")));
    assert!(!untouched(text, &native));
    assert!(untouched(carried(&[("LocPinX", 0.0)]), &sheet_of(&[("Width", 4.0)])));
}

/// A carried size and the ends of a line are compared with the markup's by themselves; a line's `Width` is not compared.
#[test]
fn a_carried_size_and_ends_are_judged_by_themselves() {
    let native = sheet_of(&[("PinX", 9.0), ("LocPinX", 2.0), ("Width", 4.0), ("Height", 2.0)]);
    assert!(stale_pose(&carried(&[("Width", 4.0004), ("Height", 2.0)]), &native).is_empty());
    assert_eq!(stale_pose(&carried(&[("Width", 5.0), ("Height", 1.0)]), &native), ["Width", "Height"]);
    // The ends of a line are its frame (the markup says them by `svg:x1` to `svg:y2`), and its `Width` is their distance, which the markup has no attribute for: a
    // carried `Width` is not compared, an end is. A model whose `Width` is not the distance of its ends disagrees with itself (the fuzz of the writer found it).
    let line = sheet_of(&[("BeginX", 1.0), ("EndX", 3.0), ("Width", 2.0), ("PinX", 2.0), ("LocPinX", 1.0)]);
    assert!(stale_pose(&carried(&[("Width", 9.0), ("Height", 5.0), ("BeginX", 1.0), ("EndX", 3.0), ("PinX", 7.0)]), &line).is_empty());
    assert_eq!(stale_pose(&carried(&[("Width", 9.0), ("BeginX", 1.5), ("EndX", 3.0), ("EndY", 4.0)]), &line), ["BeginX"]);
    // A cell the markup does not have, or a carried one that is no number, is not compared; the pin is not a size.
    assert!(stale_pose(&carried(&[("BeginY", 9.0)]), &line).is_empty());
    assert!(stale_pose(&carried(&[("Depth", 9.0), ("PinX", 1.0), ("LocPinX", 1.0)]), &native).is_empty());
    let mut text = Tier2::default();
    text.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("wide")));
    assert!(stale_pose(&text, &native).is_empty());
}

/// Whether an item is not what it was is told by each thing that stands for it: a text, the names (the name, the universal name, and the removal of either), the link
/// (each of its two numbers), the section of a key (the first of it, and its removal) and a cell (and its removal).
#[test]
fn an_item_is_changed_when_any_one_of_what_stands_for_it_changed() {
    let changed = |now: &Tier2, was: &Tier2, key: &Key| Held::of(now).changed_from(&Held::of(was), key);
    let base =
        || Tier2 { name: Some("a".into()), name_u: Some("u".into()), master: Some(1), master_shape: Some(2), text: Some(text()), ..Tier2::default() };
    // Nothing changed: no key is.
    let geometry = Key::Section(SectionKey::new("Geometry", Some(0)));
    let cell_key = Key::Cell("EndArrow".to_owned());
    for key in [Key::Text, Key::Name, Key::Master, geometry.clone(), cell_key.clone()] {
        assert!(!changed(&base(), &base(), &key), "{key:?}");
    }
    // The text.
    let mut t = base();
    t.text = Some(Text { parts: vec![TextPart::Chars("other".into())], ..Default::default() });
    assert!(changed(&t, &base(), &Key::Text));
    let mut t = base();
    t.gone.push(Gone::Text);
    assert!(changed(&t, &base(), &Key::Text), "a removal of the text that appeared");
    assert!(changed(&base(), &t, &Key::Text), "and one that went");
    // Each of the four things that stand for the names, alone.
    let mut t = base();
    t.name = Some("b".into());
    assert!(changed(&t, &base(), &Key::Name) && !changed(&t, &base(), &Key::Master));
    let mut t = base();
    t.name_u = Some("v".into());
    assert!(changed(&t, &base(), &Key::Name));
    let mut t = base();
    t.gone.push(Gone::Name);
    assert!(changed(&t, &base(), &Key::Name));
    let mut t = base();
    t.gone.push(Gone::NameU);
    assert!(changed(&t, &base(), &Key::Name));
    // The two numbers of the link, alone.
    let mut t = base();
    t.master = Some(9);
    assert!(changed(&t, &base(), &Key::Master));
    let mut t = base();
    t.master_shape = Some(9);
    assert!(changed(&t, &base(), &Key::Master));
    // A section: replaced, put, taken out, and its removal appearing or going.
    let mut with = base();
    with.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    assert!(changed(&with, &base(), &geometry) && changed(&base(), &with, &geometry));
    let mut other = with.clone();
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), cell(1.0));
    other.sections[0] = Arc::new(section);
    assert!(changed(&other, &with, &geometry));
    assert!(!changed(&with, &with.clone(), &geometry));
    let mut removed = base();
    removed.gone.push(Gone::Section(SectionKey::new("Geometry", Some(0))));
    assert!(changed(&removed, &base(), &geometry) && changed(&base(), &removed, &geometry));
    assert!(!changed(&removed, &removed.clone(), &geometry));
    // Another section's change is no change of this one.
    let mut elsewhere = base();
    elsewhere.sections.push(Arc::new(Section::new("Geometry", Some(1))));
    assert!(!changed(&elsewhere, &base(), &geometry));
    // A cell: put, changed, and its removal.
    let mut put = base();
    put.cells.insert(CellName::new("EndArrow"), cell(1.0));
    assert!(changed(&put, &base(), &cell_key) && changed(&base(), &put, &cell_key));
    let mut other = put.clone();
    other.cells.insert(CellName::new("EndArrow"), cell(2.0));
    assert!(changed(&other, &put, &cell_key));
    let mut removed = base();
    removed.gone.push(Gone::Cell("EndArrow".to_owned()));
    assert!(changed(&removed, &base(), &cell_key) && !changed(&removed, &removed.clone(), &cell_key));
    let mut elsewhere = base();
    elsewhere.cells.insert(CellName::new("Comment"), cell(1.0));
    assert!(!changed(&elsewhere, &base(), &cell_key));
}

/// A size is the markup's within the tolerance, and a difference of exactly the tolerance is within it; a pin whose edge is off by exactly the tolerance is the
/// markup's too.
#[test]
fn the_tolerance_of_a_frame_is_inclusive() {
    let native = sheet_of(&[("Width", 0.0), ("Height", 1.0)]);
    assert!(stale_pose(&carried(&[("Width", FRAME_TOLERANCE)]), &native).is_empty(), "exactly the tolerance is the same");
    assert_eq!(stale_pose(&carried(&[("Width", FRAME_TOLERANCE * 1.01)]), &native), ["Width"]);
    let native = sheet_of(&[("PinX", 0.0), ("LocPinX", 0.0), ("Width", 2.0)]);
    let mut t = carried(&[("PinX", FRAME_TOLERANCE), ("LocPinX", 0.0)]);
    derive_pins(&mut t, &native);
    assert_eq!(number(t.cells.get("PinX")), Some(FRAME_TOLERANCE), "a pin off by exactly the tolerance is kept as it is");
    let mut t = carried(&[("PinX", FRAME_TOLERANCE * 1.01), ("LocPinX", 0.0)]);
    derive_pins(&mut t, &native);
    assert_eq!(number(t.cells.get("PinX")), Some(0.0), "and one past it is derived again");
    // The same for a shape the markup flips (a frame of no size, so that the sums are exact).
    let flipped = sheet_of(&[("PinX", 0.0), ("PinY", 0.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Width", 0.0), ("Height", 0.0), ("FlipX", 1.0)]);
    let mut t = carried(&[("PinX", FRAME_TOLERANCE), ("LocPinX", 0.0)]);
    derive_pins(&mut t, &flipped);
    assert_eq!(number(t.cells.get("PinX")), Some(FRAME_TOLERANCE), "a flipped shape's pin off by exactly the tolerance is kept as it is");
    let mut t = carried(&[("PinX", FRAME_TOLERANCE * 1.01), ("LocPinX", 0.0)]);
    derive_pins(&mut t, &flipped);
    assert_eq!(number(t.cells.get("PinX")), Some(0.0), "and one past it is derived again");
}

/// The pin of a turned or flipped shape is the frame's centre less the turn and the flips of the pin's place (`centre - M (w/2 - LocPinX, h/2 - LocPinY)`), both
/// axes together; a carried pin that is not that is taken out first.
#[test]
fn the_pin_of_a_turned_or_flipped_shape_is_the_centre_less_the_map_of_the_place() {
    let close = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-9);
    let frame = |cells: &[(&str, f64)]| {
        let mut v = vec![("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)];
        v.extend_from_slice(cells);
        sheet_of(&v)
    };
    let derive = |t: &Tier2, native: &Sheet| {
        let mut t = t.clone();
        derive_pins(&mut t, native);
        t
    };
    let quarter = std::f64::consts::FRAC_PI_2;
    // Turned a quarter turn counterclockwise, the pin at the left end of the middle line (w/2 = 2 along the turned axis, which points up the page): the pin is 2 below.
    let t = derive(&carried(&[("LocPinX", 0.0)]), &frame(&[("Angle", quarter)]));
    assert!(close(number(t.cells.get("PinX")), 9.0) && close(number(t.cells.get("PinY")), 3.0), "{:?}", t.cells);
    // The same with the place of the other axis (the pin at the bottom of the left edge: 2 along x and 1 along y).
    let t = derive(&carried(&[("LocPinY", 0.0)]), &frame(&[("Angle", quarter)]));
    assert!(close(number(t.cells.get("PinX")), 9.0 + 1.0) && close(number(t.cells.get("PinY")), 5.0), "{:?}", t.cells);
    // Flipped across x: the turned axis points the other way.
    let t = derive(&carried(&[("LocPinX", 0.0)]), &frame(&[("FlipX", 1.0)]));
    assert!(close(number(t.cells.get("PinX")), 11.0) && close(number(t.cells.get("PinY")), 5.0), "{:?}", t.cells);
    let t = derive(&carried(&[("LocPinY", 0.0)]), &frame(&[("FlipY", 1.0)]));
    assert!(close(number(t.cells.get("PinX")), 9.0) && close(number(t.cells.get("PinY")), 6.0), "{:?}", t.cells);
    // A markup whose own place is not the centre (the reader never gives one, but a sheet may): the centre is the pin plus the map of the vector from the place to
    // the centre. Pin (9, 5) at (1, 0.5) of a 4 by 2 frame turned a quarter turn: the centre is (9, 5) + (-0.5, 1) = (8.5, 6); the pin moved to the place 0 of the width
    // (and the height's 0.5 as it was) is (8.5, 6) - M(2, 0.5) = (8.5, 6) - (-0.5, 2) = (9, 4).
    let off_centre =
        sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 4.0), ("Height", 2.0), ("Angle", quarter)]);
    let t = derive(&carried(&[("LocPinX", 0.0)]), &off_centre);
    assert!(close(number(t.cells.get("PinX")), 9.0) && close(number(t.cells.get("PinY")), 4.0), "{:?}", t.cells);
    // A carried pin that is what the carried place gives is kept; one that is not (the shape moved) is taken out and derived again.
    let held = carried(&[("PinX", 9.0), ("PinY", 3.0), ("LocPinX", 0.0)]);
    let t = derive(&held, &frame(&[("Angle", quarter)]));
    assert!(close(number(t.cells.get("PinX")), 9.0) && close(number(t.cells.get("PinY")), 3.0));
    let moved = sheet_of(&[("PinX", 14.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0), ("Angle", quarter)]);
    let t = derive(&held, &moved);
    assert!(close(number(t.cells.get("PinX")), 14.0) && close(number(t.cells.get("PinY")), 3.0), "{:?}", t.cells);
    // A pin with no place is the markup's: derived from the native place, it is the native pin, so a carried one that is not that is taken out.
    let t = derive(&carried(&[("PinX", 7.0)]), &frame(&[("Angle", quarter)]));
    assert!(!t.cells.contains_key("PinX"));
    let t = derive(&carried(&[("PinX", 9.0)]), &frame(&[("Angle", quarter)]));
    assert!(close(number(t.cells.get("PinX")), 9.0));
    // A turn the style carries is not worked out; nor a cell the model lacks; nor a markup without the whole frame; nor a style with none of the four.
    let before = |t: &Tier2, native: &Sheet| derive(t, native).cells == t.cells;
    let mut turned = carried(&[("LocPinX", 0.0), ("Angle", 1.0)]);
    assert!(before(&turned, &frame(&[("Angle", quarter)])));
    turned.cells.remove("Angle");
    turned.gone.push(Gone::Cell("PinY".to_owned()));
    assert!(before(&turned, &frame(&[("Angle", quarter)])));
    assert!(before(&carried(&[("LocPinX", 0.0)]), &sheet_of(&[("PinX", 9.0), ("LocPinX", 2.0), ("Angle", quarter)])));
    assert!(before(&carried(&[("Comment", 1.0)]), &frame(&[("Angle", quarter)])));
    // The unit is the markup's pin's.
    let mut with_unit = frame(&[("Angle", quarter)]);
    with_unit.cells.get_mut("PinY").unwrap().unit = Some("IN".into());
    assert_eq!(derive(&carried(&[("LocPinX", 0.0)]), &with_unit).cells.get("PinY").and_then(|c| c.unit.as_deref()), Some("IN"));
}

/// A place that works out to no finite number (a formula `Width*k` with a `k` of 1e308) gives no pin: a number that is not finite is no place.
#[test]
fn a_place_that_is_not_finite_gives_no_pin() {
    let native = sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    let mut turned = native.clone();
    turned.cells.insert(CellName::new("Angle"), cell(0.5));
    for native in [native, turned] {
        let mut t = Tier2::default();
        t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*1e308", Value::from_number(0.0)));
        derive_pins(&mut t, &native);
        assert!(!t.cells.contains_key("PinX"), "no pin of infinity: {:?}", t.cells.get("PinX"));
    }
}

/// A turn the style carries that is the markup's (a formula `30 deg` whose value is the markup's angle, within LibreOffice's grid of 0.01
/// degree: it wrote 0.5 as 0.50004) is no reason to leave the pin alone; one that says another turn is. The tolerance is inclusive.
#[test]
fn a_carried_turn_that_is_the_markups_does_not_stop_the_pin_being_derived() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let native = sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0), ("Angle", quarter)]);
    let derived = |t: &mut Tier2, native: &Sheet| {
        derive_pins(t, native);
        t.cells.contains_key("PinX")
    };
    for (carried_angle, wanted) in
        [(quarter, true), (quarter + 1.7e-4, true), (quarter - 1.7e-4, true), (quarter + 1.9e-4, false), (quarter + 0.3, false)]
    {
        let mut t = carried(&[("LocPinX", 0.0), ("Angle", carried_angle)]);
        assert_eq!(derived(&mut t, &native), wanted, "a carried angle of {carried_angle}");
    }
    // Probe D as LibreOffice wrote it: a carried angle of 0.5 radian (a formula `28.6479 deg`) and the markup's 0.50004.
    let lo = sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0), ("Angle", 0.50004)]);
    let mut t = carried(&[("LocPinX", 0.0), ("Angle", 0.5)]);
    assert!(derived(&mut t, &lo), "0.5 against 0.50004: the pin is derived");
    // The markup's turn is the one used: the pin is the centre less the map of the place by the markup's angle, not the carried one's.
    let mut t = carried(&[("LocPinX", 0.0), ("Angle", quarter + 1.7e-4)]);
    derive_pins(&mut t, &native);
    assert!((number(t.cells.get("PinY")).unwrap() - 3.0).abs() < 1e-9 && (number(t.cells.get("PinX")).unwrap() - 9.0).abs() < 1e-9, "{:?}", t.cells);
    // Exactly the tolerance is the markup's, past it is not (an unturned markup: the angle the markup has is 0).
    let flat = sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    let mut t = carried(&[("LocPinX", 0.0), ("Angle", TURN_TOLERANCE)]);
    assert!(derived(&mut t, &flat), "exactly the tolerance");
    let mut t = carried(&[("LocPinX", 0.0), ("Angle", TURN_TOLERANCE * 1.01)]);
    assert!(!derived(&mut t, &flat), "past it");
    // A flip is a turn of 0 or 1: the same carried as the markup's is no reason, another is; a carried turn that is no number is another.
    let flipped = sheet_of(&[("PinX", 9.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0), ("FlipX", 1.0)]);
    let mut t = carried(&[("LocPinX", 0.0), ("FlipX", 1.0)]);
    assert!(derived(&mut t, &flipped));
    let mut t = carried(&[("LocPinX", 0.0), ("FlipX", 1.0)]);
    assert!(!derived(&mut t, &flat), "a flip the markup does not have");
    let mut t = carried(&[("LocPinX", 0.0)]);
    t.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("left")));
    assert!(!derived(&mut t, &native), "an angle that is no number");
    // The carried turn stays carried (it is the model's formula): only the pin is derived.
    let mut t = carried(&[("LocPinX", 0.0), ("Angle", quarter)]);
    derive_pins(&mut t, &native);
    assert!(t.cells.contains_key("Angle"));
}

/// A carried pin is compared with the edge by the place worked out with the markup's size (`Width*0.25` of the width now), and not by the
/// place's cached value (of the width it was written at): a file carries `PinX` with `LocPinX` `Width*0.25`, and LibreOffice widened the shape from 4 to 8 with
/// the left edge kept. The pin is stale, and is the edge plus the place now.
#[test]
fn a_carried_pin_is_compared_by_the_place_worked_out_with_the_markups_size() {
    // The markup: 8 wide, the left edge at 2 (the rebuilt pin is the centre, 6, and its place 4). The style: the pin at 3, the place `Width*0.25` cached 1 (width 4).
    let native = sheet_of(&[("PinX", 6.0), ("PinY", 5.0), ("LocPinX", 4.0), ("LocPinY", 1.0), ("Width", 8.0), ("Height", 2.0)]);
    let mut t = carried(&[("PinX", 3.0)]);
    t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*0.25", Value::from_number(1.0)));
    derive_pins(&mut t, &native);
    assert_eq!(number(t.cells.get("PinX")), Some(4.0), "the left edge stays at 2: the pin is 2 + 0.25 * 8");
    // The same file with the width as it was: the pin stands.
    let same = sheet_of(&[("PinX", 4.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0), ("Width", 4.0), ("Height", 2.0)]);
    let mut t = carried(&[("PinX", 3.0)]);
    t.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*0.25", Value::from_number(1.0)));
    derive_pins(&mut t, &same);
    assert_eq!(number(t.cells.get("PinX")), Some(3.0));
    // A place that is no formula of the size is the value it holds.
    let mut t = carried(&[("PinX", 3.0), ("LocPinX", 1.0)]);
    derive_pins(&mut t, &native);
    assert_eq!(number(t.cells.get("PinX")), Some(3.0), "a constant place of 1 and the edge at 2");
}

/// A carried segment's pin is the model's: it is not worked out from the edge of the polyline's box and the place the segment carries.
#[test]
fn the_pin_of_a_carried_segment_is_never_derived_from_the_box() {
    let mut t = segment();
    t.cells.insert(CellName::new("PinY"), cell(3.0));
    derive_pins(&mut t, &polyline_box(0.0));
    assert_eq!(number(t.cells.get("PinY")), Some(3.0), "the box's centre is 3.05, and the segment's pin is on its line");
    assert!(stale_pose(&segment(), &polyline_box(0.0)).is_empty(), "the size cells of the segment are not the box's");
}
