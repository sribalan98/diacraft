use super::fixtures::no_palette;
use super::*;
use crate::write::elements;
use diacraft_doc::{Cell, CellName, Section, Value};

pub(super) fn view(chars: &str) -> View {
    View { chars: chars.to_owned(), ..View::default() }
}

fn lists(old: &[&str], new: &[&str]) -> Vec<Step> {
    let (a, b): (Vec<View>, Vec<View>) = (old.iter().map(|s| view(s)).collect(), new.iter().map(|s| view(s)).collect());
    plan(&a, &b, &mut 0)
}

#[test]
fn paragraphs_of_one_count_pair_by_place_and_the_alike_are_kept() {
    assert_eq!(lists(&["a", "b"], &["a", "c"]), [Step::Keep { old: 0, new: 0 }, Step::Edit { old: 1, new: 1 }]);
    assert_eq!(lists(&["a"], &["a"]), [Step::Keep { old: 0, new: 0 }]);
}

#[test]
fn a_paragraph_added_or_taken_away_leaves_the_others_kept() {
    // One added in the middle: the head and the tail are kept and the new one inserted.
    assert_eq!(lists(&["a", "c"], &["a", "b", "c"]), [Step::Keep { old: 0, new: 0 }, Step::Insert { new: 1 }, Step::Keep { old: 1, new: 2 }]);
    // One taken away.
    assert_eq!(lists(&["a", "b", "c"], &["a", "c"]), [Step::Keep { old: 0, new: 0 }, Step::Remove { old: 1 }, Step::Keep { old: 2, new: 1 }]);
    // One more at the end, and at the start.
    assert_eq!(lists(&["a"], &["a", "b"]), [Step::Keep { old: 0, new: 0 }, Step::Insert { new: 1 }]);
    assert_eq!(lists(&["a"], &["b", "a"]), [Step::Insert { new: 0 }, Step::Keep { old: 0, new: 1 }]);
    // A paragraph split in two: the first of the two takes the old one's place, the other is inserted.
    let split = lists(&["ab", "x"], &["a", "b", "x"]);
    assert_eq!(split, [Step::Edit { old: 0, new: 0 }, Step::Insert { new: 1 }, Step::Keep { old: 1, new: 2 }]);
    // Two paragraphs joined.
    let joined = lists(&["a", "b", "x"], &["ab", "x"]);
    assert_eq!(joined, [Step::Edit { old: 0, new: 0 }, Step::Remove { old: 1 }, Step::Keep { old: 2, new: 1 }]);
}

/// What follows a paragraph put in is never an edited paragraph: the paragraphs of a gap are paired by place first and what is left over is inserted, so the next
/// paragraph of the file that a step keeps or edits after an insertion is a kept one. `text`'s mark of the paragraphs beside an insertion (`near_inserted`, which keeps a
/// style from being edited where it stands under a paragraph put in beside it) is therefore read for the paragraph before an insertion only: the one after it is never
/// rewritten, and no hand deletion of its mark can show. Checked for every pair of lists of up to four paragraphs of three kinds; if the plan ever puts an insertion
/// before an edit, this fails, and the case of that mark for the paragraph after needs its own test.
#[test]
fn a_paragraph_put_in_is_never_followed_by_an_edited_one() {
    let alphabet = ["a", "b", "c"];
    let mut all: Vec<Vec<&str>> = vec![Vec::new()];
    let mut from = 0;
    for _ in 0..4 {
        let to = all.len();
        for k in from..to {
            for letter in alphabet {
                let mut longer = all[k].clone();
                longer.push(letter);
                all.push(longer);
            }
        }
        from = to;
    }
    assert_eq!(all.len(), 121, "every list of up to four of three kinds");
    let mut insertions = 0usize;
    for old in &all {
        for new in &all {
            let steps = lists(old, new);
            for (i, step) in steps.iter().enumerate() {
                if matches!(step, Step::Insert { .. }) {
                    insertions += 1;
                    let next = steps[i + 1..].iter().find(|s| matches!(s, Step::Keep { .. } | Step::Edit { .. }));
                    assert!(!matches!(next, Some(Step::Edit { .. })), "{old:?} -> {new:?}: {steps:?}");
                }
            }
        }
    }
    assert!(insertions > 1_000, "the check met many insertions: {insertions}");
}

