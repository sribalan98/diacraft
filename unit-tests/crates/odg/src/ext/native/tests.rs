use super::*;
use diacraft_doc::{CellExtra, Links, Row};

const NATIVE: Native<'static> = Native {
    frame: Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.0, h: 1.0, angle: 0.0, flip: (false, false) },
    style: &[],
    alt: None,
    geometry: true,
    outline_sections: 1,
    picture: false,
    connection: true,
    connector: false,
    object: false,
    route: None,
    glued: [false, false],
    text: "",
    text_native: false,
    format: None,
    picture_bytes: None,
    expected: ShapeType::Unspecified,
    name: None,
    layer: None,
    outline: None,
    display: None,
};

/// [`tier2_with`] for a shape with no markers.
fn tier2(shape: &Shape, n: &Native<'_>, referenced: bool) -> Tier2 {
    tier2_with(shape, n, referenced, &[])
}

fn cell(formula: Option<&str>, value: &str) -> Cell {
    Cell::read(formula, Some(value), Some("IN"), None, &mut 1_000)
}

fn with_extra(mut c: Cell) -> Cell {
    c.extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() }));
    c
}

fn key(name: &str, ix: Option<u32>) -> SectionKey {
    SectionKey::new(name, ix)
}

fn put(shape: &mut Shape, name: &str, formula: Option<&str>, value: &str) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell(formula, value));
}

fn push_section(shape: &mut Shape, section: Section) {
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
}

fn has_section(sections: &[Arc<Section>], name: &str) -> bool {
    sections.iter().any(|s| s.name.as_str() == name)
}

/// A rectangle as the writer writes one and the reader gives it back: tier 2 holds nothing of it.
fn two_d() -> (Shape, Native<'static>) {
    let mut s = Shape::new(1);
    for (name, formula, value) in [
        ("Width", None, "2"),
        ("Height", None, "1"),
        ("LocPinX", Some("Width*0.5"), "1"),
        ("LocPinY", Some("Height*0.5"), "0.5"),
        ("PinX", None, "1"),
        ("PinY", None, "0.5"),
    ] {
        put(&mut s, name, formula, value);
    }
    push_section(&mut s, Section::new("Geometry", Some(0)));
    push_section(&mut s, Section::new("Connection", None));
    (s, NATIVE)
}

/// A line (or, with `connector`, a connector) from (0, 0) to (1, 0) as the writer writes one.
fn one_d(connector: bool) -> (Shape, Native<'static>) {
    let mut s = Shape::new(1);
    for (name, formula, value) in [
        ("BeginX", None, "0"),
        ("BeginY", None, "0"),
        ("EndX", None, "1"),
        ("EndY", None, "0"),
        ("Width", Some("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"), "1"),
        ("Height", None, "0"),
        ("Angle", Some("ATAN2(EndY-BeginY,EndX-BeginX)"), "0"),
        ("PinX", Some("(BeginX+EndX)/2"), "0.5"),
        ("PinY", Some("(BeginY+EndY)/2"), "0"),
        ("LocPinX", Some("Width*0.5"), "0.5"),
        ("LocPinY", Some("Height*0.5"), "0"),
    ] {
        put(&mut s, name, formula, value);
    }
    push_section(&mut s, Section::new("Geometry", Some(0)));
    // The four standard rows the reader gives every shape, a segment too: written natively, as a rectangle's are.
    push_section(&mut s, Section::new("Connection", None));
    if connector {
        let mut user = Section::new("User", None);
        user.rows.push(Arc::new(Row { name: Some(Arc::from("DiaCraftRoute")), ..Row::default() }));
        push_section(&mut s, user);
    }
    (s, Native { frame: Frame::OneD, connector, ..NATIVE })
}

fn gone_section(t: &Tier2, name: &str) -> bool {
    t.gone.contains(&Gone::Section(key(name, None)))
}

/// A cell with a number of its own and no more is what an end of a segment is; a formula, anything else of the cell's, no value and a value that is not a number
/// are none, whichever of the three conditions fails.
#[test]
fn a_plain_number_is_a_number_and_nothing_else_of_the_cell() {
    assert!(plain_number(Some(&cell(None, "1.5"))));
    assert!(!plain_number(None));
    assert!(!plain_number(Some(&cell(Some("1+1"), "2"))), "a formula");
    assert!(!plain_number(Some(&with_extra(cell(None, "1.5")))), "an extra");
    assert!(!plain_number(Some(&cell(None, "text"))), "not a number");
    assert!(!plain_number(Some(&Cell::new())), "no value");
}

/// A cell is a constant near a number when it holds no formula, nothing else of its own and a number within the writer's tolerance; each condition by itself
/// A constant cell with text or nodes of its own is not what the reader rebuilds, and the frame cells and the pin of a
/// shape would be judged rebuilt and the extra dropped by the save, which no read back of what is carried would see.
#[test]
fn a_constant_is_near_a_number_only_when_it_holds_nothing_else_of_its_own() {
    assert!(constant_near(Some(&cell(None, "2")), 2.0));
    assert!(constant_near(Some(&cell(None, "2.0000000000001")), 2.0), "within the tolerance");
    assert!(!constant_near(None, 2.0), "no cell");
    assert!(!constant_near(Some(&cell(Some("1+1"), "2")), 2.0), "a formula");
    assert!(!constant_near(Some(&with_extra(cell(None, "2"))), 2.0), "an extra");
    assert!(!constant_near(Some(&cell(None, "3")), 2.0), "another number");
    assert!(!constant_near(Some(&cell(None, "x")), 2.0), "no number");
    // The consequence: the width of a rectangle that holds text of its own is carried, and one that holds none is not.
    let (plain, native) = two_d();
    assert!(tier2(&plain, &native, false).cells.is_empty(), "a plain rectangle carries nothing");
    let (mut extra, native) = two_d();
    Arc::make_mut(&mut extra.sheet).cells.insert(CellName::new("Width"), with_extra(cell(None, "2")));
    assert!(tier2(&extra, &native, false).cells.contains_key("Width"), "a width with an extra is carried");
}

/// A style cell is reproduced when the cell holds no formula and nothing else of its own, and a colour when it is `#rrggbb` in lower case.
#[test]
fn a_style_cell_is_reproduced_when_it_is_plain_and_a_colour_when_it_is_in_lower_case() {
    for name in ["FillForegnd", "LineColor", "FillBkgnd"] {
        for good in ["#aabbcc", "#012345", "#ffffff"] {
            assert!(style_reproduced(name, &cell(None, good)), "{name} {good}");
        }
        for bad in ["#AABBCC", "#abc", "#aabbc", "aabbccd", "#aabbccd", "#aabbcg", "red", ""] {
            assert!(!style_reproduced(name, &cell(None, bad)), "{name} {bad:?}");
        }
    }
    assert!(style_reproduced("LineWeight", &cell(None, "anything")), "another name is not a colour");
    assert!(!style_reproduced("LineColor", &Cell::new()), "no value");
    assert!(!style_reproduced("LinePattern", &cell(Some("1+1"), "1")), "a formula");
    assert!(!style_reproduced("LinePattern", &with_extra(cell(None, "1"))), "an extra");
}

