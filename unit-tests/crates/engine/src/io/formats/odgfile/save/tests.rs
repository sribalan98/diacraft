use super::*;

use std::cell::Cell;

/// Runs `save` on `s` with the picture of a save drawn against `clock`, and puts the machine's clock back after.
fn with_clock<T>(s: &mut crate::Session, clock: fn() -> Clock, save: impl FnOnce(&crate::Session) -> T) -> T {
    s.picture_clock = clock;
    let out = save(s);
    s.picture_clock = Clock::system;
    out
}

/// A clock for which every deadline has passed by the time a frame looks: each reading is an hour after the one before.
fn past_every_deadline() -> Clock {
    Clock::stepping(std::time::Duration::from_secs(3_600))
}

/// A drawing whose picture has something to lose to a deadline: forty boxes, each with a label, on the first page.
fn labelled_boxes() -> crate::Session {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    for k in 0..40u32 {
        let (x, y) = (1.0 + f64::from(k % 8), 1.0 + f64::from(k / 8));
        let made = s.execute("shape.drop", &serde_json::json!({ "master": "rectangle", "page": page, "x": x, "y": y })).unwrap();
        s.execute("shape.set_text", &serde_json::json!({ "id": made["id"], "text": format!("Step {k}") })).unwrap();
    }
    s
}

/// **A save writes the same bytes whatever the clock says.** The picture of the first page that an `.odg` and a `.diacraft` save write is drawn within a budget of
/// work, never of time: the same drawing saved with a clock for which every deadline has passed gives the file it gives with the machine's clock.
#[test]
fn a_save_writes_the_same_bytes_when_every_deadline_has_passed() {
    let mut s = labelled_boxes();
    let doc = Arc::new(s.document().unwrap().clone());
    let odg = |s: &crate::Session| save_model("file.save_as", s, &doc, Variant::Drawing, Options::default()).unwrap();
    let (plain, late) = (odg(&s), with_clock(&mut s, past_every_deadline, odg));
    assert!(plain.edited && plain.warnings.is_empty() && late.warnings.is_empty(), "{:?} {:?}", plain.warnings, late.warnings);
    let odg_same = plain.bytes == late.bytes;
    let native =
        |s: &crate::Session| crate::nativefile::save::save("file.save_as", s, &doc, None, diacraft_native::Kind::Drawing, true, None).unwrap();
    let (plain, late) = (native(&s), with_clock(&mut s, past_every_deadline, native));
    assert!(plain.warnings.is_empty() && late.warnings.is_empty(), "{:?} {:?}", plain.warnings, late.warnings);
    let native_same = plain.bytes == late.bytes;
    assert!(odg_same && native_same, "the same file with every deadline passed: .odg {odg_same}, .diacraft {native_same}");
}

