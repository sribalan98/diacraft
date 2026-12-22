use diacraft_ui_egui::kinds::OTHER_EXTENSIONS;

use super::*;

/// Whether the params doc of a command names the type `.extension` as a whole word (`.diacraft` is not found in `.diacraft-stencil`, and `.vss` in `.vssx`).
fn names(doc: &str, extension: &str) -> bool {
    let needle = format!(".{extension}");
    doc.match_indices(&needle).any(|(at, _)| !doc[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
}

#[test]
fn the_filter_names_exactly_the_extensions_file_open_takes() {
    // The engine's command lists them in its parameter doc; a change in one must be a change in both.
    let command = diacraft_engine::find_command("file.open").map(|c| c.params).unwrap_or_default();
    let filters = open_filters();
    let listed: Vec<&str> = filters.iter().flat_map(|(_, extensions)| extensions.iter().copied()).filter(|e| *e != "*").collect();
    for extension in &listed {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of file.open: {command}");
    }
    // The two types of a draw.io diagram are listed and the engine's doc names them; `.xml`, which `file.open` reads by its bytes, is not listed.
    for extension in ["drawio", "dio"] {
        assert!(listed.contains(&extension), ".{extension} is in the Open dialog");
    }
    assert!(!listed.contains(&"xml"), "the dialog lists only .drawio and .dio of the draw.io types");
    assert!(command.contains("a .xml among them"), "the engine's doc says a .xml opens by its bytes: {command}");
    assert!(OTHER_EXTENSIONS.contains(&"odg"), "the Open filter accepts an .odg");
    assert!(OTHER_EXTENSIONS.contains(&"otg"), "and an .otg, the drawing template: the engine opens it, and the dialog must list it");
    assert!(OTHER_EXTENSIONS.contains(&"fodg"), "and a flat .fodg, which the engine opens by what the file is");
}

/// The Open dialog lists "DiaCraft drawings" first (the filter it selects), with the three types of DiaCraft's own format, then the formats as they were,
/// then draw.io diagrams, then every file; and between them the filters hold every type `file.open` takes, none twice.
#[test]
fn the_open_filter_lists_diacraft_drawings_first() {
    let filters = open_filters();
    assert_eq!(
        filters.len(),
        13,
        "DiaCraft's own, the other formats, draw.io diagrams, SVG, scene JSON drawings, DOT graphs, GraphML graphs, BPMN process models, Mermaid flowcharts, the three legacy XML types, and every file"
    );
    assert_eq!(filters[0], ("DiaCraft drawings", &["diacraft", "diacraft-template", "diacraft-stencil"][..]));
    assert_eq!(
        filters[1].1,
        ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"],
        "the formats as today, and the OpenDocument template"
    );
    // The filter names the VSDX types by their product, as the Save dialog's labels do.
    assert_eq!(filters[1].0, "Visio and OpenDocument drawings, stencils and templates");
    // The label and its two types, between the other formats and "All files".
    assert_eq!(filters.get(2), Some(&("draw.io diagrams (*.drawio, *.dio)", &["drawio", "dio"][..])), "draw.io diagrams: those two types only");
    assert_eq!(filters.get(3), Some(&("SVG drawings (*.svg, *.svgz)", &["svg", "svgz"][..])), "SVG in a filter of its own");
    assert_eq!(filters.get(4), Some(&("Excalidraw scenes (*.excalidraw, *.json)", &["excalidraw", "json"][..])));
    assert_eq!(filters.get(5), Some(&("DOT graphs (*.dot, *.gv)", &["dot", "gv"][..])), "DOT in a filter of its own");
    assert_eq!(filters.get(6), Some(&("GraphML graphs (*.graphml)", &["graphml"][..])), "GraphML in a filter of its own");
    assert_eq!(filters.get(7), Some(&("BPMN process models (*.bpmn)", &["bpmn"][..])), "BPMN in a filter of its own");
    assert_eq!(filters.get(8), Some(&("Mermaid flowcharts (*.mmd, *.mermaid)", &["mmd", "mermaid"][..])), "Mermaid in a filter of its own");
    let legacy: Vec<(&str, &[&str])> = filters.iter().skip(9).take(3).copied().collect();
    for ((label, extensions), (kind, extension)) in legacy.into_iter().zip([("Drawing", "vdx"), ("Stencil", "vsx"), ("Template", "vtx")]) {
        assert!(label.ends_with(&format!(" 2003-2010 XML {kind} (.{extension})")), "{label}");
        assert_eq!(extensions, [extension]);
    }
    assert_eq!(filters.get(12), Some(&("All files", &["*"][..])), "and every file last");
    let mut listed: Vec<&str> = filters.iter().take(12).flat_map(|(_, extensions)| extensions.iter().copied()).collect();
    let count = listed.len();
    listed.sort_unstable();
    listed.dedup();
    assert_eq!(listed.len(), count, "no type is in two filters");
    assert_eq!(count, 27, "every extension the chooser names is unique");
}

/// The Open Stencil dialog takes DiaCraft's stencil beside the VSDX ones, and these are exactly the types `stencil.open` takes.
#[test]
fn the_stencil_filter_names_exactly_the_extensions_stencil_open_takes() {
    let command = diacraft_engine::find_command("stencil.open").map(|c| c.params).unwrap_or_default();
    for extension in STENCIL_EXTENSIONS {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of stencil.open: {command}");
    }
    assert_eq!(STENCIL_EXTENSIONS[0], "diacraft-stencil", "DiaCraft's own first");
}

/// The Insert Pictures dialog lists the formats the engine takes, by their usual extensions, and the engine's own doc names each of them.
#[test]
fn the_picture_filter_names_the_formats_insert_picture_takes() {
    let command = diacraft_engine::find_command("insert.picture").map(|c| c.params).unwrap_or_default();
    for (format, extensions) in [
        ("PNG", &["png"][..]),
        ("JPEG", &["jpg", "jpeg"]),
        ("GIF", &["gif"]),
        ("BMP", &["bmp"]),
        ("TIFF", &["tif", "tiff"]),
        ("EMF", &["emf"]),
        ("WMF", &["wmf"]),
        ("SVG", &["svg"]),
        ("SVGZ", &["svgz"]),
    ] {
        assert!(command.contains(format), "{format} is not in the engine's doc of insert.picture: {command}");
        assert!(extensions.iter().all(|e| PICTURE_EXTENSIONS.contains(e)), "{format}");
    }
    assert_eq!(PICTURE_EXTENSIONS.len(), 11);
}

/// The Export dialog is called "Export" and lists the diagram type after PNG, SVG and PDF; each of its extensions is one the engine's `file.export` takes.
#[test]
fn the_export_filters_list_the_diagram_after_the_pictures() {
    assert_eq!(EXPORT_TITLE, "Export");
    let extensions: Vec<&str> = EXPORT_FILTERS.iter().flat_map(|(_, e)| e.iter().copied()).collect();
    assert_eq!(
        extensions,
        ["png", "svg", "pdf", "html", "htm", "pptx", "drawio", "drawio.svg", "drawio.png", "excalidraw", "excalidraw.png", "excalidraw.svg"]
    );
    assert_eq!(EXPORT_FILTERS.get(3).map(|f| f.0), Some("Web page (.html)"));
    assert_eq!(EXPORT_FILTERS.get(4).map(|f| f.0), Some("Presentation (.pptx)"));
    assert_eq!(EXPORT_FILTERS.get(5).map(|f| f.0), Some("draw.io diagram (.drawio)")); // brand-ok: a test names the label to hold it
    assert_eq!(EXPORT_FILTERS.get(6).map(|f| f.0), Some("draw.io diagram in an SVG image (.drawio.svg)")); // brand-ok: a test names the label to hold it
    assert_eq!(EXPORT_FILTERS.get(7).map(|f| f.0), Some("draw.io diagram in a PNG image (.drawio.png)")); // brand-ok: a test names the label to hold it
    let command = diacraft_engine::find_command("file.export").map(|c| c.params).unwrap_or_default();
    for extension in extensions {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of file.export: {command}");
    }
}

/// The XDG portal's fallback replaces the last part of a name whose extension the chosen filter does not list: the filter of the kind the name starts as lists the picture's own too.
#[test]
fn the_filter_of_the_kind_an_images_name_starts_as_lists_the_pictures_extension() {
    assert_eq!(filter_extensions("flow.drawio.svg", "drawio.svg"), ["drawio.svg", "svg"]);
    assert_eq!(filter_extensions("FLOW.DRAWIO.PNG", "drawio.png"), ["drawio.png", "png"]);
    assert_eq!(filter_extensions("flow.drawio.svg", "drawio.png"), ["drawio.png"]);
    assert_eq!(filter_extensions("flow.diacraft", "drawio.svg"), ["drawio.svg"]);
    assert_eq!(filter_extensions("flow.diacraft", "diacraft"), ["diacraft"]);
    assert_eq!(filter_extensions("a.drawio", "drawio"), ["drawio"]);
}

/// The words check themselves: a type is found as a whole word only.
#[test]
fn a_type_is_found_as_a_whole_word_only() {
    assert!(names("opens .diacraft-stencil or .vssx", "vssx"));
    assert!(!names("opens .diacraft-stencil", "diacraft"), "`.diacraft` is not `.diacraft-stencil`");
    assert!(names("opens .diacraft, .vsdx", "diacraft"));
    assert!(!names("opens .vssx", "vss"));
    assert!(names("a drawing (.vsdx)", "vsdx"));
}