/// A cell holds exactly a formula of its own when it is a local formula of that text and holds nothing else of its own.
#[test]
fn a_cell_holds_exactly_a_formula_when_it_is_local_of_that_text_and_has_no_extra() {
    let f = cell(Some("Width*0.5"), "1");
    assert!(formula_is(Some(&f), "Width*0.5"));
    assert!(!formula_is(None, "Width*0.5"));
    assert!(!formula_is(Some(&f), "Height*0.5"), "another text");
    assert!(!formula_is(Some(&with_extra(f.clone())), "Width*0.5"), "an extra");
    assert!(!formula_is(Some(&cell(None, "1")), "Width*0.5"), "no formula");
    let inherited = Cell { formula: FormulaSlot::Inherit, ..cell(None, "1") };
    assert!(!formula_is(Some(&inherited), "Inh"), "the marker of an inherited formula is no formula of its own");
}

/// The stand-ins are unequal to any cell and section the model holds.
#[test]
fn the_stand_ins_are_not_equal_to_what_a_model_holds() {
    let u = unlike("PinX");
    assert_ne!(u, Cell::new());
    assert_eq!(u.raw.get("DiaCraftRebuild"), Some("PinX"));
    let s = unlike_section(&key("Geometry", Some(0)));
    assert_ne!(s, Section::new("Geometry", Some(0)));
    assert_eq!(s.raw.get("DiaCraftRebuild"), Some("1"));
}

/// A shape the writer writes natively has no tier 2: a rectangle, a line and a connector.
#[test]
fn a_shape_the_writer_writes_natively_carries_nothing() {
    for (shape, native) in [two_d(), one_d(false), one_d(true)] {
        assert_eq!(tier2(&shape, &native, false), Tier2::default(), "{:?}", native.frame);
    }
    // Only an id that is named by a formula of another shape keeps its `ID`.
    let (shape, native) = two_d();
    assert_eq!(tier2(&shape, &native, true).id, Some(1));
}

/// The links of the sheet are the model's.
#[test]
fn the_rebuilt_sheet_has_the_models_links() {
    let (mut s, n) = two_d();
    Arc::make_mut(&mut s.sheet).links = Links { line: Some(2), fill: Some(3), text: Some(4) };
    assert_eq!(rebuilt(&s, &n).links, s.sheet.links);
}

/// An end of a segment that is glued is rebuilt from the glue, whatever its cells hold; one that is not glued is its own and a formula in it is carried.
#[test]
fn a_glued_end_is_rebuilt_from_the_glue_and_a_free_end_with_a_formula_is_carried() {
    let (mut s, mut n) = one_d(true);
    for name in ["BeginX", "BeginY"] {
        put(&mut s, name, Some("Sheet.5!PinX"), "0");
    }
    n.glued = [true, false];
    let t = tier2(&s, &n, false);
    assert!(t.cells.is_empty(), "a glued end is the reader's: {:?}", t.cells.keys().collect::<Vec<_>>());
    n.glued = [false, false];
    let t = tier2(&s, &n, false);
    let names: Vec<&str> = t.cells.keys().map(CellName::as_str).collect();
    assert_eq!(names, ["BeginX", "BeginY"], "a free end holding a formula is carried");
}

/// The ends a member of a group carries are in the group's frame in the model and in the page's in the file: the copy for the attributes holds each carried end the number the
/// page has, keeps its formula and its unit, and leaves a cell that is no end, a cell that holds no number and a cell that is already the page's.
#[test]
fn carried_ends_are_given_the_values_the_page_has() {
    let (mut s, n) = one_d(true);
    let glue = "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)";
    put(&mut s, "BeginX", Some(glue), "1.5");
    put(&mut s, "BeginY", Some(glue), "1");
    put(&mut s, "EndX", Some("Width*2"), "abc");
    put(&mut s, "EndY", Some("Width*2"), "4");
    put(&mut s, "GlueType", None, "2");
    let t = tier2(&s, &n, false);
    let names: Vec<&str> = t.cells.keys().map(CellName::as_str).collect();
    assert_eq!(names, ["BeginX", "BeginY", "EndX", "EndY", "GlueType"], "the ends that hold formulas are carried");
    let on_page = with_ends_on_page(&t, &[(2.75, 1.0), (9.0, 5.0)]).expect("the begin and the end are not where the page has them");
    let value = |t: &Tier2, name: &str| t.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert_eq!(value(&on_page, "BeginX"), Some(2.75), "the page's x of the begin");
    assert_eq!(value(&on_page, "BeginY"), Some(1.0), "a value that is the page's already is left");
    assert_eq!(value(&on_page, "EndX"), None, "a text is no place");
    assert_eq!(value(&on_page, "EndY"), Some(5.0));
    assert_eq!(value(&on_page, "GlueType"), Some(2.0), "a cell that is no end is not moved");
    for name in ["BeginX", "EndY"] {
        let (was, now) = (t.cells.get(name).unwrap(), on_page.cells.get(name).unwrap());
        assert_eq!(
            (now.formula.text(), now.unit.as_deref()),
            (was.formula.text(), was.unit.as_deref()),
            "{name}: the formula and the unit are the model's"
        );
    }
    // The tier 2 the check compares is the model's, as it was.
    assert_eq!(value(&t, "BeginX"), Some(1.5));
    // A shape outside a group has the page for its frame: nothing differs.
    assert!(with_ends_on_page(&t, &[(1.5, 1.0), (0.0, 4.0)]).is_none());
    assert!(with_ends_on_page(&Tier2::default(), &[(1.0, 2.0), (3.0, 4.0)]).is_none(), "no carried end, no copy");
}

