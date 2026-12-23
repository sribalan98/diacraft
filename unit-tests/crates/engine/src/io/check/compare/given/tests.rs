//! What a shape takes from the sheets above it, in the drawing and in an `.odg` read back: one test for each kind of difference, and for what is none.

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

use super::super::super::class::Class;

/// How often the check of an `.odg` that holds `after` for the drawing `before` tells of a difference of the class `class`.
fn told(before: &Document, after: &Document, class: Class) -> u64 {
    let budget = super::super::budget(before, after);
    let mut walk = super::super::Compare::new(before, after, false, budget).for_odg_model();
    assert_eq!(walk.run(), Ok(()), "the check finishes");
    walk.tally.count(class)
}

/// A drawing with the shape `on_page` of a master of one group with one member: the member's line, its height and one of its line's ends are formulas, one of them of the group's width.
fn drawing(on_page: ShapeBuilder) -> Document {
    let member = ShapeBuilder::new(6)
        .formula("LineWeight", "THEMEVAL(\"LineWeight\",0.01)", "0.02")
        .formula("LinePattern", "1", "1")
        .formula("LineColor", "RGB(51,102,153)", "#336699")
        .formula("Height", "Sheet.5!Width*0.25", "0.5");
    let master = MasterBuilder::new().name("M").shape(ShapeBuilder::new(5).group().cell("Width", "2").child(member));
    DocBuilder::new().master(1, master).page(1, PageBuilder::new().name("Page-1").shape(on_page)).build()
}