/// A drawing of `count` boxes that each hold the same text of 16,200 characters: the text is laid out once, and painted for every box.
fn the_same_long_text_in(count: usize) -> crate::Session {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let made = s.execute("shape.drop", &serde_json::json!({ "master": "rectangle", "page": page, "x": 4.0, "y": 4.0 })).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let long = "The quick brown fox jumps over the lazy dog. ".repeat(360);
    s.execute("shape.set_text", &serde_json::json!({ "id": id, "text": long })).unwrap();
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let template = page.shapes.iter().find(|x| x.id == id).unwrap().clone();
        for k in 1..count {
            page.shapes.push(Arc::new(diacraft_doc::Shape { id: id + u32::try_from(k).unwrap(), ..(*template).clone() }));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// The hostile drawing: the same long text in three hundred boxes is five million glyphs to paint (laid out once). A picture drawn by the clock would
/// stop wherever the machine's speed left it, and one drawn with no limit would take thirteen seconds for two thousand boxes. **The picture of a save
/// is cut by its work, at the box the drawing sets, within the preview's budget**: the same bytes with every deadline passed, and the frame says what
/// the budget left out.
#[test]
fn the_picture_of_a_hostile_drawing_is_cut_by_its_work_and_a_save_of_it_is_the_same_file_whatever_the_clock_says() {
    let mut s = the_same_long_text_in(300);
    let doc = Arc::new(s.document().unwrap().clone());
    let (rendered, work) = render_thumbnail(&doc, Limits::preview(), Clock::system()).unwrap();
    assert!(work <= diacraft_render::limits::PREVIEW_MAX_WORK, "{work}");
    assert!(rendered.count(diacraft_render::SkipKind::WorkLimit) >= 1, "{:?}", rendered.skipped);
    let timed = [diacraft_render::SkipKind::FrameBudget, diacraft_render::SkipKind::TextBudget];
    assert!(timed.iter().all(|k| rendered.count(*k) == 0), "{:?}", rendered.skipped);
    let odg = |s: &crate::Session| save_model("file.save_as", s, &doc, Variant::Drawing, Options::default()).unwrap();
    let (plain, late) = (odg(&s), with_clock(&mut s, past_every_deadline, odg));
    assert!(plain.warnings.is_empty(), "the picture was written: {:?}", plain.warnings);
    assert!(plain.bytes == late.bytes, "the .odg of the hostile drawing written with every deadline passed is another file");
    let native =
        |s: &crate::Session| crate::nativefile::save::save("file.save_as", s, &doc, None, diacraft_native::Kind::Drawing, true, None).unwrap();
    assert!(native(&s).bytes == with_clock(&mut s, past_every_deadline, native).bytes, "the .diacraft is the same file");
}

/// The clock a test gives its session is the one the picture of a save is drawn against: within the window's limits, which hold times, the picture drawn with every deadline passed is
/// the bare paper, and another picture than the one the machine's clock gives (so the test above has a clock that reaches the renderer).
#[test]
fn the_clock_a_test_holds_reaches_the_picture() {
    let mut s = labelled_boxes();
    let doc = Arc::new(s.document().unwrap().clone());
    let window = |clock: Clock| thumbnail_with(&doc, Limits::default(), clock).unwrap();
    assert_ne!(window(Clock::system()), window(past_every_deadline()));
    // And each save that draws the picture asks the session for its clock, once.
    thread_local!(static ASKED: Cell<u32> = const { Cell::new(0) });
    fn counted() -> Clock {
        ASKED.set(ASKED.get() + 1);
        past_every_deadline()
    }
    with_clock(&mut s, counted, |s| save_model("file.save_as", s, &doc, Variant::Drawing, Options::default()).unwrap());
    assert_eq!(ASKED.replace(0), 1, "the save from the model");
    with_clock(&mut s, counted, |s| {
        crate::nativefile::save::save("file.save_as", s, &doc, None, diacraft_native::Kind::Drawing, true, None).unwrap()
    });
    assert_eq!(ASKED.get(), 1, "the .diacraft save");
}

/// The width and the height of a PNG, from its header: the signature, then the IHDR chunk with the two as big-endian numbers.
fn size_of(png: &[u8]) -> (u32, u32) {
    (u32::from_be_bytes([png[16], png[17], png[18], png[19]]), u32::from_be_bytes([png[20], png[21], png[22], png[23]]))
}

/// The thumbnail is at most 256 pixels on its long side whatever the page's size: a size that rounds up past it is a size the figure is made under.
#[test]
fn the_thumbnail_never_passes_256_pixels_whatever_the_size_of_the_page() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    for (w, h) in
        [(3.3, 2.0), (7.1, 7.1), (11.0, 8.5), (0.7, 12.3), (33.3, 3.0), (4.4, 4.4), (5.5, 1.1), (6.6, 9.9), (2.2, 2.2), (8.3, 11.7), (1.9, 1.3)]
    {
        s.execute("page.size", &serde_json::json!({ "width": w, "height": h })).unwrap();
        let (width, height) = size_of(&thumbnail(s.document().unwrap(), Clock::system()).unwrap());
        assert!(width.max(height) <= 256 && width.max(height) >= 250, "{w} x {h} inches: {width} x {height} pixels");
    }
}

/// The picture is of the first page that is not a background page, and of a background page only when there is no other.
#[test]
fn the_thumbnail_is_of_the_first_page_that_is_not_a_background() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    s.execute("page.add", &serde_json::json!({})).unwrap();
    let second_page = s.document().unwrap().pages.get(1).unwrap().id;
    s.execute("page.size", &serde_json::json!({ "page": second_page, "width": 4.0, "height": 2.0 })).unwrap();
    let first = size_of(&thumbnail(s.document().unwrap(), Clock::system()).unwrap());
    // The first page (the blank drawing's, taller than wide) is a background: the second, 4 by 2 inches, is the picture.
    s.edit("Test edit", |doc| {
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).background = true;
        Ok(())
    })
    .unwrap();
    let second = size_of(&thumbnail(s.document().unwrap(), Clock::system()).unwrap());
    assert_ne!(first, second);
    assert!(second.0 > second.1, "the page of 4 by 2 inches: {second:?}");
    // With every page a background, the first is drawn.
    s.edit("Test edit", |doc| {
        Arc::make_mut(doc.pages.get_mut(1).unwrap()).background = true;
        Ok(())
    })
    .unwrap();
    assert_eq!(size_of(&thumbnail(s.document().unwrap(), Clock::system()).unwrap()), first);
}