/// The connection section is the writer's four side middles only where it wrote them.
#[test]
fn a_connection_section_is_carried_unless_it_is_the_rebuilt_one() {
    // Written natively: not carried. Not written natively: the model's is carried.
    let (s, mut n) = two_d();
    assert!(!has_section(&tier2(&s, &n, false).sections, "Connection"));
    n.connection = false;
    assert!(has_section(&tier2(&s, &n, false).sections, "Connection"), "the writer wrote none, so the model's is carried");
    // The model holds none and the reader gives a rectangle four: it is gone. **A line and a connector too**: the reader gives every shape the four, a segment
    // included, and a segment with none came back with four.
    let (mut s, n) = two_d();
    Arc::make_mut(&mut s.sheet).sections.retain(|x| x.name.as_str() != "Connection");
    assert!(gone_section(&tier2(&s, &n, false), "Connection"), "a rectangle without one");
    for connector in [false, true] {
        let (mut s, n) = one_d(connector);
        assert!(!gone_section(&tier2(&s, &n, false), "Connection"), "a segment with the four (connector {connector})");
        Arc::make_mut(&mut s.sheet).sections.retain(|x| x.name.as_str() != "Connection");
        assert!(gone_section(&tier2(&s, &n, false), "Connection"), "a segment with none (connector {connector})");
        let n = Native { connection: false, ..n };
        assert!(
            gone_section(&tier2(&s, &n, false), "Connection"),
            "none written and none held is a section the rebuild would not give (connector {connector})"
        );
    }
}

/// A segment's outline is read back as rows through its points and no flag of the section's own, so a section that holds one
/// (`NoFill` 1, as a connector `connector.add` makes holds) is carried whole, and one that holds none is not (the flag was lost, and a bent connector given a fill would fill).
#[test]
fn a_segments_outline_that_holds_a_flag_of_its_own_is_carried() {
    for connector in [false, true] {
        let (mut s, n) = one_d(connector);
        assert!(!has_section(&tier2(&s, &n, false).sections, "Geometry"), "no flag (connector {connector})");
        let sheet = Arc::make_mut(&mut s.sheet);
        let outline = sheet.sections.iter_mut().find(|x| x.name.as_str() == "Geometry").unwrap();
        Arc::make_mut(outline).cells.insert(CellName::new("NoFill"), cell(None, "1"));
        assert!(has_section(&tier2(&s, &n, false).sections, "Geometry"), "NoFill 1 (connector {connector})");
    }
    // A rectangle's outline keeps what it holds: its rows are read back with its flags, so nothing is carried.
    let (mut s, n) = two_d();
    let sheet = Arc::make_mut(&mut s.sheet);
    let outline = sheet.sections.iter_mut().find(|x| x.name.as_str() == "Geometry").unwrap();
    Arc::make_mut(outline).cells.insert(CellName::new("NoFill"), cell(None, "1"));
    assert!(!has_section(&tier2(&s, &n, false).sections, "Geometry"));
}

/// A connector's user section is the route marker alone; any other row or a cell of the section's own is carried, and a connector that lacks it has it gone.
#[test]
fn a_connectors_user_section_is_the_route_marker_alone() {
    let carried = |s: &Shape, n: &Native<'_>| has_section(&tier2(s, n, false).sections, "User");
    let user_with = |extra_row: bool, own_cell: bool| {
        let mut user = Section::new("User", None);
        user.rows.push(Arc::new(Row { name: Some(Arc::from("DiaCraftRoute")), ..Row::default() }));
        if extra_row {
            user.rows.push(Arc::new(Row { name: Some(Arc::from("Other")), ..Row::default() }));
        }
        if own_cell {
            user.cells.insert(CellName::new("Flag"), cell(None, "1"));
        }
        user
    };
    let (mut s, n) = one_d(true);
    assert!(!carried(&s, &n), "the marker alone is the reader's");
    for (extra_row, own_cell) in [(true, false), (false, true), (true, true)] {
        Arc::make_mut(&mut s.sheet).sections.retain(|x| x.name.as_str() != "User");
        push_section(&mut s, user_with(extra_row, own_cell));
        assert!(carried(&s, &n), "row {extra_row} cell {own_cell}");
    }
    // A user section with no row at all holds only what the marker would, and a model with none is gone one.
    Arc::make_mut(&mut s.sheet).sections.retain(|x| x.name.as_str() != "User");
    assert!(gone_section(&tier2(&s, &n, false), "User"), "the reader adds the row the model lacks");
    // A shape that is no connector has no marker to rebuild.
    let (mut line, n) = one_d(false);
    push_section(&mut line, user_with(false, false));
    assert!(!gone_section(&tier2(&line, &n, false), "User"));
}

/// The plain text written is the one run the reader gives back: the same text is not carried, another is, and none where text was written is gone.
#[test]
fn a_text_is_carried_only_when_it_is_not_the_one_run_the_reader_gives_back() {
    let (mut s, mut n) = two_d();
    n.text = "hello";
    s.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("hello"))], ..Default::default() }));
    let t = tier2(&s, &n, false);
    assert!(t.text.is_none() && t.gone.is_empty(), "{t:?}");
    s.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("hel")), TextPart::Chars(Arc::from("lo"))], ..Default::default() }));
    assert!(tier2(&s, &n, false).text.is_some(), "two runs are not the one the reader gives");
    s.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("bye"))], ..Default::default() }));
    assert_eq!(tier2(&s, &n, false).text.map(|t| t.parts.len()), Some(1), "another text");
    s.text = None;
    assert_eq!(tier2(&s, &n, false).gone, [Gone::Text], "the reader gives a text the model lacks");
    n.text = "";
    assert!(tier2(&s, &n, false).gone.is_empty(), "no text written and none held");
}

/// The names the reader gives a shape are the `draw:name` written.
#[test]
fn the_names_are_carried_when_they_are_not_the_one_written_and_gone_when_the_model_lacks_them() {
    let (mut s, mut n) = two_d();
    n.name = Some("box");
    let gone = tier2(&s, &n, false).gone;
    assert!(gone.len() == 2 && gone.contains(&Gone::Name) && gone.contains(&Gone::NameU), "{gone:?}");
    s.name = Some(Arc::from("box"));
    s.name_u = Some(Arc::from("box"));
    assert_eq!(tier2(&s, &n, false), Tier2::default());
    s.name = Some(Arc::from("other"));
    s.name_u = Some(Arc::from("other.1"));
    let t = tier2(&s, &n, false);
    assert_eq!((t.name.as_deref(), t.name_u.as_deref()), (Some("other"), Some("other.1")));
}

/// The sheets a formula names, in order of appearance, in any case; and none for a cell with no formula or a `Sheet.` with no number.
#[test]
fn the_sheets_a_formula_names_are_the_numbers_after_sheet() {
    assert_eq!(formula_sheets(&cell(Some("Sheet.5!Width+SHEET.12!X+sheet.5"), "1")), [5, 12, 5]);
    assert!(formula_sheets(&cell(None, "1")).is_empty());
    assert!(formula_sheets(&cell(Some("Sheet.x!Width"), "1")).is_empty());
}

