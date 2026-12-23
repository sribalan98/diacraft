//! The theme's answers kept by the look of the sheet that asks (`Evaluator::theme_answer`): what is kept is what `Evaluator::evaluate` gives on every sheet, and a page of sheets of one look
//! costs a few steps a sheet. Everything is composed in code.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Value};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::{ThemeXml, effect, scheme_clr};

const SCHEMES: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The cells of a shape beside the scheme cells that a theme reads.
const READ: [&str; 12] = [
    "VariationColorIndex",
    "VariationStyleIndex",
    "QuickStyleType",
    "QuickStyleFillColor",
    "QuickStyleLineColor",
    "QuickStyleFontColor",
    "QuickStyleShadowColor",
    "QuickStyleFillMatrix",
    "QuickStyleLineMatrix",
    "QuickStyleFontMatrix",
    "QuickStyleEffectsMatrix",
    "QuickStyleVariation",
];

/// Direct cells that hold a `THEMEVAL()`: one or more of each kind of property, and `TextBkgnd`, which no property covers.
const ASKED: [&str; 28] = [
    "FillForegnd",
    "FillBkgnd",
    "FillForegndTrans",
    "FillPattern",
    "FillGradientEnabled",
    "FillGradientDir",
    "FillGradientAngle",
    "LineColor",
    "LineWeight",
    "LineCap",
    "CompoundType",
    "LinePattern",
    "Rounding",
    "BeginArrow",
    "EndArrow",
    "LineColorTrans",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShdwPattern",
    "ShapeShdwOffsetX",
    "ShapeShdwBlur",
    "GlowColor",
    "ReflectionSize",
    "BevelTopType",
    "SketchEnabled",
    "SketchAmount",
    "UseGroupGradient",
    "TextBkgnd",
];

const HARBOUR: &str = "{11111111-2222-4333-8444-555555555555}";
const MEADOW: &str = "{66666666-7777-4888-9999-AAAAAAAAAAAA}";

/// The cells a shape is asked for: the direct ones, a character row's and two stops of a gradient.
fn asked() -> Vec<CellAddr> {
    let mut cells: Vec<CellAddr> = ASKED.iter().map(|cell| CellAddr::direct(cell)).collect();
    cells.extend(["Color", "Font", "Style"].map(|cell| CellAddr::in_row("Character", None, RowKey::Ix(0), cell)));
    for ix in [0, 1] {
        cells.extend(["GradientStopColor", "GradientStopPosition"].map(|cell| CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), cell)));
    }
    cells
}

/// A shape whose every cell of [`asked`] is the theme's.
fn themed(id: u32) -> ShapeBuilder {
    let shape = ASKED.iter().fold(ShapeBuilder::new(id), |shape, cell| shape.formula(cell, "THEMEVAL()", "Themed"));
    let shape = ["Color", "Font", "Style"]
        .iter()
        .fold(shape, |shape, cell| shape.row_formula("Character", None, RowKey::Ix(0), cell, "THEMEVAL()", "Themed"));
    [0, 1].into_iter().fold(shape, |shape, ix| {
        ["GradientStopColor", "GradientStopPosition"]
            .iter()
            .fold(shape, |shape, cell| shape.row_formula("FillGradient", None, RowKey::Ix(ix), cell, "THEMEVAL()", "Themed"))
    })
}

/// A themed shape that selects the theme 40 in each scheme cell.
fn on_theme(id: u32) -> ShapeBuilder {
    SCHEMES.iter().fold(themed(id), |shape, cell| shape.cell(cell, "40"))
}

/// A themed shape that reads its page's scheme cells.
fn on_the_pages(id: u32) -> ShapeBuilder {
    SCHEMES.iter().fold(themed(id), |shape, cell| shape.cell(cell, "65534"))
}