/// The words of a render that fails say what is true of the save: on a first save no picture was written (there was none to renew), and on any other
/// the file's own picture was kept; neither says what the other does, and both give the cause.
#[test]
fn the_words_of_a_picture_that_cannot_be_made_say_what_is_true_of_the_save() {
    let first = thumbnail_words(true, "the page has no size");
    assert_eq!(first, "the picture of the first page could not be made, so no thumbnail was written: the page has no size");
    let other = thumbnail_words(false, "the page has no size");
    assert_eq!(other, "the picture of the first page in the file was not renewed: the page has no size");
    assert!(!first.contains("renewed") && !other.contains("no thumbnail was written"));
}

/// A refusal for want of memory says the one reason of a limit of size, with no count of the limit or of what the engine holds, and asks for an undo only when the drawing
/// has a change to take back; every other refusal says the way out, and the way out is never cut from a cause that is long.
#[test]
fn a_refusal_for_memory_says_one_reason_and_every_other_says_the_way_out() {
    let memory = WriteError::Limit { what: "bytes of memory a save holds (the model and the file read again beside it)", max: 0 };
    let said = refusal("file.save", &memory, false, false).to_string();
    assert!(said.contains(crate::odgfile::flatten::TOO_MUCH) && !said.chars().any(|c| c.is_ascii_digit()), "{said}");
    assert!(
        !said.contains("edit.undo") && said.ends_with(MEMORY_WAY_OUT),
        "nothing was changed, and the way out is a file of DiaCraft's own: {said}"
    );
    let changed = refusal("file.save", &memory, false, true).to_string();
    assert!(changed.contains("undo the change (edit.undo) to save as an .odg."), "{changed}");
    let other = WriteError::Limit { what: "attributes written", max: 5 };
    let words = refusal("file.save", &other, false, true).to_string();
    assert!(words.contains("attributes written"), "{words}");
    // A drawing too large for the file names no other type here: the command does, which knows the ones that have the room.
    assert!(words.ends_with(UNDO_TO_SAVE) && words.contains("edit.undo") && words.chars().count() <= MOST_SHOWN + 1, "{words}");
    // With nothing changed, the same cause asks for no undo.
    let opened = refusal("file.save", &other, false, false).to_string();
    assert!(opened.ends_with(NOTHING_WRITTEN) && !opened.contains("edit.undo"), "{opened}");
    let dashed = refusal("file.save", &WriteError::Unsupported("a dashed line"), false, false).to_string();
    assert!(dashed.contains("saving does not yet write this change: a dashed line"), "{dashed}");
    // Every other refusal says the way out, and a cause too long for the words is cut and the way out is not.
    for said in [dashed, refused_words(&"x".repeat(5_000), false)] {
        assert!(said.ends_with(WAY_OUT) && said.contains("edit.undo") && said.chars().count() <= MOST_SHOWN + 1, "{said}");
    }
    assert!(said.chars().count() <= MOST_SHOWN + 1 && changed.chars().count() <= MOST_SHOWN + 1);
}