/// Two cells read back as each other when every part of them is the same, bar the unit, and a number within a rounding is the same number.
#[test]
fn two_cells_are_the_same_for_a_save_when_every_part_is_the_same_bar_the_unit() {
    let a = cell(None, "1");
    assert!(cell_reads_back(&a, &cell(None, "1")));
    let mut other_unit = a.clone();
    other_unit.unit = Some(Arc::from("MM"));
    assert!(cell_reads_back(&a, &other_unit), "a unit says only how a value shows");
    // Each part alone.
    assert!(!cell_reads_back(&cell(Some("1+0"), "1"), &cell(Some("1+1"), "1")), "the formula");
    assert!(!cell_reads_back(&cell(Some("1"), "1"), &a), "a formula against none");
    let mut error = a.clone();
    error.error = Some(Arc::from("#REF!"));
    assert!(!cell_reads_back(&a, &error), "the error");
    assert!(!cell_reads_back(&a, &with_extra(a.clone())), "the extra");
    let mut raw = a.clone();
    raw.raw.push("X", "1");
    assert!(!cell_reads_back(&a, &raw), "the raw attributes");
    // Where there is a formula the values are not compared.
    assert!(cell_reads_back(&cell(Some("1+1"), "2"), &cell(Some("1+1"), "3")));
    // Numbers: within a rounding, relative to their size; not otherwise.
    assert!(cell_reads_back(&cell(None, "1"), &cell(None, "1.000000001")));
    assert!(cell_reads_back(&cell(None, "0"), &cell(None, "0.0")));
    assert!(cell_reads_back(&cell(None, "1000"), &cell(None, "1000.0000005")), "the tolerance grows with the value");
    assert!(!cell_reads_back(&cell(None, "1"), &cell(None, "1.00001")));
    assert!(!cell_reads_back(&cell(None, "1"), &cell(None, "2")));
    assert!(!cell_reads_back(&cell(None, "0"), &cell(None, "0.00000001")));
    assert!(!cell_reads_back(&cell(None, "x"), &cell(None, "y")));
    // No value on both sides is the same, and one against none is not.
    assert!(cell_reads_back(&Cell::new(), &Cell::new()));
    assert!(!cell_reads_back(&Cell::new(), &a));
    assert!(!cell_reads_back(&a, &Cell::new()));
}

/// Two lists of cells are the same when each name is, and a cell on one side alone is the same only where it is the default of its name; the work is counted.
#[test]
fn two_lists_of_cells_are_the_same_when_each_is_and_a_default_on_one_side_is_nothing() {
    let list = |cells: &[(&str, Cell)]| -> Cells {
        let mut c = Cells::new();
        for (n, v) in cells {
            c.insert(CellName::new(n), v.clone());
        }
        c
    };
    let mut steps = 0;
    let a = list(&[("A", cell(None, "1")), ("B", cell(None, "2"))]);
    assert!(cells_read_back(&a, &a.clone(), &mut steps));
    assert_eq!(steps, 2, "a step for each name");
    assert!(!cells_read_back(&a, &list(&[("A", cell(None, "1")), ("B", cell(None, "3"))]), &mut steps));
    // A cell on one side alone: only the gradient flag at its default is nothing.
    let zero = cell(None, "0");
    assert!(cells_read_back(&list(&[("FillGradientEnabled", zero.clone())]), &list(&[]), &mut steps));
    assert!(cells_read_back(&list(&[]), &list(&[("FillGradientEnabled", zero.clone())]), &mut steps));
    assert!(!cells_read_back(&list(&[("FillGradientEnabled", cell(None, "1"))]), &list(&[]), &mut steps), "a gradient that is on");
    assert!(!cells_read_back(&list(&[("Other", zero.clone())]), &list(&[]), &mut steps), "another name with a zero");
    assert!(!cells_read_back(&list(&[("A", cell(None, "1"))]), &list(&[]), &mut steps));
}

/// The parts of a text with the runs that follow each other joined and the empty ones dropped.
#[test]
fn runs_of_characters_that_follow_each_other_are_one_and_empty_ones_are_none() {
    let chars = |t: &str| TextPart::Chars(Arc::from(t));
    let text = |parts: Vec<TextPart>| Text { parts, ..Default::default() };
    assert_eq!(
        runs_joined(&text(vec![chars("a"), chars("b"), TextPart::Tp(1), chars(""), chars("c"), chars("d")])),
        [chars("ab"), TextPart::Tp(1), chars("cd")]
    );
    assert_eq!(runs_joined(&text(vec![TextPart::Tp(1), chars("a")])), [TextPart::Tp(1), chars("a")]);
    assert_eq!(runs_joined(&text(vec![chars("a"), TextPart::Tp(2)])), [chars("a"), TextPart::Tp(2)]);
    assert_eq!(runs_joined(&text(vec![chars(""), TextPart::Tp(3), chars("")])), [TextPart::Tp(3)]);
    assert!(runs_joined(&text(vec![chars(""), chars("")])).is_empty());
    assert!(runs_joined(&text(Vec::new())).is_empty());
}

fn check(t: &Tier2, read: &Shape) -> Result<(), &'static str> {
    reads_back(t, read, &mut 0)
}

fn section_of(name: &str, rows: Vec<Row>, cells: &[(&str, Cell)]) -> Section {
    let mut s = Section::new(name, None);
    for row in rows {
        s.rows.push(Arc::new(row));
    }
    for (n, c) in cells {
        s.cells.insert(CellName::new(n), c.clone());
    }
    s
}

fn named_row(name: &str) -> Row {
    Row { name: Some(Arc::from(name)), ..Row::default() }
}

fn text_of_runs(parts: &[&str]) -> Text {
    Text { parts: parts.iter().map(|p| TextPart::Chars(Arc::from(*p))).collect(), ..Default::default() }
}

/// A shape as the file reads, with its names and links to a master, and what tier 2 carries of that alone.
fn read_shape() -> (Shape, Tier2) {
    let mut read = Shape::new(1);
    read.name = Some(Arc::from("n"));
    read.name_u = Some(Arc::from("u"));
    read.master = Some(2);
    read.master_shape = Some(3);
    let base = Tier2 { name: Some("n".to_owned()), name_u: Some("u".to_owned()), master: Some(2), master_shape: Some(3), ..Tier2::default() };
    (read, base)
}