#[test]
fn an_insertion_with_an_edit_elsewhere_keeps_the_paragraphs_between() {
    // `b` retyped and one inserted after `d`: the middle holds `b c d e` against `B c d X e`, and `c`, `d` are kept by their characters.
    let steps = lists(&["a", "b", "c", "d", "e"], &["a", "B", "c", "d", "X", "e"]);
    assert!(steps.contains(&Step::Keep { old: 2, new: 2 }) && steps.contains(&Step::Keep { old: 3, new: 3 }), "{steps:?}");
    assert!(steps.contains(&Step::Edit { old: 1, new: 1 }) && steps.contains(&Step::Insert { new: 4 }), "{steps:?}");
    // Every paragraph of each list is in the plan once, in order.
    let (mut olds, mut news) = (Vec::new(), Vec::new());
    for s in &steps {
        match *s {
            Step::Keep { old, new } | Step::Edit { old, new } => {
                olds.push(old);
                news.push(new);
            }
            Step::Insert { new } => news.push(new),
            Step::Remove { old } => olds.push(old),
        }
    }
    assert_eq!(olds, [0, 1, 2, 3, 4]);
    assert_eq!(news, [0, 1, 2, 3, 4, 5]);
}

pub(super) fn number(x: f64) -> Cell {
    Cell::constant(Value::from_number(x).unwrap())
}

pub(super) fn words(s: &str) -> Cell {
    Cell::constant(Value::from_text(s))
}

pub(super) fn row(cells: &[(&str, Cell)]) -> Row {
    let mut row = Row { ix: Some(0), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    row
}

/// The colour of index 3, and nothing else.
pub(super) fn palette(index: i64) -> Option<String> {
    (index == 3).then(|| "#00FF00".to_owned())
}

/// A palette that has every index (so that only the writer's own check of an index is tested).
fn any_index(_: i64) -> Option<String> {
    Some("#112233".to_owned())
}

pub(super) fn shown(props: &Props) -> Vec<String> {
    props
        .ops
        .iter()
        .map(|o| {
            let value = match &o.val {
                Val::Text(t) => t.clone(),
                Val::Length(x) => format!("{x}in"),
                Val::Remove => "-".to_owned(),
            };
            format!("{:?}.{}={value}", o.ns, o.local)
        })
        .collect()
}

/// What a row of a paragraph (`paragraph`) or a run makes of the cells, as `Ns.attribute=value` in the order of the cells, or the refusal.
fn made(paragraph: bool, cells: &[(&str, Cell)]) -> Result<Vec<String>, &'static str> {
    row_props(&row(cells), paragraph, &palette).map(|p| p.map(|p| shown(&p)).unwrap_or_default())
}

pub(super) fn one(paragraph: bool, name: &str, cell: Cell) -> Result<Vec<String>, &'static str> {
    made(paragraph, &[(name, cell)])
}

#[test]
fn a_complex_script_size_at_the_value_nothing_gives_is_no_attribute_and_another_is_refused() {
    // The root style of a new drawing states -1 (a share of the size: the same), and the rows the engine makes hold what the root's row 0 holds.
    assert_eq!(one(false, "ComplexScriptSize", number(-1.0)).unwrap(), Vec::<String>::new());
    assert_eq!(one(false, "ComplexScriptSize", number(-0.5)), Err(WORDS_RUN_CELL));
    assert_eq!(one(false, "ComplexScriptSize", number(0.2)), Err(WORDS_RUN_CELL));
    // The other cell that has no attribute is refused at any value, as it was.
    assert_eq!(one(false, "ColorTrans", number(0.0)), Err(WORDS_RUN_CELL));
    assert_eq!(one(true, "TextPosAfterBullet", number(0.0)), Err(WORDS_PARAGRAPH_CELL));
}