/// **A drawing of more shapes than the memory of a save holds is refused by Save As in words, and a `.diacraft` file of it is saved.** In 10 MiB one Task of the BPMN
/// stencil is saved as an `.odg` and twenty-four are not (they are in 16 MiB), as about 300 are and more are not in the memory a save has (`docs/commands/file.md`): the
/// words give the reason and the way out, no file is left, and the way out holds every shape.
#[test]
fn a_drawing_of_too_many_tasks_for_an_odg_is_refused_in_words_and_a_diacraft_holds_it() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-too-many-tasks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let tasks = |count: u32| {
        let mut s = crate::Session::isolated();
        s.execute("file.new", &serde_json::json!({ "units": "us" })).unwrap();
        for k in 0..count {
            let (x, y) = (1.0 + f64::from(k % 6) * 1.5, 1.0 + f64::from(k / 6) * 1.25);
            s.execute("shape.drop", &serde_json::json!({ "page": 1, "master": "bpmn.task", "x": x, "y": y })).unwrap();
        }
        s
    };
    let save_odg = |s: &mut crate::Session, name: &str| {
        crate::tally::io::set_memory_override(Some(10 * 1024 * 1024));
        let saved = s.execute("file.save_as", &serde_json::json!({ "path": path(name) }));
        crate::tally::io::set_memory_override(None);
        saved.map(|_| ()).map_err(|e| e.to_string())
    };
    let one = save_odg(&mut tasks(1), "one.odg");
    let mut many = tasks(24);
    let refused = save_odg(&mut many, "many.odg");
    let left = dir.join("many.odg").exists();
    let native = many.execute("file.save_as", &serde_json::json!({ "path": path("many.diacraft") })).map(|_| ());
    let mut again = crate::Session::isolated();
    let opened = again.execute("file.open", &serde_json::json!({ "path": path("many.diacraft") })).map(|_| ());
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(one, Ok(()), "one Task is saved in the same memory");
    let refused = refused.expect_err("twenty-four Tasks are more than the memory holds");
    let words = "save it as a .vsdx file or a .diacraft file (Save As): the drawing could not be saved: as an .odg this drawing needs more work or memory than a save may take";
    assert!(refused.contains(words), "{refused}");
    assert!(!left, "a save that is refused leaves no file");
    native.expect("the way out the words give");
    opened.expect("the file of the way out opens");
    let shapes = |s: &crate::Session| s.document().unwrap().pages.get(0).unwrap().shapes.len();
    assert_eq!((shapes(&many), shapes(&again)), (24, 24));
}

/// A group with no name that holds data is refused in words of its own: the group first (the window shows the first 300 characters), the ways out that hold
/// whatever was done last, and nothing to undo. A page that shares its name is named by its number among them, and a page's name too long
/// for a message, or holding control characters, is cut and escaped.
#[test]
fn a_group_with_no_name_that_holds_data_is_refused_by_the_group_and_says_no_undo() {
    let group = |page: &str, page_nth: u32, nth: u32| WriteError::Group { page: page.to_owned(), page_nth, nth, why: "the writer's own cause" };
    let said = |e: &WriteError| refusal("file.save", e, false, true).to_string();
    let package = said(&group("Page-1", 1, 2));
    assert!(package.contains("the group with no name numbered 2 on the page \"Page-1\" has data of its own or a link to a master"), "{package}");
    assert!(package.contains("an .odg keeps only under the group's name. Name it, put its data on a shape beside it"), "{package}");
    assert!(package.ends_with("or use Save As for a .diacraft file, which holds it. Nothing was written."), "{package}");
    assert!(!package.contains("Undo") && !package.contains("edit.undo") && !package.contains("flat file"), "{package}");
    assert!(!package.contains("the writer's own cause"), "the writer's own words are the library's and the command line's: {package}");
    assert!(package.chars().count() <= 300 + "`file.save` failed: ".len(), "{} characters: {package}", package.chars().count());
    let third = said(&group("Page-1", 3, 1));
    assert!(third.contains("on the page \"Page-1\" (the page numbered 3 of that name) has data"), "{third}");
    let hostile = said(&group(&format!("{}\u{1b}[2J", "x".repeat(5_000)), 1, 1));
    assert!(hostile.chars().count() <= MOST_SHOWN && !hostile.chars().any(|c| c == '\u{1b}'), "{} characters", hostile.chars().count());
    assert!(hostile.ends_with("Nothing was written.") && hostile.contains("\u{2026}"), "the name is cut and the way out is whole: {hostile}");
}

