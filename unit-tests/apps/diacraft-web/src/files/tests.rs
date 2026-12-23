use super::*;

#[test]
fn a_file_too_large_for_its_reader_is_told_from_its_first_bytes() {
    for name in ["graph.gv", "graph.graphml", "order.bpmn", "flow.mmd", "plan.vdx", "shapes.vsx", "start.vtx"] {
        let most = diacraft_engine::import::file_limit(name, b"").unwrap();
        assert_eq!(diacraft_engine::import::probe_length(name, most), 0);
        assert!(!past_its_reader(name, most, b""));
        assert!((1..=64 * 1024).contains(&diacraft_engine::import::probe_length(name, most + 1)));
        assert!(past_its_reader(name, most + 1, b"digraph { a -> b }"), "{name}");
        assert!(!past_its_reader(name, most + 1, b"PK\x03\x04"), "a package under that name is a drawing");
        assert!(!past_its_reader("plan.vsdx", most + 1, b"digraph { a -> b }"));
    }
}

#[test]
fn the_pieces_of_a_file_are_all_of_it_in_order_and_none_twice() {
    assert_eq!(chunks(0).count(), 0, "an empty file has no piece");
    assert_eq!(chunks(1).collect::<Vec<_>>(), [(0, 1)]);
    assert_eq!(chunks(CHUNK_BYTES).collect::<Vec<_>>(), [(0, CHUNK_BYTES)]);
    assert_eq!(chunks(CHUNK_BYTES + 1).collect::<Vec<_>>(), [(0, CHUNK_BYTES), (CHUNK_BYTES, CHUNK_BYTES + 1)]);
    for size in [7, CHUNK_BYTES - 1, 3 * CHUNK_BYTES, 3 * CHUNK_BYTES + 5, 4_294_967_295] {
        let mut next = 0;
        for (start, end) in chunks(size) {
            assert_eq!(start, next, "{size}: no gap and no overlap");
            assert!(end > start && end - start <= CHUNK_BYTES, "{size}");
            next = end;
        }
        assert_eq!(next, size, "{size}: all of the file");
    }
    // The last piece of the largest file the page takes does not overflow.
    assert_eq!(chunks(u64::MAX).next(), Some((0, CHUNK_BYTES)));
}

#[test]
fn a_size_the_browser_reports_is_a_whole_number_a_page_can_hold() {
    assert_eq!(size_of(0.0), Some(0));
    assert_eq!(size_of(1234.0), Some(1234));
    assert_eq!(size_of(4_294_967_295.0), Some(4_294_967_295));
    for bad in [-1.0, 0.5, 4_294_967_296.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
        assert_eq!(size_of(bad), None, "{bad}");
    }
}

