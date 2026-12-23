use super::*;

/// An empty folder of the test's own under the temporary folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-previews-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

/// The recipes of the repository.
fn committed() -> Vec<recipe::Recipe> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/engine/src/template/previews.txt");
    recipe::parse(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The masters a recipe places, each once, in the order it first places them.
fn masters_of(recipe: &recipe::Recipe) -> Vec<&str> {
    let mut seen = std::collections::HashSet::new();
    recipe.steps.iter().filter_map(recipe::Step::master).filter(|m| seen.insert(*m)).collect()
}

#[test]
fn the_arguments_ask_for_a_write_or_a_check() {
    let write = parse_args(&os(&["--recipes", "r.txt", "--out", "p", "--table", "t.rs"])).unwrap();
    assert_eq!(write.mode, Mode::Write { out: "p".into(), only: None, sheet: None, pages: None });
    let some =
        parse_args(&os(&["--recipes", "r.txt", "--out", "p", "--table", "t.rs", "--only", "a,b", "--sheet", "s.png", "--pages", "look"])).unwrap();
    assert_eq!(
        some.mode,
        Mode::Write { out: "p".into(), only: Some(vec!["a".into(), "b".into()]), sheet: Some("s.png".into()), pages: Some("look".into()) }
    );
    let check = parse_args(&os(&["--check", "p", "--table", "t.rs", "--recipes", "r.txt"])).unwrap();
    assert_eq!((check.mode, check.recipes, check.table), (Mode::Check { dir: "p".into() }, "r.txt".into(), "t.rs".into()));
    for wrong in [
        &["--recipes", "r", "--table", "t"][..],
        &["--recipes", "r", "--out", "p"],
        &["--recipes", "r", "--out", "p", "--check", "p", "--table", "t"],
        &["--recipes", "r", "--check", "p", "--table", "t", "--only", "a"],
        &["--recipes", "r", "--check", "p", "--table", "t", "--pages", "a"],
        &["--recipes", "r", "--out", "p", "--table", "t", "--out", "q"],
        &["--recipes", "r", "--out", "", "--table", "t"],
        &["--recipes", "r", "--out", "p", "--table"],
        &["--other", "x"],
    ] {
        assert_eq!(parse_args(&os(wrong)), Err(USAGE.to_owned()), "{wrong:?}");
    }
}

/// A drawing of a template with words in its shapes is drawn with none: the renderer lays out no text, where the same drawing drawn with its words lays out
/// some, and the picture is the template's own paper and shapes.
#[test]
fn a_recipe_is_drawn_with_no_words() {
    let recipes = recipe::parse(
        "template basic_flowchart\ndrop start terminator 2 7\ndrop step process 2 5.5\nlink start step\n\
             run shape.set_text {\"id\": \"@step\", \"text\": \"Words that are not drawn\"}\n",
    )
    .unwrap();
    let drawing = draw::make(&recipes[0]).unwrap();
    let mut with_words = draw::renderer();
    with_words.set_words(true);
    let ink = draw::ink_box(&mut with_words, &drawing.doc, drawing.page).unwrap();
    draw::picture(&mut with_words, &drawing.doc, drawing.page, ink, picture::TWICE, 8).unwrap();
    assert!(with_words.texts_laid_out() > 0, "the control: the drawing has words");
    let file = draw::pictures(&drawing).unwrap();
    assert_eq!((file.width, file.height), FILE);
    let mut silent = draw::renderer();
    let ink = draw::ink_box(&mut silent, &drawing.doc, drawing.page).unwrap();
    let twice = draw::picture(&mut silent, &drawing.doc, drawing.page, ink, picture::TWICE, 8).unwrap();
    assert_eq!(silent.texts_laid_out(), 0, "no text is laid out");
    assert_eq!(twice.pixels[0], draw::PAPER, "the corner is the frame's paper");
    let drawn = twice.pixels.iter().filter(|p| **p != draw::PAPER).count();
    assert!(drawn > twice.pixels.len() / 20, "the shapes are drawn: {drawn} pixels");
}

/// A calendar dropped takes today's date from the session's clock, which the generator pins: the month it shows is the one of [`draw::MADE_AT`] whatever
/// day the picture is made on.
#[test]
fn the_drawings_are_made_on_a_pinned_day() {
    let recipes = recipe::parse("template calendar\ndrop month calendar.month 4 4\n").unwrap();
    let drawing = draw::make(&recipes[0]).unwrap();
    let units = diacraft_engine::template::find("calendar").unwrap().first.units.word();
    let mut s = diacraft_engine::Session::new();
    s.pin_clock(Some(draw::MADE_AT));
    s.execute("file.new", &serde_json::json!({ "template": "calendar", "units": units })).unwrap();
    s.execute("shape.drop", &serde_json::json!({ "master": "calendar.month", "stencil": "calendar", "page": 1, "x": 4, "y": 4 })).unwrap();
    // Drawn with its words, the month's name and days are those of the day the drawing was made on.
    let shown = |doc: &diacraft_engine::doc::Document| {
        let mut renderer = diacraft_render::Renderer::new();
        let view = diacraft_render::View::fit_page(doc, 1, 10.0).unwrap();
        renderer.render(doc, 1, &view).rgba_premul
    };
    assert!(shown(&drawing.doc) == shown(s.document().unwrap()), "the recipe's month is the month of the pinned day");
}

#[test]
fn a_master_of_another_stencil_and_a_template_not_listed_are_refused() {
    let other = recipe::parse("template basic_flowchart\ndrop a crows-foot.entity 2 2\n").unwrap();
    assert!(draw::make(&other[0]).err().unwrap().contains("is no master of the template's stencils"));
    let unknown = recipe::parse("template no_such_template\ndrop a process 2 2\n").unwrap();
    assert!(draw::make(&unknown[0]).err().unwrap().contains("is not a template the catalogue lists"));
    let refused = recipe::parse("template basic_flowchart\ndrop a process 2 2\nrun shape.size {\"ids\": [\"@b\"]}\n").unwrap();
    assert!(draw::make(&refused[0]).err().unwrap().contains("step 2: `\"@b\"]}` names no shape"));
}

/// Every recipe of the repository is for a template the catalogue lists, places between one and twelve masters (a Gantt chart's frame builds its own
/// rows and bars), all of its own stencils, and makes its drawing.
#[test]
fn every_committed_recipe_makes_its_drawing_from_its_own_masters() {
    let recipes = committed();
    assert!(!recipes.is_empty());
    for r in &recipes {
        let masters = masters_of(r);
        assert!((1..=12).contains(&masters.len()), "{}: {} masters", r.template, masters.len());
        draw::make(r).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// The check fails on a picture that is missing, one that is stale, a file that is no recipe's and a table whose digest is another recipe's; it passes on
/// the folder a write made.
#[test]
fn the_check_names_a_missing_a_stale_and_a_left_over_picture_and_a_stale_table() {
    let dir = scratch("check");
    let paper = picture::encode(&picture::Rgb::filled(FILE.0, FILE.1, draw::PAPER)).unwrap();
    let mut boxed = picture::Rgb::filled(FILE.0, FILE.1, draw::PAPER);
    boxed.put(&picture::Rgb::filled(80, 60, [0x33, 0x66, 0x99]), 20, 20);
    let boxed = picture::encode(&boxed).unwrap();
    let made = vec![
        Made { template: "alpha".into(), digest: "0123456789abcdef".into(), png: paper.clone() },
        Made { template: "beta".into(), digest: "fedcba9876543210".into(), png: boxed.clone() },
    ];
    let table = table_text(&made, "../previews");
    fs::write(dir.join("alpha.png"), &paper).unwrap();
    fs::write(dir.join("beta.png"), &boxed).unwrap();
    assert_eq!(faults(&made, &dir, &table, &table).unwrap(), Vec::<String>::new(), "what a write made");

    fs::remove_file(dir.join("alpha.png")).unwrap();
    fs::write(dir.join("beta.png"), &paper).unwrap();
    fs::write(dir.join("gamma.png"), &paper).unwrap();
    let old = table.replace("fedcba9876543210", "1111111111111111");
    let said = faults(&made, &dir, &old, &table).unwrap().join("\n");
    for words in [
        "`alpha`: no picture",
        "`beta`: the picture is stale",
        "gamma.png is no recipe's picture",
        "the table is not the one the recipes make: the recipe of beta is not the one drawn",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert!(!said.contains("`alpha`: the picture is stale"), "{said}");
    let heavy: Vec<Made> = (0..3).map(|n| Made { template: format!("t{n}"), digest: String::new(), png: vec![0; MAX_TOTAL_BYTES / 2] }).collect();
    assert!(within_cap(&heavy).unwrap_err().contains("past the cap of 600000"));
    assert!(within_cap(&heavy[..2]).is_ok(), "the cap itself is allowed");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_table_names_each_picture_from_its_crates_folder() {
    let made = vec![Made { template: "basic_flowchart".into(), digest: "0123456789abcdef".into(), png: Vec::new() }];
    let text = table_text(&made, "previews");
    let row = "    (\"basic_flowchart\", \"0123456789abcdef\", include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/previews/basic_flowchart.png\"))),\n";
    assert!(text.contains(row), "{text}");
    assert!(text.contains("#[rustfmt::skip]") && text.ends_with("];\n"));
    let root = scratch("from-crate");
    fs::create_dir_all(root.join("crates/ui-egui/src/backstage/template_previews")).unwrap();
    fs::write(root.join("crates/ui-egui/Cargo.toml"), "").unwrap();
    let table = root.join("crates/ui-egui/src/backstage/template_previews/table.rs");
    assert_eq!(pictures_from_crate(&table, &root.join("crates/ui-egui/previews")).unwrap(), "previews");
    assert_eq!(pictures_from_crate(&table, &root.join("assets/previews")).unwrap(), "../../assets/previews");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_digest_changes_with_the_recipe_and_not_with_its_comments() {
    let a = recipe::parse("template t\ndrop a process 1 1\n").unwrap();
    let b = recipe::parse("template t\n# a note\ndrop a  process 1 1\n").unwrap();
    let c = recipe::parse("template t\ndrop a process 1 1.5\n").unwrap();
    assert_eq!(digest_of(&a[0]), digest_of(&b[0]));
    assert_ne!(digest_of(&a[0]), digest_of(&c[0]));
    assert_eq!(digest_of(&a[0]).len(), DIGEST_DIGITS);
}