/// What the cells of a list's row make of its bullet, or the refusal.
fn list_of(cells: &[(&str, Cell)]) -> Result<ListSpec, &'static str> {
    let props = row_props(&row(cells), true, &palette)?.unwrap();
    Ok(props.list.clone().expect("a row that has a bullet is a list's"))
}

#[test]
fn a_list_row_names_its_bullet_by_the_table_or_by_its_own_text_and_refuses_what_is_neither() {
    // The table: the numbers 1 to 7 (whole), and nothing else.
    for (n, ch) in BULLETS.iter().enumerate() {
        assert_eq!(list_of(&[("Bullet", number((n + 1) as f64))]).unwrap().bullet, ch.to_string(), "{n}");
    }
    for bad in [2.5, 1.5, 0.5, 7.5, 8.0, 9.0, 100.0, -1.0, -2.0] {
        assert_eq!(list_of(&[("Bullet", number(bad))]), Err(WORDS_VALUE), "{bad}");
    }
    // A text of the file's own wins over the table, and an empty one is none (the table's character is used).
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletStr", words("-"))]).unwrap().bullet, "-");
    assert_eq!(list_of(&[("Bullet", number(2.0)), ("BulletStr", words(""))]).unwrap().bullet, "\u{25C6}");
    assert_eq!(list_of(&[("Bullet", number(9.0)), ("BulletStr", words("+"))]).unwrap().bullet, "+");
    assert_eq!(list_of(&[("Bullet", number(9.0)), ("BulletStr", words(""))]), Err(WORDS_VALUE));
    // The size: a length, never a negative one, and zero is as the file says it; a face that is blank is none.
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", number(0.0))]).unwrap().size, Some(0.0));
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", number(0.125))]).unwrap().size, Some(0.125));
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", number(-0.125))]), Err(WORDS_VALUE));
    // `-1` is "same size" (the cell's default): a level that states no size.
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", number(-1.0))]).unwrap().size, None);
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", number(-1.5))]), Err(WORDS_VALUE));
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFontSize", words("big"))]), Err(WORDS_VALUE));
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFont", words("  "))]).unwrap().font, None);
    assert_eq!(list_of(&[("Bullet", number(1.0)), ("BulletFont", words("Symbol"))]).unwrap().font.as_deref(), Some("Symbol"));
}