/// The names, the links to a master and the text of a read are those that tier 2 carried, and each difference names itself.
#[test]
fn the_names_the_links_to_a_master_and_the_text_are_compared_and_every_difference_is_named() {
    let (read, base) = read_shape();
    assert_eq!(check(&base, &read), Ok(()));
    assert_eq!(check(&Tier2 { name: Some("x".to_owned()), ..base.clone() }, &read), Err("the name"));
    assert_eq!(check(&Tier2 { name_u: Some("x".to_owned()), ..base.clone() }, &read), Err("the name"));
    // The links to a master: each alone.
    assert_eq!(check(&Tier2 { master: Some(9), ..base.clone() }, &read), Err("the links to a master"));
    assert_eq!(check(&Tier2 { master_shape: Some(9), ..base.clone() }, &read), Err("the links to a master"));
    assert_eq!(check(&Tier2 { master: None, ..base.clone() }, &read), Err("the links to a master"));
    // The text: the same runs, the same text in other runs, another text, and none.
    let with_text = |t: Text| {
        let mut s = read.clone();
        s.text = Some(Arc::new(t));
        s
    };
    let wants = Tier2 { text: Some(text_of_runs(&["ab"])), ..base.clone() };
    assert_eq!(check(&wants, &with_text(text_of_runs(&["ab"]))), Ok(()));
    assert_eq!(check(&wants, &with_text(text_of_runs(&["a", "b"]))), Ok(()), "two runs that follow each other are one");
    assert_eq!(check(&wants, &with_text(text_of_runs(&["a", "", "b"]))), Ok(()), "and an empty run is none");
    assert_eq!(check(&wants, &with_text(text_of_runs(&["ac"]))), Err("the text"));
    assert_eq!(check(&wants, &read), Err("the text"), "the file has no text");
}

/// The kind a shape carries is compared with the kind it is read with, and only a guide is carried: a shape that is not one carries none, and a
/// tier 2 that holds a kind holds more than an `ID`.
#[test]
fn the_kind_of_a_guide_is_carried_and_compared() {
    let (read, base) = read_shape();
    let guide = Tier2 { kind: Some(ShapeType::Guide), ..base.clone() };
    assert_eq!(check(&guide, &read), Err("the kind of the shape"), "the file reads it a shape");
    let mut read_guide = read.clone();
    read_guide.kind = ShapeType::Guide;
    assert_eq!(check(&guide, &read_guide), Ok(()));
    assert_eq!(check(&base, &read_guide), Ok(()), "a tier 2 that carries no kind compares none");
    assert!(!Tier2 { id: Some(1), kind: Some(ShapeType::Guide), ..Tier2::default() }.holds_nothing_but_id());
    assert!(Tier2 { id: Some(1), ..Tier2::default() }.holds_nothing_but_id());
    // The rebuild gives the tier 2 of a guide its kind and a shape of any other kind none.
    let n = Native {
        frame: Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.0, h: 1.0, angle: 0.0, flip: (false, false) },
        style: &[],
        alt: None,
        geometry: true,
        outline_sections: 1,
        picture: false,
        connection: true,
        connector: false,
        object: false,
        route: None,
        glued: [false, false],
        text: "",
        text_native: false,
        format: None,
        picture_bytes: None,
        expected: ShapeType::Unspecified,
        name: None,
        layer: None,
        outline: None,
        display: None,
    };
    let mut shape = Shape::new(4);
    assert_eq!(tier2(&shape, &n, false).kind, None);
    for kind in [ShapeType::Shape, ShapeType::Group, ShapeType::Foreign, ShapeType::Unspecified] {
        shape.kind = kind;
        assert_eq!(tier2(&shape, &n, false).kind, None);
    }
    shape.kind = ShapeType::Guide;
    let t = tier2(&shape, &n, false);
    assert_eq!(t.kind, Some(ShapeType::Guide));
    assert_eq!(t.id, Some(4), "a tier 2 that carries a kind carries the shape's ID");
}

/// The turn and the flips the writer wrote are what the reader gives back (`Angle`, `FlipX`, `FlipY`): a cell that holds the number written is the
/// rebuild's own and costs no tier 2, one that holds another is carried, and a cell that is 0 where nothing is written is the reader's default.
#[test]
fn a_turn_and_the_flips_that_are_written_are_reproduced_and_another_number_is_carried() {
    let frame = |angle: f64, flip: (bool, bool)| Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.0, h: 1.0, angle, flip };
    let native = |angle: f64, flip: (bool, bool)| Native {
        frame: frame(angle, flip),
        style: &[],
        alt: None,
        geometry: true,
        outline_sections: 1,
        picture: false,
        connection: true,
        connector: false,
        object: false,
        route: None,
        glued: [false, false],
        text: "",
        text_native: false,
        format: None,
        picture_bytes: None,
        expected: ShapeType::Unspecified,
        name: None,
        layer: None,
        outline: None,
        display: None,
    };
    let mut shape = Shape::new(4);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, v) in [("Width", "2"), ("Height", "1"), ("PinX", "1"), ("PinY", "0.5")] {
        sheet.cells.insert(CellName::new(name), cell(None, v));
    }
    for (name, f) in [("LocPinX", "Width*0.5"), ("LocPinY", "Height*0.5")] {
        sheet.cells.insert(CellName::new(name), cell(Some(f), "1"));
    }
    let carried = |s: &Shape, n: &Native<'_>| -> Vec<String> { tier2(s, n, false).cells.keys().map(|k| k.as_str().to_owned()).collect() };
    // Nothing turned, nothing flipped, and no cell: nothing is carried; the cells at 0 are the reader's default.
    assert!(carried(&shape, &native(0.0, (false, false))).is_empty());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Angle"), cell(None, "0"));
    assert!(carried(&shape, &native(0.0, (false, false))).is_empty(), "0 is the default");
    // A turn that is written, and the cell that holds it: reproduced. Another number in the cell is carried; so is a turn that was not written.
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Angle"), cell(None, "0.5"));
    assert!(carried(&shape, &native(0.5, (false, false))).is_empty(), "the turn written is the turn the reader gives");
    assert_eq!(carried(&shape, &native(0.4, (false, false))), ["Angle"], "another turn is carried");
    assert_eq!(carried(&shape, &native(0.0, (false, false))), ["Angle"], "a turn that is not written is carried");
    // The same for each flip alone and both.
    for (cells, flip) in [(&["FlipX"][..], (true, false)), (&["FlipY"][..], (false, true)), (&["FlipX", "FlipY"][..], (true, true))] {
        let mut s = shape.clone();
        Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("Angle"), cell(None, "0"));
        for c in cells {
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new(c), cell(None, "1"));
        }
        assert!(carried(&s, &native(0.0, flip)).is_empty(), "flips {flip:?} written and held");
        let mut other = carried(&s, &native(0.0, (false, false)));
        other.sort();
        assert_eq!(other, cells.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>(), "flips {flip:?} held and not written are carried");
        if cells.len() == 1 {
            let wrong = if flip.0 { (false, true) } else { (true, false) };
            assert!(!carried(&s, &native(0.0, wrong)).is_empty(), "the other flip written: the cell is not the rebuild's");
        }
    }
}