/// The extensions a chooser offers are the ones the engine's own commands say they take, so a type added to a command is added here too.
#[test]
fn the_choosers_list_what_the_engines_commands_take() {
    let names = |doc: &str, extension: &str| {
        let needle = format!(".{extension}");
        doc.match_indices(&needle).any(|(at, _)| !doc[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
    };
    let open = diacraft_engine::find_command("file.open").map(|c| c.params).unwrap_or_default();
    for extension in extensions(Want::Drawing) {
        assert!(names(open, extension), ".{extension} is not in the engine's doc of file.open: {open}");
    }
    let stencil = diacraft_engine::find_command("stencil.open").map(|c| c.params).unwrap_or_default();
    for extension in extensions(Want::Stencil) {
        assert!(names(stencil, extension), ".{extension} is not in the engine's doc of stencil.open: {stencil}");
    }
    assert_eq!(extensions(Want::Drawing).len(), 27);
    assert!(extensions(Want::Drawing).contains(&"excalidraw") && extensions(Want::Drawing).contains(&"json"), "scene JSON");
    assert!(extensions(Want::Drawing).contains(&"dot") && extensions(Want::Drawing).contains(&"gv"), "DOT graphs");
    assert!(extensions(Want::Drawing).contains(&"graphml"), "GraphML graphs");
    assert!(extensions(Want::Drawing).contains(&"bpmn"), "BPMN process models");
    assert!(extensions(Want::Drawing).contains(&"mmd") && extensions(Want::Drawing).contains(&"mermaid"), "Mermaid flowcharts");
    assert!(extensions(Want::Picture).contains(&"png") && extensions(Want::Picture).contains(&"jpeg"));
    assert!(extensions(Want::Drawing).contains(&"svg") && extensions(Want::Drawing).contains(&"svgz"), "SVG-OPEN");
    assert!(extensions(Want::Picture).contains(&"svg") && extensions(Want::Picture).contains(&"svgz"), "PICTURE-SVG-UI");
}

/// The browser's Open lists the desktop's groups one after another, from the one table both apps read.
#[test]
fn the_browsers_open_lists_the_desktops_groups_in_order() {
    let groups: Vec<&str> = diacraft_ui_egui::kinds::OPEN_GROUPS.iter().flat_map(|(_, extensions)| extensions.iter().copied()).collect();
    assert_eq!(extensions(Want::Drawing), groups);
}

/// The browser's Open accepts draw.io diagrams as the desktop's dialog lists them: `.drawio` and `.dio`, and no `.xml` (`file.open` reads
/// one called anything by its bytes, and a chooser lists only the two). The browser's drop takes any file, so a diagram dropped on the page opens whatever it is called.
#[test]
fn the_browsers_open_takes_draw_io_diagrams_by_their_two_types() {
    let drawings = extensions(Want::Drawing);
    assert!(drawings.contains(&"drawio") && drawings.contains(&"dio"), "{drawings:?}");
    assert!(!drawings.contains(&"xml"), "{drawings:?}");
    assert!(
        !extensions(Want::Stencil).contains(&"drawio") && !extensions(Want::Picture).contains(&"drawio"),
        "a diagram is no stencil and no picture"
    );
    let listed = listable(drawings);
    assert!(
        listed.contains(&".drawio".to_owned()) && listed.contains(&".dio".to_owned()),
        "the File System Access API's list takes both: {listed:?}"
    );
    assert!(input_accept(Want::Drawing).contains(",.drawio,.dio"), "{}", input_accept(Want::Drawing));
    assert!(!input_accept(Want::Stencil).contains("drawio") && !input_accept(Want::Picture).contains("dio"));
}

/// A data set is read from a workbook or a text file: the Data Selector's two pickers take one kind each, Quick Import's both.
#[test]
fn the_pickers_of_a_data_file_take_what_a_data_set_is_read_from() {
    assert_eq!(input_accept(Want::DataWorkbook), ".xlsx,.xlsm");
    assert_eq!(input_accept(Want::DataText), ".csv,.tsv,.txt");
    assert_eq!(input_accept(Want::DataFile), ".xlsx,.xlsm,.csv,.tsv,.txt");
    for want in [Want::DataWorkbook, Want::DataText, Want::DataFile] {
        assert!(want.is_data() && listable(extensions(want)).len() == extensions(want).len(), "{want:?}");
    }
    assert!(!Want::EmployeeTable.is_data() && !Want::Drawing.is_data());
}

/// A dictionary is a Hunspell pair, chosen one file at a time, or an archive of pairs; the extensions are those `language.add_dictionary` names.
#[test]
fn the_chooser_of_a_dictionary_lists_the_two_files_of_a_pair_and_the_archives() {
    assert_eq!(input_accept(Want::Dictionary), ".dic,.aff,.zip,.oxt");
    assert_eq!(description(Want::Dictionary), "Dictionaries");
    assert!(!Want::Dictionary.is_data());
    let add = diacraft_engine::find_command("language.add_dictionary").map(|c| c.params).unwrap_or_default();
    for extension in ["aff", "dic", "oxt"] {
        assert!(add.contains(&format!(".{extension}")), ".{extension} is not in the engine's doc of language.add_dictionary: {add}");
    }
    assert_eq!(listable(extensions(Want::Dictionary)).len(), 4, "the File System Access API lists all four");
}

#[test]
fn the_accept_list_of_an_input_has_dots_and_commas() {
    assert!(input_accept(Want::Drawing).starts_with(".diacraft,.diacraft-template,"));
    assert!(
        input_accept(Want::Drawing)
            .ends_with(",.odg,.otg,.fodg,.drawio,.dio,.svg,.svgz,.excalidraw,.json,.dot,.gv,.graphml,.bpmn,.mmd,.mermaid,.vdx,.vsx,.vtx")
    );
    assert_eq!(input_accept(Want::Stencil), ".diacraft-stencil,.vssx,.vssm");
}

#[test]
fn a_list_for_the_file_system_api_leaves_out_what_it_would_refuse() {
    let all = listable(extensions(Want::Drawing));
    assert!(all.contains(&".diacraft".to_owned()) && all.contains(&".vsdx".to_owned()) && all.contains(&".fodg".to_owned()));
    assert!(!all.iter().any(|e| e.len() > MAX_ACCEPT_EXTENSION), "{all:?}");
    assert!(!all.contains(&".diacraft-template".to_owned()), "18 characters, with the dot");
    assert!(all.iter().all(|e| e.starts_with('.')));
}

#[test]
fn a_download_is_given_the_type_of_its_extension() {
    assert_eq!(mime_of("page.png"), "image/png");
    assert_eq!(mime_of("Page.SVG"), "image/svg+xml");
    assert_eq!(mime_of("print.pdf"), "application/pdf");
    assert_eq!(mime_of("Asset report.CSV"), "text/csv");
    assert_eq!(mime_of("plan.html"), "text/html");
    assert_eq!(mime_of("Plan.HTM"), "text/html");
    assert_eq!(mime_of("Deck.PPTX"), "application/vnd.openxmlformats-officedocument.presentationml.presentation");
    for other in ["plan.vsdx", "plan.diacraft", "plan.odg", "plan.drawio", "plan", ""] {
        assert_eq!(mime_of(other), "application/octet-stream", "{other}");
    }
}

#[test]
fn a_refusal_is_the_desktops_words_with_the_files_name_escaped_and_cut_short() {
    assert_eq!(refused("big.vsdx", OpenProblem::TooBig), "big.vsdx is too big to open safely: it holds more than DiaCraft will read.");
    assert_eq!(refused("big.vsdx", OpenProblem::OutOfMemory), "There is not enough memory to open big.vsdx.");
    let hostile = refused(&format!("a\u{1b}[31m{}\u{202e}.vsdx", "x".repeat(500)), OpenProblem::FileTooLarge);
    assert!(!hostile.chars().any(|c| c.is_control() || c == '\u{202e}'), "{hostile:?}");
    assert!(hostile.chars().count() < 120, "{}", hostile.chars().count());
    assert!(unreadable("x.odg").starts_with("x.odg could not be read"));
    assert!(no_room("x.odg").contains("not enough memory"));
    assert!(no_chooser(&"w".repeat(1000)).chars().count() < 260);
}

#[test]
fn a_later_hand_over_of_a_file_ends_the_turn_of_the_one_before_it_and_of_no_other_file() {
    let (plan, other) = (Path::new("/web/1/plan.vsdx"), Path::new("/web/2/plan.vsdx"));
    let mut turns = Turns::default();
    let first = turns.take(plan);
    assert!(turns.holds(plan, first));
    let elsewhere = turns.take(other);
    assert!(turns.holds(plan, first) && turns.holds(other, elsewhere), "two files called alike are two files");
    let second = turns.take(plan);
    assert!(!turns.holds(plan, first), "the save that was given up may not finish over the newer one");
    assert!(turns.holds(plan, second) && turns.holds(other, elsewhere));
}

/// The browser's question ("Save changes to ...?") blocks its tab and may be answered long after the window gave up on the save: the answer, whenever it comes, finds the turn ended, so the hand-over
/// aborts its stream (or never opens it) and no byte reaches the file, whatever was saved to the file since, in this tab or in another.
#[test]
fn a_save_the_window_gave_up_on_has_no_turn_left_when_the_browser_answers_late() {
    let plan = Path::new("/web/1/plan.diacraft");
    let mut turns = Turns::default();
    let save = turns.take(plan);
    assert!(turns.holds(plan, save), "within the wait the save goes on");
    turns.give_up(plan);
    assert!(!turns.holds(plan, save), "the late permission finds the save given up: nothing is written");
}

#[test]
fn the_give_up_of_one_file_ends_no_other_files_turn_and_one_that_was_forgotten_is_still_given_up() {
    let (plan, other) = (Path::new("/web/1/plan.diacraft"), Path::new("/web/2/plan.diacraft"));
    let mut turns = Turns::default();
    let given_up = turns.take(plan);
    let kept = turns.take(other);
    turns.give_up(plan);
    assert!(!turns.holds(plan, given_up) && turns.holds(other, kept), "a file called alike is another file");
    // Past the bound a file's turn is forgotten, and a forgotten file holds (nothing newer is known): the give-up still ends it.
    let late = turns.take(Path::new("/web/3/late.diacraft"));
    for n in 0..=MAX_HANDLES {
        turns.take(&PathBuf::from(format!("/web/{}/filler.png", 10 + n)));
    }
    let late_path = Path::new("/web/3/late.diacraft");
    assert!(turns.holds(late_path, late), "forgotten");
    turns.give_up(late_path);
    assert!(!turns.holds(late_path, late), "a file that was forgotten is still given up");
}

#[test]
fn a_save_made_after_the_give_up_has_its_own_turn_and_the_older_one_stays_ended() {
    let plan = Path::new("/web/1/plan.diacraft");
    let mut turns = Turns::default();
    let given_up = turns.take(plan);
    turns.give_up(plan);
    let again = turns.take(plan);
    assert!(turns.holds(plan, again), "the save asked for again goes on");
    assert!(!turns.holds(plan, given_up), "the one that was given up writes nothing, now or later");
    turns.give_up(plan);
    assert!(!turns.holds(plan, again) && !turns.holds(plan, given_up), "a second give-up ends the second save too");
}

#[test]
fn the_turns_kept_are_bounded_and_a_file_that_is_forgotten_still_finishes() {
    let mut turns = Turns::default();
    let path = |n: usize| PathBuf::from(format!("/web/{n}/a.png"));
    let first = turns.take(&path(0));
    for n in 1..1000 {
        turns.take(&path(n));
    }
    assert_eq!(turns.newest.len(), MAX_HANDLES);
    assert!(turns.holds(&path(0), first), "nothing newer is known of it");
}

#[test]
fn a_download_is_called_by_the_name_the_person_gave() {
    assert_eq!(download_name(std::path::Path::new("/web/3/plan.vsdx")), "plan.vsdx");
    assert_eq!(download_name(std::path::Path::new("/")), "drawing");
}