#[test]
fn a_character_row_is_the_attributes_the_specification_gives_its_cells() {
    assert_eq!(one(false, "Size", number(0.25)).unwrap(), ["Fo.font-size=18pt"]);
    assert!(one(false, "Size", number(-0.1)).is_err() && one(false, "Size", words("big")).is_err());
    let style = |bits: f64| one(false, "Style", number(bits)).unwrap();
    assert_eq!(
        style(1.0),
        [
            "Fo.font-weight=bold",
            "Fo.font-style=normal",
            "Fo.font-variant=normal",
            "Style.font-weight-complex=normal",
            "Style.font-style-complex=normal",
            "Style.text-underline-style=none"
        ]
    );
    assert_eq!(
        style(62.0),
        [
            "Fo.font-weight=normal",
            "Fo.font-style=italic",
            "Fo.font-variant=small-caps",
            "Style.font-weight-complex=bold",
            "Style.font-style-complex=italic",
            "Style.text-underline-style=solid",
            "Style.text-underline-type=single"
        ]
    );
    for bad in [64.0, -1.0, 1.5] {
        assert!(one(false, "Style", number(bad)).is_err(), "{bad}");
    }
    assert_eq!(style(63.0).len(), 7);
    // The underline, the strike-through and the overline come from their own cells, whatever the bits of `Style` say of the underline.
    assert_eq!(one(false, "DblUnderline", number(1.0)).unwrap(), ["Style.text-underline-style=solid", "Style.text-underline-type=double"]);
    assert_eq!(one(false, "DblUnderline", number(0.0)).unwrap(), ["Style.text-underline-style=none"]);
    assert_eq!(made(false, &[("Style", number(4.0)), ("DblUnderline", number(1.0))]).unwrap().iter().filter(|s| s.contains("double")).count(), 1);
    assert_eq!(one(false, "Strikethru", number(1.0)).unwrap(), ["Style.text-line-through-style=solid", "Style.text-line-through-type=single"]);
    assert_eq!(one(false, "Strikethru", number(0.0)).unwrap(), ["Style.text-line-through-style=none"]);
    assert_eq!(
        one(false, "DoubleStrikethrough", number(1.0)).unwrap(),
        ["Style.text-line-through-style=solid", "Style.text-line-through-type=double"]
    );
    assert_eq!(
        made(false, &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(1.0))]).unwrap(),
        ["Style.text-line-through-style=solid", "Style.text-line-through-type=double"]
    );
    assert_eq!(one(false, "Overline", number(1.0)).unwrap(), ["Style.text-overline-style=solid"]);
    assert_eq!(one(false, "Overline", number(0.0)).unwrap(), ["Style.text-overline-style=none"]);
    for cell in ["DblUnderline", "Strikethru", "DoubleStrikethrough", "Overline"] {
        assert!(one(false, cell, number(2.0)).is_err() && one(false, cell, words("on")).is_err(), "{cell}");
    }
}

#[test]
fn a_colour_is_seven_characters_with_a_hash_or_an_index_of_the_palette_that_names_one() {
    let colour = |cell: Cell, palette: &dyn Fn(i64) -> Option<String>| {
        row_props(&row(&[("Color", cell)]), false, palette).map(|p| p.map(|p| shown(&p)).unwrap_or_default())
    };
    assert_eq!(colour(words("#FF00aa"), &palette).unwrap(), ["Fo.color=#ff00aa"]);
    assert_eq!(colour(words("#abcdef"), &no_palette).unwrap(), ["Fo.color=#abcdef"]);
    for bad in ["#12345", "#12345g", "#1234567", "#", "", "red", "#12 456"] {
        assert!(colour(words(bad), &any_index).is_err(), "{bad:?} is no colour");
    }
    // Seven digits with no hash are the index they say, not a colour.
    assert!(colour(words("1234567"), &no_palette).is_err());
    // An index: the palette's colour, lower case; an index it has not, a fraction, and one past a billion are refused.
    assert_eq!(colour(number(3.0), &palette).unwrap(), ["Fo.color=#00ff00"]);
    assert!(colour(number(4.0), &palette).is_err());
    assert_eq!(colour(number(5.0), &any_index).unwrap(), ["Fo.color=#112233"]);
    assert_eq!(colour(number(0.0), &any_index).unwrap(), ["Fo.color=#112233"]);
    assert_eq!(colour(number(-5.0), &any_index).unwrap(), ["Fo.color=#112233"]);
    assert_eq!(colour(number(999_999_999.0), &any_index).unwrap(), ["Fo.color=#112233"]);
    assert!(colour(number(1.5), &any_index).is_err());
    // What the palette hands over is held to the schema's form: no hash, a short or a long colour, and a name are no colour
    // (`Rgba::hex` gives six digits and no hash, and the writer must not write them as they come).
    for bad in ["112233", "#1122", "#11223344", "red", "#11223g", ""] {
        let given = |_: i64| Some(bad.to_owned());
        assert!(colour(number(5.0), &given).is_err(), "{bad:?} from the palette is no colour");
    }
    let upper = |_: i64| Some("#AABBCC".to_owned());
    assert_eq!(colour(number(5.0), &upper).unwrap(), ["Fo.color=#aabbcc"]);
    assert!(colour(number(1e9), &any_index).is_err() && colour(number(-1e9), &any_index).is_err());
}