/// The cells carried are in the read as they were, within a rounding, and none is missing.
#[test]
fn the_cells_carried_are_compared_and_a_missing_or_different_one_is_named() {
    let (read, base) = read_shape();
    let mut cells = Cells::new();
    cells.insert(CellName::new("A"), cell(None, "1"));
    let carries = Tier2 { cells, ..base };
    let with_cell = |value: Option<&str>| {
        let mut s = read.clone();
        if let Some(v) = value {
            put(&mut s, "A", None, v);
        }
        s
    };
    assert_eq!(check(&carries, &with_cell(Some("1"))), Ok(()));
    assert_eq!(check(&carries, &with_cell(Some("2"))), Err("a cell"));
    assert_eq!(check(&carries, &with_cell(None)), Err("a cell"));
}

/// A section carried is found in the read by its key and holds the same cells and the same number of rows.
#[test]
fn the_sections_carried_are_found_by_key_and_hold_the_same_cells_and_rows() {
    let (read, base) = read_shape();
    let carries = |s: Section| Tier2 { sections: vec![Arc::new(s)], ..base.clone() };
    let with_section = |s: Option<Section>| {
        let mut shape = read.clone();
        if let Some(s) = s {
            push_section(&mut shape, s);
        }
        shape
    };
    let user = |rows: Vec<Row>, flag: &str| section_of("User", rows, &[("Flag", cell(None, flag))]);
    assert_eq!(check(&carries(user(vec![named_row("a")], "1")), &with_section(Some(user(vec![named_row("a")], "1")))), Ok(()));
    assert_eq!(check(&carries(user(vec![named_row("a")], "1")), &with_section(None)), Err("a section that is not in the file"));
    assert_eq!(check(&carries(user(vec![named_row("a")], "1")), &with_section(Some(user(vec![named_row("a")], "2")))), Err("a section"), "cells");
    assert_eq!(
        check(&carries(user(vec![named_row("a")], "1")), &with_section(Some(user(vec![named_row("a"), named_row("b")], "1")))),
        Err("a section"),
        "rows"
    );
    // The work done is counted.
    let mut steps = 0;
    assert_eq!(reads_back(&carries(user(vec![named_row("a")], "1")), &with_section(Some(user(vec![named_row("a")], "1"))), &mut steps), Ok(()));
    assert!(steps >= 4, "{steps}");
}

/// The rows of a section carried hold the same name, index, type, local name, deletion and cells; a row type of nothing is none.
#[test]
fn the_rows_of_a_section_are_compared_part_by_part_and_a_type_of_nothing_is_none() {
    let (read, base) = read_shape();
    let one = |r: Row| Tier2 { sections: vec![Arc::new(section_of("User", vec![r], &[]))], ..base.clone() };
    let there = |r: Row| {
        let mut shape = read.clone();
        push_section(&mut shape, section_of("User", vec![r], &[]));
        shape
    };
    let base_row =
        || Row { name: Some(Arc::from("r")), ix: Some(1), local_name: Some(Arc::from("L")), row_type: Some(Arc::from("MoveTo")), ..Row::default() };
    assert_eq!(check(&one(base_row()), &there(base_row())), Ok(()));
    let mut other_cells = base_row();
    other_cells.cells.insert(CellName::new("X"), cell(None, "1"));
    let differs = vec![
        ("name", Row { name: Some(Arc::from("s")), ..base_row() }),
        ("ix", Row { ix: Some(2), ..base_row() }),
        ("type", Row { row_type: Some(Arc::from("LineTo")), ..base_row() }),
        ("local name", Row { local_name: None, ..base_row() }),
        ("del", Row { del: true, ..base_row() }),
        ("cells", other_cells),
    ];
    for (what, other) in differs {
        assert_eq!(check(&one(base_row()), &there(other)), Err("a row of a section"), "{what}");
    }
    let none = || Row { row_type: None, ..base_row() };
    let empty = || Row { row_type: Some(Arc::from("")), ..base_row() };
    assert_eq!(check(&one(none()), &there(empty())), Ok(()), "a row type of nothing is none");
    assert_eq!(check(&one(empty()), &there(none())), Ok(()));
    assert_eq!(check(&one(base_row()), &there(none())), Err("a row of a section"), "a type against none");
}

/// What tier 2 says is gone is not in the read: each kind of removal, held and not held.
#[test]
fn what_is_said_to_be_gone_is_not_in_the_read() {
    let (read, base) = read_shape();
    let mut held = read;
    put(&mut held, "A", None, "1");
    push_section(&mut held, Section::new("User", None));
    held.text = Some(Arc::new(text_of_runs(&["t"])));
    let kinds = || [Gone::Cell("A".to_owned()), Gone::Section(key("User", None)), Gone::Name, Gone::NameU, Gone::Text];
    for g in kinds() {
        assert_eq!(check(&Tier2 { gone: vec![g.clone()], ..base.clone() }, &held), Err("something said to be gone"), "{g:?}");
    }
    let mut bare = Shape::new(1);
    bare.master = Some(2);
    bare.master_shape = Some(3);
    for g in kinds() {
        let t = Tier2 { master: Some(2), master_shape: Some(3), gone: vec![g.clone()], ..Tier2::default() };
        assert_eq!(check(&t, &bare), Ok(()), "{g:?} is not there");
    }
}