/// A document of `page` with a root style, the theme 40 and another numbered 41, and two masters that give a colour set each, with the parts of the sets.
fn document(page: PageBuilder) -> Document {
    let set = |name: &str, hex: &str| {
        let rows = [
            "msvThemeDarkColor",
            "msvThemeLightColor",
            "msvThemeAccentColor",
            "msvThemeAccentColor2",
            "msvThemeBackgroundColor",
            "msvThemeVariantColor2",
        ];
        let shape = rows.iter().fold(ShapeBuilder::new(5), |shape, row| shape.row_cell("User", None, RowKey::name(row), "Value", hex));
        MasterBuilder::new().name(name).shape(shape)
    };
    let root = |style: StyleBuilder| {
        style.cell("FillForegnd", "#3C5A78").cell("LineWeight", "0.02").cell("TextBkgnd", "#0A0B0C").cell("ShdwForegnd", "RGB(ObjType,2,3)")
    };
    let mut doc = DocBuilder::new().root(root).master(1, set("Harbour", "#A01020")).master(2, set("Meadow", "#20B030")).page(1, page).build();
    for (at, guid) in [HARBOUR, MEADOW].iter().enumerate() {
        Arc::make_mut(doc.masters.get_mut(at).unwrap()).unique_id = Some((*guid).into());
    }
    let mut theme = ThemeXml::default();
    // The second effect is a shadow in the color that the shape selects for its shadow.
    theme.effects[1] = effect(Some((50800, 12700, 5_400_000, &scheme_clr("phClr", &[("alpha", 38000)]))));
    doc.themes.push(theme.part());
    doc.themes.push(ThemeXml { scheme: 41, colours: ["135790"; 12], ..theme.clone() }.part());
    doc.themes.push(theme.custom_part(HARBOUR));
    doc.themes.push(theme.custom_part(MEADOW));
    doc
}

fn page_on_theme() -> PageBuilder {
    SCHEMES.iter().fold(PageBuilder::new(), |page, cell| page.cell(cell, "40"))
}

/// Shapes that differ in one thing a theme reads at a time, each beside one that is the same but for that.
fn every_look() -> Document {
    let mut id = 0;
    let mut next = || {
        id += 10;
        id
    };
    let mut page = page_on_theme();
    for cell in READ {
        for value in ["0", "1", "2", "3", "4", "8", "14", "100", "101", "102", "106", "200", "255", "65534"] {
            page =
                page.shape(on_theme(next()).cell(cell, value).cell("QuickStyleFillColor", if cell == "QuickStyleFillColor" { value } else { "2" }));
            page = page.shape(on_the_pages(next()).cell("QuickStyleEffectsMatrix", "1").cell("QuickStyleFontMatrix", "1").cell(cell, value));
        }
    }
    for cell in SCHEMES {
        for value in ["0", "40", "41", "77", "65534", "65535"] {
            page = page.shape(on_theme(next()).cell("QuickStyleFillMatrix", "2").cell("QuickStyleLineMatrix", "2").cell(cell, value));
        }
    }
    // A line is a connector, with the connector scheme's lists. A custom colour set is the one its call names.
    let line = |shape: ShapeBuilder| shape.cell("BeginX", "0").cell("BeginY", "0").cell("EndX", "1").cell("EndY", "1");
    for matrix in ["1", "2", "101"] {
        for effects in ["40", "0"] {
            let styled = |shape: ShapeBuilder| shape.cell("QuickStyleLineMatrix", matrix).cell("ConnectorSchemeIndex", effects);
            page = page.shape(styled(on_theme(next()))).shape(line(styled(on_theme(next()))));
        }
    }
    for set in [HARBOUR, MEADOW, "{00000000-0000-4000-8000-000000000000}"] {
        page = page.shape(on_theme(next()).cell("QuickStyleFillColor", "2").formula("ColorSchemeIndex", &format!("USE({set})"), "65535"));
    }
    // A member with no scheme cell of its own reads its group's, and the next group's member the page's.
    for scheme in ["41", "65534"] {
        let at = next();
        let group = SCHEMES.iter().fold(themed(at).group(), |group, cell| group.cell(cell, scheme)).cell("VariationColorIndex", "1");
        page = page.shape(group.child(themed(at + 1).cell("QuickStyleFillColor", "101")));
    }
    // A shape that follows no theme reads the root style's cells, one of which is words that make a colour of the shape that asks.
    page = page.shape(themed(next()).cell("ObjType", "9")).shape(themed(next()).cell("ObjType", "200"));
    document(page)
}