/// A sheet whose `Character` rows are `character` and whose `Paragraph` rows are `paragraph`, each `(IX, cells)`.
pub(super) fn sheet(character: &[(u32, &[(&str, f64)])], paragraph: &[(u32, &[(&str, f64)])]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, rows) in [("Character", character), ("Paragraph", paragraph)] {
        let mut section = Section::new(name, None);
        for (ix, cells) in rows.iter() {
            let cells: Vec<(&str, Cell)> = cells.iter().map(|(n, v)| (*n, number(*v))).collect();
            section.rows.push(Arc::new(Row { ix: Some(*ix), ..row(&cells) }));
        }
        sheet.sections.push(Arc::new(section));
    }
    sheet
}

/// The views of a text of `parts` over `sheet`, and the steps they took.
pub(super) fn viewed(sheet: &Sheet, parts: Vec<TextPart>) -> (Result<Vec<View>, &'static str>, u64) {
    let (mut counted, mut work) = (0u64, 0u64);
    let (mut characters, mut paragraphs) = (Rows::of(sheet, false, &palette, &mut counted), Rows::of(sheet, true, &palette, &mut counted));
    let text = Arc::new(Text { parts, ..Default::default() });
    let out = views(Some(&text), &mut characters, &mut paragraphs, &mut work);
    (out, work)
}

