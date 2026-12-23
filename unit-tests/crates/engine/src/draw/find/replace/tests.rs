use super::*;
use crate::visits::MARKUP_VISITS;
use diacraft_doc::{RawAttrs, RawElement};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

fn fld(s: &str) -> TextPart {
    TextPart::Fld { ix: 0, text: Arc::from(s) }
}

#[test]
fn inherited_markup_stops_at_the_first_child_list_that_will_not_fit() {
    let element = |children| RawNode::Element(RawElement { name: Arc::from("keep"), attrs: RawAttrs::new(), children });
    let leaf = RawNode::Comment(Arc::from("kept verbatim"));
    let branch = element(vec![leaf.clone()]);
    let parts =
        vec![chars("a"), TextPart::Raw(element(vec![branch; 8])), TextPart::OdfRaw(Box::new(leaf.clone())), TextPart::NativeRaw(Box::new(leaf))];
    let mut doc = DocBuilder::new()
        .master(1, MasterBuilder::new().shape(ShapeBuilder::new(1).text_parts(parts.clone())))
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(1).master(1)))
        .build();
    let before = doc.clone();
    let pattern = Pattern::parse("a", true, false).unwrap();
    let base = PLACE_BYTES + MATCH_BYTES + 2 + std::mem::size_of_val(parts.as_slice()) as u64;
    let node = size_of::<RawNode>() as u64;

    // Only the root fits. Its eight children can be priced from their slice length, before reading a grandchild.
    for (allowance, visits) in [(base + node, 1), (base - 1, 0)] {
        MARKUP_VISITS.set(0);
        let refused = replace_with_budget(&mut doc, &Scope::All, &pattern, "b", Within::TEXT, None, allowance).unwrap_err();
        assert!(refused.message.contains("more than 64 MiB"));
        assert_eq!(doc, before);
        assert_eq!(MARKUP_VISITS.get(), visits, "markup nodes visited with {allowance} bytes left");
    }

    // The 17 nodes of the tree and the two boxed roots fit exactly. A single byte less must still refuse.
    let fits = base + 19 * node;
    assert!(replace_with_budget(&mut doc, &Scope::All, &pattern, "b", Within::TEXT, None, fits - 1).is_err());
    assert_eq!(doc, before);
    let done = replace_with_budget(&mut doc, &Scope::All, &pattern, "b", Within::TEXT, None, fits).unwrap();
    assert_eq!((done.replaced, done.shapes), (1, 1));
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    let mut expected = parts;
    expected[0] = chars("b");
    assert_eq!(doc.shape(&at).unwrap().text.as_ref().unwrap().parts, expected);
    assert_eq!(doc.masters, before.masters);
}

#[test]
fn owned_parts_and_their_markup_count_for_each_planned_rewrite() {
    let kept = RawNode::Element(RawElement {
        name: Arc::from("keep"),
        attrs: RawAttrs::from_pairs([("note", " untouched ")]),
        children: vec![RawNode::Comment(Arc::from(" inside "))],
    });
    let mut parts = vec![TextPart::Cp(1); 8];
    parts.extend([TextPart::NativeRaw(Box::new(kept)), fld("q"), chars("a")]);
    let mut doc = DocBuilder::new()
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(1).text_parts(parts.clone())).shape(ShapeBuilder::new(2).text_parts(parts.clone())))
        .build();
    let before = doc.clone();
    let field = Pattern::parse("q", true, false).unwrap();
    let left = replace_with_budget(&mut doc, &Scope::All, &field, "b", Within::TEXT, None, 0).unwrap();
    assert_eq!((left.replaced, left.skipped_total), (0, 2), "a field-only match makes no copy");
    assert_eq!(doc, before);
    let pattern = Pattern::parse("a", true, false).unwrap();
    let per_shape = PLACE_BYTES + MATCH_BYTES + 3 + std::mem::size_of_val(parts.as_slice()) as u64 + 2 * size_of::<RawNode>() as u64;
    let fits = 2 * per_shape;
    let refused = replace_with_budget(&mut doc, &Scope::All, &pattern, "b", Within::TEXT, None, fits - 1).unwrap_err();
    assert!(refused.message.contains("more than 64 MiB"));
    assert_eq!(doc, before, "the first planned rewrite was not applied");
    let done = replace_with_budget(&mut doc, &Scope::All, &pattern, "b", Within::TEXT, None, fits).unwrap();
    assert_eq!((done.replaced, done.shapes), (2, 2));
    *parts.last_mut().unwrap() = chars("b");
    for id in [1, 2] {
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        assert_eq!(doc.shape(&at).unwrap().text.as_ref().unwrap().parts, parts);
    }
}