/// The pin the writer expects the reader to give: **the markup's edge plus the place the shape carries** (the reader's derivation, `tier3::derive_pins`), the centre
/// where the place is the default, and the centre again for a shape a style cell turns or flips (the reader derives nothing there). A pin that is what the reader gives
/// is not carried, and one that is not is: the cell the rebuild holds is the model's own when the reader gives it, and another cell when it does not.
#[test]
fn the_pin_the_writer_expects_is_the_edge_plus_the_carried_place_and_the_centre_for_a_turned_shape() {
    let reads_back = |s: &Shape| rebuilt(s, &NATIVE).cells.get("PinX") == s.sheet.cells.get("PinX");
    // The frame is 2 wide with the centre at 1: the edge is at 0. The place `Width*0` puts the pin at the edge, `Width*0.25` half a unit in.
    let (mut s, _) = two_d();
    put(&mut s, "LocPinX", Some("Width*0"), "0");
    put(&mut s, "PinX", None, "0");
    assert!(reads_back(&s), "the pin at the edge, its place at 0: the reader derives it");
    put(&mut s, "PinX", None, "1");
    assert!(!reads_back(&s), "the pin at the centre with a place at 0 is not what the reader derives: carried");
    put(&mut s, "LocPinX", Some("Width*0.25"), "0.5");
    put(&mut s, "PinX", None, "0.5");
    assert!(reads_back(&s), "edge 0 plus the place 0.5");
    // A place that is a constant is its value.
    put(&mut s, "LocPinX", None, "0.5");
    assert!(reads_back(&s), "a constant place of 0.5");
    // A place that is no number (the reader derives nothing from it, so its pin is the centre): the pin the writer expects is the centre.
    let (mut text, _) = two_d();
    put(&mut text, "LocPinX", None, "left");
    assert!(text.sheet.cells.get("LocPinX").is_some_and(|c| c.value.as_ref().and_then(diacraft_doc::Value::number).is_none()), "the place is a text");
    assert!(reads_back(&text), "the pin at the centre with a place that is no number");
    put(&mut text, "PinX", None, "0.5");
    assert!(!reads_back(&text), "a pin that is not the centre with it is carried");
    // The default place: the centre.
    let (mut d, _) = two_d();
    assert!(reads_back(&d), "the default pin is the centre");
    put(&mut d, "PinX", None, "0.5");
    assert!(!reads_back(&d), "a pin that is not the centre with the default place is carried");
    // A style cell that turns the shape: the reader derives nothing, so the pin is the centre however the place is carried.
    for (turn, value) in [("Angle", "0.5"), ("FlipX", "1"), ("FlipY", "1")] {
        let (mut t, _) = two_d();
        put(&mut t, turn, None, value);
        put(&mut t, "LocPinX", Some("Width*0"), "0");
        put(&mut t, "PinX", None, "0");
        assert!(!reads_back(&t), "{turn}: a pin at the edge is not the centre the reader gives: carried");
        put(&mut t, "PinX", None, "1");
        assert!(reads_back(&t), "{turn}: the pin at the centre is what the reader gives");
    }
    // A turn of 0 is none.
    let (mut z, _) = two_d();
    put(&mut z, "Angle", None, "0");
    put(&mut z, "LocPinX", Some("Width*0"), "0");
    put(&mut z, "PinX", None, "0");
    assert!(reads_back(&z), "an Angle of 0 turns nothing");
}

/// A picture frame (`Native::picture`) is rebuilt with no `Geometry` section at all, whatever `geometry` says: the outline a model
/// holds is tier 2, a model with none carries nothing of an outline, and the four connection rows are the standard ones, as for any frame.
#[test]
fn a_picture_frame_is_rebuilt_with_no_outline_and_the_models_outline_is_tier_2() {
    let (shape, native) = two_d();
    // The same shape as a rectangle: its outline is what the reader gives back, so tier 2 holds nothing.
    assert!(tier2(&shape, &native, false).sections.is_empty());
    // As a picture frame, with `geometry` either way: the outline is the model's own, carried, and nothing is said to be gone.
    for geometry in [true, false] {
        let n = Native { picture: true, geometry, ..native.clone() };
        let t = tier2(&shape, &n, false);
        let carried: Vec<&str> = t.sections.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(carried, ["Geometry"], "geometry {geometry}");
        assert!(!gone_section(&t, "Geometry") && !gone_section(&t, "Connection"), "geometry {geometry}");
    }
    // A model with no outline: nothing is carried for one, and no outline is said to be gone (the reader gives none to take away).
    let mut bare = shape.clone();
    Arc::make_mut(&mut bare.sheet).sections.retain(|s| s.name.as_str() != "Geometry");
    let t = tier2(&bare, &Native { picture: true, ..native.clone() }, false);
    assert!(t.sections.is_empty() && t.gone.is_empty() && t.holds_nothing_but_id(), "{t:?}");
    // The frame cells are the same as for any frame: a width that is not the one written is carried.
    let mut wide = bare.clone();
    put(&mut wide, "Width", None, "9");
    assert!(tier2(&wide, &Native { picture: true, ..native.clone() }, false).cells.contains_key("Width"));
    // And the connection rows are the frame's: a model without them is told to lose the four the reader gives.
    let mut none = bare;
    Arc::make_mut(&mut none.sheet).sections.clear();
    assert!(gone_section(&tier2(&none, &Native { picture: true, connection: false, ..native }, false), "Connection"));
}

/// The pin the writer expects of a turned or flipped shape is the centre less the map of the place (the reader's `derive_turned`), also where the model's turn is a
/// formula the markup's number comes to; a turn of the model that is not the markup's, and no place carried, give the centre.
#[test]
fn the_pin_expected_of_a_turned_shape_is_the_centre_less_the_map_of_the_place() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let model = |cells: &[(&str, Option<&str>, &str)]| {
        let mut s = Shape::new(1);
        for (name, formula, value) in cells {
            put(&mut s, name, *formula, value);
        }
        s
    };
    let at = |m: &Shape, angle: f64, flip: (bool, bool)| expected_pin(&m.sheet, (1.0, 0.5), (2.0, 1.0), angle, flip);
    let close = |got: (f64, f64), want: (f64, f64)| (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9;
    let left = model(&[("LocPinX", Some("Width*0"), "0")]);
    assert!(close(at(&left, 0.0, (false, false)), (0.0, 0.5)), "unturned: the left edge");
    assert!(close(at(&left, quarter, (false, false)), (1.0, -0.5)), "a quarter turn: the left of the middle line is below the centre");
    assert!(close(at(&left, 0.0, (true, false)), (2.0, 0.5)), "flipped across x: the left is on the right");
    // The place of the other axis, with the turn.
    let bottom = model(&[("LocPinY", Some("Height*0"), "0")]);
    assert!(close(at(&bottom, quarter, (false, false)), (1.5, 0.5)), "the bottom of the middle column after a quarter turn");
    // No place carried (the default places), or one that is no number: the centre.
    let centred = model(&[("LocPinX", Some("Width*0.5"), "1")]);
    assert!(close(at(&centred, quarter, (false, false)), (1.0, 0.5)));
    assert!(close(at(&model(&[]), quarter, (false, false)), (1.0, 0.5)));
    assert!(close(at(&model(&[("LocPinX", None, "left")]), quarter, (false, false)), (1.0, 0.5)));
    // A model whose turn is a formula that is the markup's number: derived; one that says another turn: the centre.
    let formula = model(&[("LocPinX", Some("Width*0"), "0"), ("Angle", Some("30 deg"), "1.5707963267948966")]);
    assert!(close(at(&formula, quarter, (false, false)), (1.0, -0.5)), "the carried turn is the markup's");
    let another = model(&[("LocPinX", Some("Width*0"), "0"), ("Angle", Some("30 deg"), "0.5")]);
    assert!(close(at(&another, quarter, (false, false)), (1.0, 0.5)), "a turn that is not the markup's: nothing is derived");
    // The number the markup has, as the model's constant: it is rebuilt, not carried, and does not stop the derivation.
    let same = model(&[("LocPinX", Some("Width*0"), "0"), ("Angle", None, "1.5707963267948966")]);
    assert!(close(at(&same, quarter, (false, false)), (1.0, -0.5)));
    // The tolerance of the turn is inclusive.
    let near = |delta: f64| model(&[("LocPinX", Some("Width*0"), "0"), ("Angle", Some("a"), &format!("{}", quarter + delta))]);
    assert!(close(at(&near(1.7e-4), quarter, (false, false)), (1.0, -0.5)));
    assert!(close(at(&near(1.9e-4), quarter, (false, false)), (1.0, 0.5)));
}