/// The instance of the master, `ID` 1, with its member, `ID` 2, as `member` makes it.
fn instance(member: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> Document {
    drawing(ShapeBuilder::new(1).group().master(1).child(member(ShapeBuilder::new(2).master_shape(6))))
}

#[test]
fn a_formula_of_the_master_that_a_constant_of_the_file_stops_is_told() {
    let before = instance(|s| s);
    assert_eq!(told(&before, &before.clone(), Class::Formulas), 0);
    assert_eq!(told(&before, &instance(|s| s.cell("LineWeight", "0.02")), Class::Formulas), 1);
    assert_eq!(told(&before, &instance(|s| s.no_formula("LineWeight", "0.02")), Class::Formulas), 1);
    assert_eq!(told(&before, &instance(|s| s.inh("LineWeight", Some("0.02"))), Class::Formulas), 0, "the value beside the master's formula");
    let own = |formula: &'static str| instance(move |s| s.formula("LineWeight", formula, "0.02"));
    assert_eq!(told(&before, &own("THEMEVAL(\"LineWeight\",0.01)"), Class::Formulas), 0, "the same formula as the shape's own");
    assert_eq!(told(&before, &own("THEMEVAL(\"LineWeight\",0.02)"), Class::Formulas), 1);
}

#[test]
fn a_cell_that_shows_its_masters_value_of_a_formula_is_asked_for_the_formula_too() {
    let before = instance(|s| s.inh("LineWeight", Some("0.02")));
    assert_eq!(told(&before, &before.clone(), Class::Formulas), 0);
    assert_eq!(told(&before, &instance(|s| s), Class::Formulas), 0, "the master gives it");
    assert_eq!(told(&before, &instance(|s| s.cell("LineWeight", "0.02")), Class::Formulas), 1);
}

#[test]
fn a_formula_that_says_no_more_than_the_value_is_none_to_keep() {
    let before = instance(|s| s);
    let after = instance(|s| s.cell("LinePattern", "1").cell("LineColor", "#336699"));
    assert_eq!(told(&before, &after, Class::Formulas), 0);
}

#[test]
fn a_formula_of_the_master_names_the_shapes_of_the_page_in_a_cell_of_the_shape() {
    let before = instance(|s| s);
    let height = |formula: &'static str| instance(move |s| s.formula("Height", formula, "0.5"));
    assert_eq!(told(&before, &height("Sheet.1!Width*0.25"), Class::Formulas), 0);
    assert_eq!(told(&before, &height("Sheet.5!Width*0.25"), Class::Formulas), 1, "the number of the master's shape names another shape on the page");
}

#[test]
fn a_save_into_another_format_than_an_odg_is_not_asked_for_the_formulas_of_the_masters() {
    let (before, after) = (instance(|s| s), instance(|s| s.cell("LineWeight", "0.02")));
    let budget = super::super::budget(&before, &after);
    let mut walk = super::super::Compare::new(&before, &after, false, budget);
    assert_eq!(walk.run(), Ok(()));
    assert_eq!(walk.tally.count(Class::Formulas), 0);
}

/// A drawing with one shape with an outline, made by `shape`, two style sheets and a master with words.
fn styled(shape: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> Document {
    let red = StyleBuilder::new()
        .name("Red")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#ff0000")
        .cell("FillBkgnd", "#00ff00")
        .cell("LineWeight", "0.05");
    let blue = StyleBuilder::new()
        .name("Blue")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#0000ff")
        .cell("FillBkgnd", "#00ff00")
        .cell("LineWeight", "0.05");
    let ground = StyleBuilder::new()
        .name("Ground")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#ff0000")
        .cell("FillBkgnd", "#ffff00")
        .cell("LineWeight", "0.05");
    let none = StyleBuilder::new().name("None").cell("FillPattern", "0").cell("FillForegnd", "#ff0000");
    let words = MasterBuilder::new().name("Words").shape(ShapeBuilder::new(5).text("Name"));
    let mut on_page = ShapeBuilder::new(1).cell("Width", "1");
    for (ix, kind) in [(1, "MoveTo"), (2, "LineTo"), (3, "LineTo")] {
        on_page = on_page.row_type("Geometry", Some(0), RowKey::Ix(ix), kind).row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", "0");
    }
    let page = PageBuilder::new().name("Page-1").shape(shape(on_page));
    DocBuilder::new().style(3, red).style(4, blue).style(5, ground).style(6, none).master(1, words).page(1, page).build()
}

#[test]
fn a_shape_that_follows_another_style_sheet_in_the_file_is_told_by_what_it_shows() {
    let of = |style: u32| styled(move |s| s.links(None, Some(style), None));
    assert_eq!(told(&of(3), &of(3), Class::StyleContent), 0);
    assert_eq!(told(&of(3), &of(4), Class::StyleContent), 1, "another colour");
    assert_eq!(told(&of(3), &of(6), Class::StyleContent), 1, "no fill");
    assert_eq!(told(&of(3), &of(5), Class::StyleContent), 0, "a solid fill does not show its ground");
    let held = styled(|s| s.links(None, Some(4), None).cell("FillForegnd", "#ff0000"));
    assert_eq!(told(&of(3), &held, Class::StyleContent), 0, "the shape holds the colour itself");
}

#[test]
fn the_look_of_a_shape_with_no_outline_is_not_asked_for() {
    let of = |style: u32| {
        let page = PageBuilder::new().name("Page-1").shape(ShapeBuilder::new(1).group().links(None, Some(style), None));
        let sheet = |colour: &str| StyleBuilder::new().name(colour).cell("FillPattern", "1").cell("FillForegnd", colour);
        DocBuilder::new().style(3, sheet("#ff0000")).style(4, sheet("#0000ff")).page(1, page).build()
    };
    assert_eq!(told(&of(3), &of(4), Class::StyleContent), 0);
}

#[test]
fn words_of_the_master_that_come_back_on_a_shape_that_shows_none_are_told() {
    let silent = styled(|s| s.master(1).text_parts(vec![TextPart::Cp(0)]));
    assert_eq!(told(&silent, &silent.clone(), Class::Text), 0);
    assert_eq!(told(&silent, &styled(|s| s.master(1)), Class::Text), 1);
    let without = styled(|s| s.text_parts(Vec::new()));
    assert_eq!(told(&without, &styled(|s| s), Class::Text), 0, "no master gives words");
}

/// A cell that no sheet gives in one of the two is what a shape is drawn with: words in the middle of their block, a line with no end, and no shadow, whose cell of the theme is no value to differ from.
#[test]
fn a_cell_that_no_sheet_gives_is_what_a_shape_is_drawn_with() {
    let of = |style: u32, name: &'static str, value: &'static str| {
        let sheet = StyleBuilder::new().name("Gives").cell("LinePattern", "1").cell(name, value);
        let none = StyleBuilder::new().name("Gives none").cell("LinePattern", "1");
        let mut shape = ShapeBuilder::new(1).links(Some(style), Some(style), Some(style)).text("words");
        for (ix, kind) in [(1, "MoveTo"), (2, "LineTo")] {
            shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), kind).row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", "0");
        }
        DocBuilder::new().style(3, sheet).style(4, none).page(1, PageBuilder::new().name("Page-1").shape(shape)).build()
    };
    for (name, value, class, wanted) in [
        ("VerticalAlign", "1", Class::TextFormatting, 0),
        ("VerticalAlign", "0", Class::TextFormatting, 1),
        ("VerticalAlign", "2", Class::TextFormatting, 1),
        ("BeginArrow", "0", Class::LineEnds, 0),
        ("BeginArrow", "4", Class::LineEnds, 1),
        ("ShdwPattern", "Themed", Class::StyleContent, 0),
        ("ShdwPattern", "1", Class::StyleContent, 1),
    ] {
        for (one, other) in [(3, 4), (4, 3)] {
            assert_eq!(told(&of(one, name, value), &of(other, name, value), class), wanted, "{name} {value}: {one} and {other}");
        }
    }
}