/// Every shape of page 1 and every member of its groups.
fn sheets(doc: &Document) -> Vec<SheetRef> {
    let mut all = Vec::new();
    for (at, shape) in doc.page(1).unwrap().shapes.iter().enumerate() {
        let top = ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap());
        all.extend((0..shape.children.len()).map(|member| SheetRef::Shape(top.child(u32::try_from(member).unwrap()))));
        all.push(SheetRef::Shape(top));
    }
    all
}

fn context() -> EvalCtx {
    EvalCtx::new(EvalOptions::default(), Budget::default())
}

#[test]
fn an_answer_kept_for_a_look_is_what_each_sheet_of_it_works_out_alone() {
    let doc = every_look();
    let mut kept_in = context();
    let mut keeper = Evaluator::new(&doc, &mut kept_in);
    let mut differing = HashSet::new();
    // Twice over: the second time every answer is a kept one.
    for round in 0..2 {
        for sheet in sheets(&doc) {
            let mut alone_in = context();
            let mut alone = Evaluator::new(&doc, &mut alone_in);
            for addr in asked() {
                let at = CellAddress::new(sheet.clone(), addr);
                let answer = keeper.theme_answer(&at).expect("the formula is a call with no argument");
                let want = alone.evaluate(&at);
                assert_eq!(answer, want, "round {round}: {:?} of {:?}", at.addr, at.sheet);
                differing.insert(format!("{:?} {want:?}", at.addr));
            }
        }
    }
    assert!(differing.len() > 100, "the looks have answers that differ: {}", differing.len());
}

/// The names of the cells that `work` looks up on `asking`, and of those it looks up on a group or a page above it. What a drawing has once for all its sheets (the styles, the masters of the colour
/// sets) is no part of a look.
fn read_by(asking: &SheetRef, work: impl FnOnce()) -> (HashSet<String>, HashSet<String>) {
    let (mut own, mut above) = (HashSet::new(), HashSet::new());
    for (sheet, addr) in diacraft_doc::work::cells_looked_up(work) {
        let of_a_page = match &sheet {
            SheetRef::Page(_) => true,
            SheetRef::Shape(at) => matches!(at.owner, Owner::Page(_)),
            _ => false,
        };
        if sheet == *asking {
            own.insert(addr.cell.as_str().to_owned());
        } else if of_a_page {
            above.insert(addr.cell.as_str().to_owned());
        }
    }
    (own, above)
}

/// A cell that the theme reads and a look does not hold would give one sheet another's answer. So the cells that working an answer out reads are held to those that finding a kept one does.
#[test]
fn finding_a_kept_answer_reads_every_cell_of_the_sheet_that_working_it_out_does() {
    let doc = every_look();
    let all = sheets(&doc);
    // As a drawing asks: a cell that a formula names is read again each time, where a recalculation remembers the ones it has read.
    let as_drawn = || EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::default());
    let mut kept_in = as_drawn();
    let mut keeper = Evaluator::new(&doc, &mut kept_in);
    let (mut read, mut read_above) = (HashSet::new(), HashSet::new());
    for (sheet, other) in all.iter().zip(all.iter().cycle().skip(1)) {
        let mut alone_in = as_drawn();
        let mut alone = Evaluator::new(&doc, &mut alone_in);
        for addr in asked() {
            let [at, elsewhere] = [sheet, other].map(|sheet| CellAddress::new(sheet.clone(), addr.clone()));
            // Kept the first time. Another sheet is asked after it, so that the look of this one is read again.
            keeper.theme_answer(&at);
            keeper.theme_answer(&elsewhere);
            let (by_look, _) = read_by(sheet, || drop(keeper.theme_answer(&at)));
            let (worked_out, above) = read_by(sheet, || drop(alone.evaluate(&at)));
            let missed: Vec<&String> = worked_out.difference(&by_look).collect();
            assert!(missed.is_empty(), "{addr:?} of {sheet:?} is worked out from cells that its look leaves out: {missed:?}");
            read.extend(worked_out);
            read_above.extend(above);
        }
    }
    let unread: Vec<&&str> = SCHEMES.iter().chain(&READ).filter(|cell| !read.contains(**cell)).collect();
    assert!(unread.is_empty(), "no answer of these sheets is worked out from {unread:?}");
    // Of a group or a page only the numbers of the scheme and of the variant are read, and a look holds what they give.
    let of_a_scheme = |cell: &String| SCHEMES.contains(&cell.as_str()) || READ[..2].contains(&cell.as_str());
    assert!(!read_above.is_empty() && read_above.iter().all(of_a_scheme), "{read_above:?}");
}