/// What a list of parts shows: the characters and the fields' results.
fn shown(parts: &[TextPart]) -> String {
    parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(s) => s.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => String::new(),
        })
        .collect()
}

fn words(parts: &[TextPart]) -> Vec<String> {
    parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(s) => format!("{s:?}"),
            TextPart::Cp(i) => format!("cp{i}"),
            TextPart::Fld { text, .. } => format!("fld={text}"),
            _ => "other".to_owned(),
        })
        .collect()
}

#[test]
fn a_string_is_rebuilt_in_one_pass_with_its_matches_replaced() {
    assert_eq!(rebuilt("hello world", &[(0, 5)], "bye"), "bye world");
    assert_eq!(rebuilt("hello world", &[(0, 5), (6, 11)], ""), " ");
    assert_eq!(rebuilt("héllo wörld", &[(1, 2), (7, 8)], "o"), "hollo world", "characters, not bytes");
    assert_eq!(rebuilt("abc", &[], "x"), "abc");
    assert_eq!(rebuilt("abc", &[(0, 3)], "xy"), "xy");
}

#[test]
fn the_parts_of_a_text_are_rewritten_keeping_their_markers_and_fields() {
    let parts = vec![TextPart::Cp(0), chars("Hello world"), TextPart::Cp(1), chars(" Hello"), fld("42")];
    // Two matches, one in each run.
    let out = rewrite_parts(&parts, &[(0, 5), (12, 17)], "Bye");
    assert_eq!(words(&out), ["cp0", "\"Bye world\"", "cp1", "\" Bye\"", "fld=42"]);
    // A match across the runs: the new text joins the first, the second keeps its marker.
    let out = rewrite_parts(&parts, &[(10, 13)], "D-H");
    assert_eq!(words(&out), ["cp0", "\"Hello worlD-H\"", "cp1", "\"ello\"", "fld=42"]);
    // A match that takes a whole run out leaves its marker and no characters.
    let out = rewrite_parts(&parts, &[(11, 17)], "");
    assert_eq!(words(&out), ["cp0", "\"Hello world\"", "cp1", "fld=42"]);
    // A match across three runs.
    let three = vec![chars("ab"), TextPart::Cp(1), chars("cd"), TextPart::Cp(2), chars("ef")];
    let out = rewrite_parts(&three, &[(1, 5)], "X");
    assert_eq!(words(&out), ["\"aX\"", "cp1", "cp2", "\"f\""]);
}