/// A pin the tier 2 carries that the reader would take out (it is not where the markup's frame puts it) or give another value is told before the file is
/// written: no pin carried, a line, a pin that is the frame's with the place carried, and a turn that is not the markup's (the reader works nothing out) are not; a pin that
/// is not the centre with the default place, and a pin of the centre with a place that moved the edge, are.
#[test]
fn a_carried_pin_the_reader_would_not_keep_is_told() {
    let carried = |cells: &[(&str, f64)]| {
        let mut t = Tier2::default();
        for (name, v) in cells {
            t.cells.insert(CellName::new(name), Cell::constant(diacraft_doc::Value::from_number(*v).unwrap()));
        }
        t
    };
    // The frame: centre (1, 0.5), 2 by 1: the left edge at 0, the bottom edge at 0.
    let drops = |frame: Frame, t: &Tier2| carried_pin_the_reader_drops(&Native { frame, ..NATIVE }, t);
    let upright = NATIVE.frame;
    assert!(!drops(upright, &Tier2::default()), "nothing carried");
    assert!(!drops(upright, &carried(&[("Width", 3.0)])), "no pin carried");
    assert!(!drops(Frame::OneD, &carried(&[("PinX", 7.0)])), "a line's frame is its ends");
    // A pin that is not the centre, with the default place: the edge is not where the frame has it.
    assert!(drops(upright, &carried(&[("PinX", 0.25)])), "PinX off the centre");
    assert!(drops(upright, &carried(&[("PinY", 7.0)])), "PinY off the centre");
    // A pin that is the centre is what the reader gives anyway (carried, it stays).
    assert!(!drops(upright, &carried(&[("PinX", 1.0)])));
    // The place carried at the edge (0): the pin is the edge, 0, and the carried pin of the edge stays; the centre is not the pin then.
    assert!(!drops(upright, &carried(&[("PinX", 0.0), ("LocPinX", 0.0)])), "the pin at the left edge with the place 0");
    assert!(drops(upright, &carried(&[("PinX", 1.0), ("LocPinX", 0.0)])), "the pin at the centre with the place 0: another value is given");
    // The same on the other axis (the frame is 1 high, its centre at 0.5: the bottom edge is at 0).
    assert!(!drops(upright, &carried(&[("PinY", 0.0), ("LocPinY", 0.0)])), "the pin at the bottom edge with the place 0");
    assert!(drops(upright, &carried(&[("PinY", 0.5), ("LocPinY", 0.0)])), "the pin at the centre with the place 0");
    // A turn that is not the markup's (an unturned frame, a carried angle): the reader works nothing out, and the pin stays.
    assert!(!drops(upright, &carried(&[("PinX", 0.25), ("Angle", 0.5)])));
    // A turned frame, as the reader has it, works its pin out by the map of the turn.
    let quarter = std::f64::consts::FRAC_PI_2;
    let turned = Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.0, h: 1.0, angle: quarter, flip: (false, false) };
    assert!(drops(turned, &carried(&[("PinX", 0.25)])));
    assert!(!drops(turned, &carried(&[("PinX", 1.0), ("PinY", -0.5), ("LocPinX", 0.0)])), "the pin at the left of the middle line, turned a quarter");
}

/// A segment written as the outline it draws is carried whole over the box of its polyline: every frame cell the model holds is tier 2, the cells the reader makes of the box that the
/// model lacks are said gone, and none of them is the reader's. Its pin is never one the reader would drop.
#[test]
fn a_segment_written_as_an_outline_carries_every_frame_cell_it_holds() {
    let (shape, native) = one_d(false);
    let native = Native { frame: Frame::Segment, geometry: false, ..native };
    let t = tier2(&shape, &native, false);
    for name in crate::write::elements::own::POSE_CELLS {
        assert_eq!(t.cells.contains_key(name), shape.sheet.cells.contains_key(name), "{name}: carried when the model holds it");
    }
    assert!(t.cells.contains_key("BeginX") && t.cells.contains_key("Width") && t.cells.contains_key("PinX"));
    assert!(t.sections.iter().any(|s| s.name.as_str() == "Geometry"), "its geometry is the model's, whatever the polyline says");
    assert!(!carried_pin_the_reader_drops(&native, &t), "a pin of a segment is the model's");
    // A model that lacks a cell the reader makes of the box has it said gone; one that lacks a cell the reader does not make has nothing to say.
    let mut lacking = shape.clone();
    Arc::make_mut(&mut lacking.sheet).cells.remove("LocPinY");
    Arc::make_mut(&mut lacking.sheet).cells.remove("Angle");
    let t = tier2(&lacking, &native, false);
    assert!(t.gone.contains(&Gone::Cell("LocPinY".to_owned())), "the reader makes LocPinY of the box");
    assert!(!t.gone.contains(&Gone::Cell("Angle".to_owned())), "the reader makes no Angle of an unturned box");
}

/// A glued connector's caches keep nine places: its local pin is the reader's, and is not carried. A pin of another place (a figure with a frame of its own) is.
#[test]
fn a_lines_local_pin_cached_to_nine_places_is_not_carried_and_another_pin_is() {
    for (pin, carried) in [("1.015748031", false), ("0.9", true)] {
        let (mut shape, native) = one_d(true);
        put(&mut shape, "EndX", None, "2.031496063");
        put(&mut shape, "Width", Some("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"), "2.031496063");
        put(&mut shape, "LocPinX", Some("Width*0.5"), pin);
        let t = tier2(&shape, &native, false);
        assert_eq!(t.cells.contains_key("LocPinX"), carried, "LocPinX {pin}");
    }
}