#[test]
fn the_sheets_of_one_look_cost_a_few_steps_each_after_the_first() {
    const SHEETS: u32 = 1_000;
    let styled = |id: u32| {
        on_the_pages(id)
            .cell("QuickStyleFillColor", "2")
            .cell("QuickStyleFillMatrix", "2")
            .cell("QuickStyleLineMatrix", "2")
            .cell("QuickStyleVariation", "2")
    };
    let doc = document((0..SHEETS).fold(page_on_theme(), |page, i| page.shape(styled(i + 1))));
    let steps = |kept: bool| {
        let mut ctx = context();
        let mut evaluator = Evaluator::new(&doc, &mut ctx);
        for sheet in sheets(&doc) {
            for addr in asked() {
                let at = CellAddress::new(sheet.clone(), addr);
                if kept {
                    evaluator.theme_answer(&at)
                } else {
                    Some(evaluator.evaluate(&at))
                };
            }
        }
        ctx.stats.steps
    };
    let (each, kept) = (steps(false), steps(true));
    eprintln!("{SHEETS} sheets of one look, {} cells each: {each} steps worked out one by one, {kept} kept by look", asked().len());
    assert!(kept * 8 < each, "{kept} steps for {SHEETS} sheets of one look, against {each} with nothing kept");
}

#[test]
fn a_cell_with_any_other_formula_has_no_answer_by_look() {
    let page = page_on_theme().shape(
        on_theme(1)
            .formula("FillForegnd", "THEMEVAL(\"FillColor\")", "Themed")
            .formula("LineColor", "THEMEGUARD(THEMEVAL())", "Themed")
            .formula("LineWeight", "Width*THEMEVAL()", "Themed")
            .formula("FillPattern", "Sheet.2!THEMEVAL()", "Themed")
            .cell("LineCap", "1"),
    );
    let doc = document(page.shape(on_theme(2)));
    let mut ctx = context();
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    for cell in ["FillForegnd", "LineColor", "LineWeight", "FillPattern", "LineCap", "Width"] {
        assert_eq!(evaluator.theme_answer(&CellAddress::new(sheet.clone(), CellAddr::direct(cell))), None, "{cell}");
    }
    assert!(evaluator.theme_answer(&CellAddress::new(sheet, CellAddr::direct("FillBkgnd"))).is_some());
}

#[test]
fn nothing_is_kept_of_an_answer_the_steps_ran_out_on_and_a_full_table_says_so() {
    let doc = document(page_on_theme().shape(on_theme(1).cell("QuickStyleFillMatrix", "2")).shape(on_theme(2).cell("QuickStyleFillMatrix", "3")));
    let at = |shape: u32, cell: &str| CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), shape)), CellAddr::direct(cell));
    let whole = Evaluator::new(&doc, &mut context()).evaluate(&at(0, "FillForegnd"));
    for steps in 0..200 {
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::with_steps(steps));
        let mut evaluator = Evaluator::new(&doc, &mut ctx);
        let first = evaluator.theme_answer(&at(0, "FillForegnd")).unwrap();
        assert!(first == whole || matches!(first, Value::Error(_)) || evaluator.exhausted(), "{steps} steps: {first:?}");
        evaluator.grant_steps(10_000);
        let again = evaluator.theme_answer(&at(0, "FillForegnd")).unwrap();
        assert!(again == whole || matches!(again, Value::Error(_)), "{steps} steps, then more: {again:?}");
    }
    let mut ctx = context();
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    evaluator.keep_theme_answers(1);
    let one = evaluator.theme_answer(&at(0, "FillForegnd"));
    assert!(!evaluator.theme_answers_full(), "one look and one answer are kept");
    let other = evaluator.theme_answer(&at(1, "FillForegnd"));
    assert!(evaluator.theme_answers_full(), "there is no room for a second look");
    assert_eq!(
        (one, other),
        (Some(whole), Some(Evaluator::new(&doc, &mut context()).evaluate(&at(1, "FillForegnd")))),
        "and it is answered all the same"
    );
}