pub(super) fn plain(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

#[test]
fn the_views_of_a_text_are_counted_as_they_are_made_and_the_size_is_held_to_the_cap() {
    let none = sheet(&[], &[]);
    // A step for each part, and for each paragraph one and one for each of its runs.
    let (out, steps) = viewed(&none, vec![plain("ab\ncd")]);
    assert_eq!(out.unwrap().len(), 2);
    assert_eq!(steps, 1 + 2 + 2);
    let (out, steps) = viewed(&none, vec![plain("\n")]);
    assert_eq!(out.unwrap().len(), 2);
    assert_eq!(steps, 1 + 1 + 1, "two empty paragraphs hold no run, and cost one step each");
    // The cap is on the bytes: the most is held, one more is not.
    let most = super::super::text::MOST_EDITED_TEXT;
    let (out, _) = viewed(&none, vec![plain(&"x".repeat(most))]);
    assert_eq!(out.unwrap()[0].chars.len(), most);
    let (out, _) = viewed(&none, vec![plain(&"x".repeat(most + 1))]);
    assert!(out.is_err());
    // A field's shown text is among the paragraph's characters, and a part that is no text or marker (a tab stop marker) is refused.
    let (out, _) = viewed(&none, vec![plain("a "), TextPart::Fld { ix: 0, text: Arc::from("x") }, plain(" b")]);
    assert_eq!(out.unwrap()[0].chars, "a x b");
    let (out, _) = viewed(&none, vec![TextPart::Tp(0)]);
    assert!(out.is_err());
}

#[test]
fn the_first_paragraph_of_the_file_that_is_not_kept_at_the_head_can_still_be_matched() {
    // `x` is the file's first paragraph (the head holds none of the two lists' paragraphs), and the model has it after a new one.
    assert_eq!(lists(&["x", "y"], &["z", "x", "w"]), [Step::Insert { new: 0 }, Step::Keep { old: 0, new: 1 }, Step::Edit { old: 1, new: 2 }]);
}

#[test]
fn a_match_never_goes_back_over_one_that_was_made() {
    // `a` is matched at its place in the file, and `b`, which the file holds before it, is not matched after it: the two lists are walked once, in order.
    assert_eq!(
        lists(&["p", "b", "a", "q"], &["z", "a", "b", "w", "v"]),
        [
            Step::Edit { old: 0, new: 0 },
            Step::Remove { old: 1 },
            Step::Keep { old: 2, new: 1 },
            Step::Edit { old: 3, new: 2 },
            Step::Insert { new: 3 },
            Step::Insert { new: 4 }
        ]
    );
}

/// The attributes and faces a row's groups change into the ones of another row, as `Ns.attribute=value` (a removal as `-`) and the faces' local names.
fn changed(old: &[(&str, Cell)], new: &[(&str, Cell)], paragraph: bool) -> (Vec<String>, Vec<&'static str>) {
    // A row with no cell is no row: the model has none, and no group.
    let props = |cells: &[(&str, Cell)]| {
        row_props(&row(cells), paragraph, &palette).unwrap().unwrap_or_else(|| {
            Arc::new(Props { key: String::new(), ops: Vec::new(), faces: Vec::new(), bullet: false, list: None, parts: Vec::new() })
        })
    };
    let (ops, faces) = changes(&props(old), &props(new));
    let shown = ops
        .iter()
        .map(|o| {
            let value = match &o.val {
                Val::Text(t) => t.clone(),
                Val::Length(x) => format!("{x}in"),
                Val::Remove => "-".to_owned(),
            };
            format!("{}{:?}.{}={value}", o.prop, o.ns, o.local)
        })
        .collect();
    (shown, faces.iter().map(|(l, _)| *l).collect())
}

#[test]
fn a_group_of_cells_that_is_the_same_in_both_rows_is_left_as_the_file_has_it() {
    let base = [("Size", number(0.25)), ("Style", number(5.0)), ("Case", number(1.0)), ("Pos", number(1.0)), ("Color", words("#00ff00"))];
    // The same row: nothing is written, and nothing is taken out.
    assert_eq!(changed(&base, &base, false), (Vec::new(), Vec::new()));
    // One cell changed: its attributes are written, and no other group's.
    let with =
        |name: &str, v: Cell| -> Vec<(&str, Cell)> { base.iter().map(|(n, c)| if *n == name { (*n, v.clone()) } else { (*n, c.clone()) }).collect() };
    assert_eq!(changed(&base, &with("Size", number(0.5)), false).0, ["2Fo.font-size=36pt"]);
    assert_eq!(changed(&base, &with("Case", number(2.0)), false).0, ["2Fo.text-transform=capitalize"]);
    assert_eq!(changed(&base, &with("Pos", number(2.0)), false).0, ["2Style.text-position=sub"]);
    assert_eq!(changed(&base, &with("Color", words("#ff0000")), false).0, ["2Fo.color=#ff0000"]);
    // The bits of `Style` but the underline's are the style's group: a bold edit leaves the underline's group alone.
    let bold = changed(&base, &with("Style", number(4.0)), false).0;
    assert_eq!(
        bold,
        [
            "2Fo.font-weight=normal",
            "2Fo.font-style=normal",
            "2Fo.font-variant=normal",
            "2Style.font-weight-complex=normal",
            "2Style.font-style-complex=normal"
        ]
    );
    // The underline's bit is the underline's group alone: the style's group is left, the underline is written and the colour and the width it does not write go.
    let underline = changed(&base, &with("Style", number(1.0)), false).0;
    assert_eq!(
        underline,
        ["2Style.text-underline-style=none", "2Style.text-underline-type=-", "2Style.text-underline-color=-", "2Style.text-underline-width=-"]
    );
}

#[test]
fn a_group_that_goes_takes_what_it_owns_out_and_one_that_comes_writes_its_attributes() {
    let base = [("Size", number(0.25)), ("Case", number(1.0))];
    assert_eq!(changed(&base, &[("Size", number(0.25))], false).0, ["2Fo.text-transform=-"]);
    assert_eq!(changed(&[("Size", number(0.25))], &base, false).0, ["2Fo.text-transform=uppercase"]);
    // A row with no cell at all is no row: every group of the other goes.
    let mut gone = changed(&base, &[], false).0;
    gone.sort();
    assert_eq!(gone, ["2Fo.font-size=-", "2Fo.text-transform=-"]);
    // The line height's two companions go with it, and the alignment's last-line word goes when it is not written.
    let (ops, _) = changed(&[("SpLine", number(-1.5))], &[("SpLine", number(-2.0))], true);
    assert_eq!(ops, ["1Fo.line-height=200%", "1Style.line-spacing=-", "1Style.line-height-at-least=-"]);
    let (ops, _) = changed(&[("HorzAlign", number(4.0))], &[("HorzAlign", number(1.0))], true);
    assert_eq!(ops, ["1Fo.text-align=center", "1Fo.text-align-last=-"]);
    let (ops, _) = changed(&[("HorzAlign", number(1.0))], &[("HorzAlign", number(4.0))], true);
    assert_eq!(ops, ["1Fo.text-align=justify", "1Fo.text-align-last=justify"]);
    // Each of the other paragraph cells is its own group, on the paragraph's properties.
    for (cell, local) in [
        ("IndLeft", "margin-left"),
        ("IndRight", "margin-right"),
        ("IndFirst", "text-indent"),
        ("SpBefore", "margin-top"),
        ("SpAfter", "margin-bottom"),
    ] {
        assert_eq!(changed(&[(cell, number(0.1))], &[(cell, number(0.2))], true).0, [format!("1Fo.{local}=0.2in")], "{cell}");
    }
    assert_eq!(changed(&[("Flags", number(0.0))], &[("Flags", number(1.0))], true).0, ["1Style.writing-mode=rl-tb"]);
}

#[test]
fn a_face_changed_is_named_and_takes_its_family_attribute_out_and_a_face_that_goes_takes_both() {
    let (ops, faces) = changed(&[("Font", words("Arial"))], &[("Font", words("Mono"))], false);
    assert_eq!((ops, faces), (vec!["2Fo.font-family=-".to_owned()], vec!["font-name"]));
    let (ops, faces) = changed(&[("AsianFont", words("A"))], &[("AsianFont", words("B"))], false);
    assert_eq!((ops, faces), (vec!["2Style.font-family-asian=-".to_owned()], vec!["font-name-asian"]));
    let (ops, faces) = changed(&[("ComplexScriptFont", words("A"))], &[("ComplexScriptFont", words("B"))], false);
    assert_eq!((ops, faces), (vec!["2Style.font-family-complex=-".to_owned()], vec!["font-name-complex"]));
    // The document's own face (the number 0) names none: both attributes go.
    let (ops, faces) = changed(&[("Font", words("Arial"))], &[("Font", number(0.0))], false);
    assert_eq!((ops, faces), (vec!["2Style.font-name=-".to_owned(), "2Fo.font-family=-".to_owned()], Vec::new()));
    // The same family is no change.
    assert_eq!(changed(&[("Font", words("Arial"))], &[("Font", words("Arial"))], false), (Vec::new(), Vec::new()));
}

#[test]
fn the_strike_through_and_the_overline_are_groups_that_take_their_colours_and_widths_with_them() {
    let (ops, _) = changed(&[("Strikethru", number(1.0))], &[("Strikethru", number(0.0))], false);
    assert_eq!(
        ops,
        [
            "2Style.text-line-through-style=none",
            "2Style.text-line-through-type=-",
            "2Style.text-line-through-color=-",
            "2Style.text-line-through-width=-"
        ]
    );
    let (ops, _) = changed(&[("Overline", number(0.0))], &[("Overline", number(1.0))], false);
    assert_eq!(ops, ["2Style.text-overline-style=solid", "2Style.text-overline-color=-", "2Style.text-overline-width=-"]);
    // The double strike-through is the same group as the single one.
    let (ops, _) = changed(&[("Strikethru", number(1.0))], &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(1.0))], false);
    assert_eq!(
        ops,
        [
            "2Style.text-line-through-style=solid",
            "2Style.text-line-through-type=double",
            "2Style.text-line-through-color=-",
            "2Style.text-line-through-width=-"
        ]
    );
    // The double underline is the underline's group, with the underline's bit of `Style`.
    let (ops, _) = changed(&[("DblUnderline", number(0.0))], &[("DblUnderline", number(1.0))], false);
    assert_eq!(
        ops,
        ["2Style.text-underline-style=solid", "2Style.text-underline-type=double", "2Style.text-underline-color=-", "2Style.text-underline-width=-"]
    );
}