/// The parts of a text and a list of matches, made from a number: the characters shown by the parts are what `rebuilt` gives for the same matches.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the seeded generator returns remainders below 6, below usize")]
fn rewriting_parts_agrees_with_rebuilding_the_shown_text_for_many_shapes_of_text() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    for _ in 0..2_000 {
        // Parts: runs of one to six characters from a small alphabet, markers between, and a field now and then.
        let mut parts: Vec<TextPart> = Vec::new();
        let mut fields: Vec<(usize, usize)> = Vec::new();
        let mut at = 0_usize;
        for _ in 0..(1 + next(6)) {
            let run: String = (0..(1 + next(6))).map(|_| ['a', 'b', 'é', ' ', '🙂'][next(5) as usize]).collect();
            at += run.chars().count();
            parts.push(chars(&run));
            if next(3) == 0 {
                parts.push(TextPart::Cp(1));
            }
            if next(5) == 0 {
                let f = "99";
                fields.push((at, at + 2));
                at += 2;
                parts.push(fld(f));
            }
        }
        let text = shown(&parts);
        let total = text.chars().count();
        // Matches: non-overlapping spans that touch no field.
        let mut spans: Vec<(usize, usize)> = Vec::new();
        let mut pos = 0_usize;
        while pos < total {
            let start = pos + next(4) as usize;
            let end = start + 1 + next(4) as usize;
            if end > total {
                break;
            }
            if !fields.iter().any(|&(fs, fe)| start < fe && end > fs) {
                spans.push((start, end));
                pos = end;
            } else {
                pos = start + 1;
            }
        }
        let with = ["", "X", "XYZ", "é🙂"][next(4) as usize];
        let out = rewrite_parts(&parts, &spans, with);
        assert_eq!(shown(&out), rebuilt(&text, &spans, with), "parts {parts:?}, spans {spans:?}, with {with:?}");
        // Every marker and field is still there.
        let kept = |list: &[TextPart]| list.iter().filter(|p| !matches!(p, TextPart::Chars(_))).count();
        assert_eq!(kept(&out), kept(&parts));
    }
}

#[test]
fn a_match_is_left_when_it_touches_a_field_and_the_walk_over_the_fields_is_in_order() {
    let fields = [(5, 7), (12, 13)];
    let mut fi = 0;
    let left: Vec<bool> =
        [(0, 4), (4, 6), (7, 12), (12, 14), (14, 20), (20, 22)].iter().map(|&(s, e)| touches_field(&fields, &mut fi, s, e)).collect();
    assert_eq!(left, [false, true, false, true, false, false]);
}

/// One Replace All over the names of shapes at three levels: the top of page 1, the members of a group on it, and the top of page 2. At each
/// level the first shape the call gives a name keeps it and a later one it would give the same name is left as not allowed, while the same name
/// at another level, or on another page, is given. The names a plan has given are looked up by their level, whatever order the levels hold.
#[test]
fn a_replace_all_gives_each_name_once_at_each_level_of_each_page() {
    let named = |id: u32, name: &str| ShapeBuilder::new(id).named(name, name);
    let group = named(3, "Box").group().child(named(4, "Gate1")).child(named(5, "Ga1te"));
    let mut doc = DocBuilder::new()
        .page(1, PageBuilder::new().shape(named(1, "Gate1")).shape(named(2, "1Gate")).shape(group))
        .page(2, PageBuilder::new().shape(named(1, "1Gate")))
        .build();
    let pattern = Pattern::parse("1", true, false).unwrap();
    let names = Within { name: true, text: false, data: false, user: false };
    let done = replace(&mut doc, &Scope::All, &pattern, "", names, None).unwrap();
    assert_eq!((done.replaced, done.shapes, done.skipped_total), (3, 3, 2), "{done:?}");
    assert_eq!(done.pages, [1, 2]);
    let left: Vec<(u32, u32, Why)> = done.skipped.iter().map(|s| (s.spot.page, s.spot.id, s.why)).collect();
    assert_eq!(left, [(1, 2, Why::NotAllowed), (1, 5, Why::NotAllowed)]);
    let name_of = |page: u32, id: u32| {
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        doc.shape(&at).unwrap().name.as_deref().map(str::to_owned)
    };
    let expected = [(1, 1, "Gate"), (1, 2, "1Gate"), (1, 3, "Box"), (1, 4, "Gate"), (1, 5, "Ga1te"), (2, 1, "Gate")];
    for (page, id, name) in expected {
        assert_eq!(name_of(page, id).as_deref(), Some(name), "shape {id} of page {page}");
    }
}

#[test]
fn a_planned_place_and_a_planned_match_hold_no_more_than_the_plan_charges_for_them() {
    let place = std::mem::size_of::<PlacePlan>();
    assert!(place as u64 <= PLACE_BYTES, "a planned place is {place} bytes and {PLACE_BYTES} are charged");
    let entry = std::mem::size_of::<(usize, usize)>();
    assert!(entry as u64 <= MATCH_BYTES, "a planned match is {entry} bytes and {MATCH_BYTES} are charged");
}