/// The size of a line's end shows where the end does: a sheet that gives another size is told of a line with an arrow, and not of one with none, which the file leaves out.
#[test]
fn the_size_of_a_line_end_is_asked_for_where_the_end_shows() {
    let of = |style: u32, arrow: &'static str| {
        let sheet = |size: &str| StyleBuilder::new().name(size).cell("LinePattern", "1").cell("EndArrow", arrow).cell("EndArrowSize", size);
        let mut shape = ShapeBuilder::new(1).links(Some(style), Some(style), Some(style));
        for (ix, kind) in [(1, "MoveTo"), (2, "LineTo")] {
            shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), kind).row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", "0");
        }
        DocBuilder::new().style(3, sheet("4")).style(4, sheet("1")).page(1, PageBuilder::new().name("Page-1").shape(shape)).build()
    };
    let classes = |arrow| [Class::LineEnds, Class::StyleContent].map(|class| told(&of(3, arrow), &of(4, arrow), class));
    assert_eq!(classes("0"), [0, 0], "no arrow");
    assert_eq!(classes("4"), [1, 0], "an arrow of another size");
}

/// A cell of the theme that a style sheet holds with no value worked out (`Themed`) is no value the file could lose.
#[test]
fn a_placeholder_of_the_theme_that_a_lost_style_gave_is_no_difference() {
    let of = |style: u32, value: &'static str| {
        let sheet = StyleBuilder::new().name("Gives").cell("GlowSize", value);
        let shape = ShapeBuilder::new(1).links(Some(style), Some(style), Some(style));
        DocBuilder::new()
            .style(3, sheet)
            .style(4, StyleBuilder::new().name("Gives none"))
            .page(1, PageBuilder::new().name("Page-1").shape(shape))
            .build()
    };
    assert_eq!(told(&of(3, "Themed"), &of(4, "Themed"), Class::StyleContent), 0);
    assert_eq!(told(&of(3, "0.1"), &of(4, "0.1"), Class::StyleContent), 1);
    // Nor is the one of the letters of a style sheet, which stands in a row.
    let letters = |style: u32, font: &'static str| {
        let sheet = StyleBuilder::new().name("Gives").row_cell("Character", None, RowKey::Ix(0), "Font", font);
        let shape = ShapeBuilder::new(1).links(Some(style), Some(style), Some(style)).text("words");
        let page = PageBuilder::new().name("Page-1").shape(shape);
        DocBuilder::new().style(3, sheet).style(4, StyleBuilder::new().name("Gives none")).page(1, page).build()
    };
    assert_eq!(told(&letters(3, "Themed"), &letters(4, "Themed"), Class::StyleContent), 0);
    assert_eq!(told(&letters(3, "Mono"), &letters(4, "Mono"), Class::StyleContent), 1);
}