/// A save the file cannot make as another kind of document is not one a change of the drawing caused, so it does not say to undo
/// a change; it says what the writer says, that nothing was written, and what to do.
#[test]
fn a_refusal_to_save_as_another_kind_does_not_tell_a_person_to_undo_a_change() {
    let cause =
        WriteError::MediaType("the manifest has no root entry (a row for the package itself, with the full path /) to state the media type in");
    let words = refusal("file.save", &cause, false, false).to_string();
    assert!(words.contains("no root entry") && words.contains("Nothing was written") && words.contains("another file"), "{words}");
    assert!(!words.contains("edit.undo") && !words.contains("Undo"), "{words}");
    assert!(words.ends_with(KIND_WAY_OUT) && words.chars().count() <= MOST_SHOWN + 1, "{words}");
    // Every other cause of a refusal still says to undo.
    let other = refusal("file.save", &WriteError::Unsupported("a dashed line"), false, true).to_string();
    assert!(other.contains("edit.undo"), "{other}");
}

/// The save of a drawing that came from a flat file writes a flat document: unedited, the file's own bytes and no edit, and the words of
/// a refusal say the way out of a flat file. No thumbnail is rendered for it (a flat file has none), whatever the caller asked.
#[test]
fn a_drawing_that_came_from_a_flat_file_is_saved_as_a_flat_file_and_unedited_as_its_own_bytes() {
    const FLAT: &str = concat!(
        r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
        r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
        r#"<office:body><office:drawing><draw:page draw:name="p"/></office:drawing></office:body></office:document>"#
    );
    let (doc, report) = diacraft_odg::read(FLAT.as_bytes(), &diacraft_odg::Limits::default()).unwrap();
    let source = OpenFile::new(std::path::Path::new("/x/a.fodg"), FLAT.as_bytes().to_vec()).with_odg(OdgState::new(report.index));
    for dirty in [false, true] {
        let saved = save("file.save", &Arc::new(doc.clone()), &source, dirty, Beside::default(), None, Options::default()).unwrap();
        assert_eq!(saved.bytes, FLAT.as_bytes(), "dirty {dirty}: the file's own bytes");
        assert!(!saved.edited && saved.warnings.is_empty(), "dirty {dirty}: {:?}", saved.warnings);
    }
    // The way out of a refusal is a flat file's, in the words of the odg way out and with its limit, and every cause says it.
    let flat = refused_words("a page added", true);
    assert!(flat.ends_with(FLAT_WAY_OUT) && flat.contains("edit.undo") && !flat.contains(".odg"), "{flat}");
    assert_eq!(
        FLAT_WAY_OUT,
        " Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save."
    );
    assert!(!FLAT_WAY_OUT.contains("until saving in other formats is written"), "Save As writes a flat drawing as a .diacraft file now");
    assert!(refused_words("a page added", false).ends_with(WAY_OUT));
    // **The way out of an `.odg` names Save As too**: no way out says saving in other formats is still to be written.
    assert_eq!(
        WAY_OUT,
        " Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save."
    );
    for words in [WAY_OUT, WAY_OUT_REDO, WAY_OUT_REDO_STYLE, FLAT_WAY_OUT, FLAT_WAY_OUT_REDO, FLAT_WAY_OUT_REDO_STYLE] {
        assert!(
            !words.contains("until saving in other formats is written") && words.contains("use Save As to save the drawing as a .diacraft file"),
            "{words}"
        );
    }
    let redo = refused_words(&format!("x {}", crate::odgfile::flatten::PUT_BACK), true);
    assert!(redo.contains("edit.redo") && redo.contains("flat file") && !redo.contains(".odg"), "{redo}");
    let style = refused_words(&format!("x {STYLE_TAKEN_BACK}"), true);
    assert!(style.contains("edit.redo") && style.contains("flat file") && !style.contains(".odg"), "{style}");
    // A flat file has no thumbnail: none is rendered for it, and for another file it is as it was.
    for (dirty, first_save, flat_file, wanted) in [
        (false, false, false, false),
        (true, false, false, true),
        (false, true, false, true),
        (true, true, false, true),
        (false, false, true, false),
        (true, false, true, false),
        (false, true, true, false),
        (true, true, true, false),
    ] {
        assert_eq!(wants_thumbnail(dirty, first_save, flat_file), wanted, "dirty {dirty}, first save {first_save}, flat file {flat_file}");
    }
    // The words of the two notes fit the room the window gives them (it shows 300 characters).
    for words in [crate::odgfile::FLAT_OPEN_NOTE, crate::odgfile::FODG_NOT_OFFERED] {
        assert!(words.chars().count() < 300, "{words}");
    }
}