#[test]
fn every_group_a_row_makes_owns_the_attributes_it_writes_and_no_other_group_does() {
    // A row with every cell: each op of each part is among what the part's group owns, and no attribute is owned by two groups.
    let all = row_props(
        &row(&[
            ("Size", number(0.25)),
            ("Style", number(63.0)),
            ("DblUnderline", number(1.0)),
            ("Strikethru", number(1.0)),
            ("Overline", number(1.0)),
            ("Case", number(1.0)),
            ("Pos", number(1.0)),
            ("Color", words("#00ff00")),
            ("Letterspace", number(0.01)),
            ("FontScale", number(1.5)),
            ("Font", words("A")),
            ("AsianFont", words("B")),
            ("ComplexScriptFont", words("C")),
        ]),
        false,
        &palette,
    )
    .unwrap()
    .unwrap();
    let paragraph = row_props(
        &row(&[
            ("HorzAlign", number(4.0)),
            ("Flags", number(1.0)),
            ("IndLeft", number(0.1)),
            ("IndRight", number(0.1)),
            ("IndFirst", number(0.1)),
            ("SpBefore", number(0.1)),
            ("SpAfter", number(0.1)),
            ("SpLine", number(-1.5)),
        ]),
        true,
        &palette,
    )
    .unwrap()
    .unwrap();
    let mut seen: Vec<(Ns, &str)> = Vec::new();
    for props in [&all, &paragraph] {
        for part in &props.parts {
            let owned = owned(part.id);
            assert!(!owned.is_empty(), "{}", part.id);
            for o in &part.ops {
                assert!(owned.contains(&(o.ns, o.local)), "{} writes {:?}.{}, which it does not own", part.id, o.ns, o.local);
                assert_eq!(o.prop, if std::ptr::eq(props, &paragraph) { 1 } else { 2 }, "{}", part.id);
            }
            for (local, _) in &part.faces {
                assert!(owned.contains(&(Ns::Style, *local)), "{} names {local}", part.id);
            }
            for a in owned {
                assert!(!seen.contains(a), "{a:?} is owned twice");
                seen.push(*a);
            }
        }
    }
    // Every attribute the groups own is on the ownership table, so that the writer may take it out and write it (`own::TABLE`).
    for (ns, local) in &seen {
        let prefix = match ns {
            Ns::Fo => "fo",
            Ns::Style => "style",
            other => panic!("{other:?}"),
        };
        assert!(elements::own::owns(&format!("{prefix}:{local}")).is_some(), "{prefix}:{local} is not on the ownership table");
    }
    // The flattened attributes of a row are those of its parts, in order.
    let flat: Vec<&Op> = all.parts.iter().flat_map(|p| p.ops.iter()).collect();
    assert_eq!(flat, all.ops.iter().collect::<Vec<_>>());
    assert_eq!(all.faces.len(), 3);
}

#[test]
fn a_list_s_indents_are_groups_that_write_nothing() {
    let props = row_props(&row(&[("Bullet", number(1.0)), ("IndLeft", number(0.5)), ("IndFirst", number(-0.25))]), true, &palette).unwrap().unwrap();
    let mut ids: Vec<(&str, usize)> = props.parts.iter().map(|p| (p.id, p.ops.len())).collect();
    ids.sort();
    assert_eq!(ids, [("IndFirst", 0), ("IndLeft", 0)]);
    // Each group is its own cell's: the cell's value is what its group tells another by.
    let sig = |id: &str| props.parts.iter().find(|p| p.id == id).map(|p| p.sig.clone());
    assert_eq!(sig("IndLeft").as_deref(), Some("0.5|"));
    assert_eq!(sig("IndFirst").as_deref(), Some("-0.25|"));
}
