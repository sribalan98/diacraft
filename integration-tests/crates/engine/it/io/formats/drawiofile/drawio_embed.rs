//! Draw.io diagrams inside `.drawio.svg` and `.drawio.png` images, opened and saved back in their form (W-R14).
//! The reader's own vectors are `diacraft-mxfile`'s. Every file here is built in code.

use diacraft_engine::file::seams::with_drawio_caps;
use diacraft_engine::{DropKind, EngineError, OpenProblem, Session, drop_kind};
use diacraft_mxfile::write_file::FileLimits;
use diacraft_testkit::mxfile::{self as enc, mxfile, plain_page};
use serde_json::{Value, json};

use crate::support::native_common::{Dir, pinned};
use crate::{Snapshot, check_session, run, snapshot};

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// PNG's CRC-32 (ISO 3309, reflected polynomial 0xEDB88320) of `parts`, bit by bit.
fn crc32(parts: &[&[u8]]) -> u32 {
    !parts
        .iter()
        .flat_map(|part| part.iter())
        .fold(!0u32, |crc, byte| (0..8).fold(crc ^ u32::from(*byte), |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }))
}

/// One PNG chunk with its CRC.
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&[kind, data]).to_be_bytes());
    out
}

/// The chunks of a PNG, as (type, data).
fn chunks(png: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
    assert_eq!(&png[..8], &SIGNATURE);
    let mut at = 8;
    let mut out = Vec::new();
    while at < png.len() {
        let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let kind: [u8; 4] = png[at + 4..at + 8].try_into().unwrap();
        let data = png[at + 8..at + 8 + length].to_vec();
        assert_eq!(u32::from_be_bytes(png[at + 8 + length..at + 12 + length].try_into().unwrap()), crc32(&[&kind, &data]), "the CRC of {kind:?}");
        out.push((kind, data));
        at += 12 + length;
    }
    out
}

/// A PNG of 1 by 1 with the chunk `middle` between `IHDR` and `IDAT`.
fn png_with(middle: &[u8]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]));
    out.extend_from_slice(middle);
    out.extend(chunk(b"IDAT", &enc::deflate_zlib(&[0, 0, 0, 0, 0], 9)));
    out.extend(chunk(b"IEND", b""));
    out
}

/// The PNG: the file of one empty page "P" in a `tEXt` chunk `mxfile`.
fn v16_png() -> Vec<u8> {
    let mut data = b"mxfile\0".to_vec();
    data.extend_from_slice(b"%3Cmxfile%3E%3Cdiagram%20name%3D%22P%22%3E%3C%2Fdiagram%3E%3C%2Fmxfile%3E");
    png_with(&chunk(b"tEXt", &data))
}

/// The SVG.
fn v15_svg() -> Vec<u8> {
    let file =
        r#"<mxfile><diagram name="P"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel></diagram></mxfile>"#;
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" content="{}"/>"#, enc::escape_attr(file)).into_bytes()
}

fn error_of(result: Result<Value, EngineError>) -> (OpenProblem, String) {
    match result {
        Err(EngineError::CannotOpen { problem, msg, .. }) => (problem, msg),
        other => panic!("expected a refusal to open, got {other:?}"),
    }
}

fn refusal(result: Result<Value, EngineError>) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(answer) => panic!("expected a refusal, got {answer}"),
    }
}

fn status(s: &mut Session) -> Value {
    run(s, "file.status", json!({}))
}

fn unjournaled(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

/// A new drawing of two pages, "Plan" and "Detail", a box on each, the second's wider.
fn two_pages() -> Session {
    let mut s = pinned();
    run(&mut s, "page.rename", json!({ "id": 1, "name": "Plan" }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 3.0 }));
    let added = run(&mut s, "page.add", json!({ "name": "Detail" }));
    let page = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.size", json!({ "page": page, "width": 4.0, "height": 2.0 }));
    run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": page, "x": 1.0, "y": 1.0 }));
    s
}

/// The bytes at `path`.
fn bytes_of(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

/// The value of the attribute `content` of the root, as written (escaped), and the SVG without it.
fn split_content(svg: &[u8]) -> (String, String) {
    let text = std::str::from_utf8(svg).unwrap();
    let root = text.find("<svg").unwrap();
    let start = root + text[root..].find(" content=\"").unwrap();
    let from = start + " content=\"".len();
    let end = from + text[from..].find('"').unwrap();
    (text[from..end].to_owned(), format!("{}{}", &text[..start], &text[end + 1..]))
}

/// The names of the pages and the number of shapes on each, of the file `file.open` reads at `path`, and the open's answer.
fn reopened(path: &str) -> (Vec<(String, usize)>, Value) {
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({ "path": path }));
    let pages = s.document().unwrap().pages.iter().map(|p| (p.name.to_string(), p.shapes.len())).collect();
    check_session(&s).unwrap();
    (pages, result)
}

fn two_page_names() -> Vec<(String, usize)> {
    vec![("Plan".to_owned(), 1), ("Detail".to_owned(), 1)]
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the open

#[test]
fn v37_an_image_that_holds_a_diagram_opens_as_a_new_drawing_named_by_its_stem() {
    let dir = Dir::new();
    for (name, bytes, form, title) in [
        ("flow.drawio.png", v16_png(), "png", "flow"),
        ("flow.drawio.svg", v15_svg(), "svg", "flow"),
        ("FLOW.DRAWIO.PNG", v16_png(), "png", "FLOW"),
        // The bytes decide, whatever the name, and the name loses the image's own type.
        ("x.png", v15_svg(), "svg", "x"),
        ("picture.svg", v15_svg(), "svg", "picture"),
        ("photo.png", v16_png(), "png", "photo"),
        ("plan.dat", v16_png(), "png", "plan.dat"),
    ] {
        let path = dir.write(name, &bytes);
        let mut s = crate::session_with_history();
        let result = run(&mut s, "file.open", json!({ "path": path }));
        assert_eq!(result["file"]["variant"], "drawio", "{name}: {result}");
        assert_eq!((result["file"]["form"].clone(), result["file"]["new_from_import"].clone()), (json!(form), json!(true)), "{name}");
        assert_eq!(result["history"], json!({ "undo": 0, "redo": 0 }), "{name}");
        assert_eq!(&*s.document().unwrap().title, title, "{name}");
        assert!(s.source().is_none() && !s.is_dirty(), "{name}: a new drawing, no file");
        assert_eq!(s.document().unwrap().pages.len(), 1, "{name}");
        check_session(&s).unwrap();
    }
}

#[test]
fn v34_an_image_with_no_diagram_goes_to_the_next_reader_and_a_budget_passed_is_a_refusal() {
    let dir = Dir::new();
    // A plain SVG, whatever it is called, is the picture.
    let plain = br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#;
    let opened = run(&mut crate::session_with_history(), "file.open", json!({ "path": dir.write("plain.drawio.svg", plain) }));
    assert_eq!(opened["file"]["variant"], "svg", "{opened}");
    let mut s = crate::session_with_history();
    let before = snapshot(&s);
    let no_diagram = png_with(&chunk(b"tEXt", b"Software\0x"));
    let (problem, words) = error_of(s.execute("file.open", &json!({ "path": dir.write("plain.drawio.png", &no_diagram) })));
    assert_eq!(problem, OpenProblem::NotAPackage, "{words}");
    // A budget passed while the image is being decided is a refusal in words with its class.
    let mut data = b"mxfile\0\0".to_vec();
    data.extend(enc::deflate_zlib(&vec![b'A'; 4 << 20], 9));
    let bomb = png_with(&chunk(b"zTXt", &data));
    let (problem, words) = error_of(s.execute("file.open", &json!({ "path": dir.write("bomb.drawio.png", &bomb) })));
    assert_eq!(problem, OpenProblem::TooBig, "{words}");
    assert!(words.contains("drawio_ratio_exceeded"), "{words}");
    assert_eq!(snapshot(&s), before, "a refusal leaves the open drawing as it was");
}

#[test]
fn the_command_lines_reader_with_no_session_reads_an_image_as_the_open_does() {
    let read = diacraft_engine::drawiofile::read_unattended(&v16_png(), "flow.drawio.png").unwrap().expect("a drawing");
    assert_eq!(read.0.pages.len(), 1);
    assert!(diacraft_engine::drawiofile::read_unattended(&png_with(&[]), "p.png").unwrap().is_none());
    // A file of one page of two boxes inside a PNG, finished as an opened file is.
    let cells = r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry width="40" height="20" as="geometry"/></mxCell>"#;
    let file = mxfile(&[plain_page("one", cells)]);
    let mut data = b"mxfile\0".to_vec();
    data.extend_from_slice(enc::uri_encode(&file).as_bytes());
    let read = diacraft_engine::drawiofile::read_unattended(&png_with(&chunk(b"tEXt", &data)), "x").unwrap().expect("a drawing");
    assert_eq!(read.0.pages.get(0).unwrap().shapes.len(), 1);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drop

/// A dropped image is a drawing `file.open` opens when it holds a diagram, by the reader's own answer from the whole file, and a picture when it holds none.
#[test]
fn v37_a_dropped_image_is_opened_when_it_holds_a_diagram_and_is_a_picture_when_it_holds_none() {
    let dir = Dir::new();
    let kind = |name: &str, bytes: &[u8]| drop_kind(std::path::Path::new(&dir.write(name, bytes))).unwrap();
    assert_eq!(kind("flow.drawio.png", &v16_png()), DropKind::Open);
    assert_eq!(kind("x.png", &v15_svg()), DropKind::Open, "the bytes decide, whatever the name");
    // A diagram that begins past the first bytes a look at a file's kind reads: after a long chunk, and after a long attribute.
    let mut data = b"mxfile\0".to_vec();
    data.extend_from_slice(b"%3Cmxfile%3E%3Cdiagram%20name%3D%22P%22%3E%3C%2Fdiagram%3E%3C%2Fmxfile%3E");
    let late = png_with(&[chunk(b"teSt", &vec![0; 100_000]), chunk(b"tEXt", &data)].concat());
    assert_eq!(kind("late.png", &late), DropKind::Open);
    let file = r#"<mxfile><diagram name="P"/></mxfile>"#;
    let long = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" data-x="{}" content="{}"/>"#, "a".repeat(100_000), enc::escape_attr(file));
    assert_eq!(kind("long.svg", long.as_bytes()), DropKind::Open);
    // Images with no diagram are pictures, whatever they are called.
    assert_eq!(kind("photo.drawio.png", &png_with(&chunk(b"tEXt", b"Software\0x"))), DropKind::Picture);
    assert_eq!(kind("plain.drawio.svg", br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#), DropKind::Picture);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the save (W-R14)

#[test]
fn v38_a_drawing_saved_as_a_drawio_svg_is_the_pages_picture_with_the_whole_file_inside() {
    let dir = Dir::new();
    let mut s = two_pages();
    let plain = dir.path("plain.svg");
    run(&mut s, "file.export", json!({ "path": plain }));
    assert!(s.save_as_allows("drawio.svg") && s.save_as_allows("DRAWIO.PNG"));
    let path = dir.path("flow.drawio.svg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(
        (saved["format"].clone(), saved["variant"].clone(), saved["pages"].clone(), saved["dirty"].clone()),
        (json!("drawio"), json!("drawio_svg"), json!(2), json!(false)),
        "{saved}"
    );
    assert_eq!(saved["written"]["name"], "flow.drawio.svg");
    assert_eq!(status(&mut s), json!({ "dirty": false, "has_file": true, "format": "drawio", "variant": "drawio_svg", "kind": "drawing" }));
    assert!(s.source().is_some_and(|file| file.bytes().is_empty()), "no byte of the file is kept");
    let bytes = bytes_of(&path);
    let (content, without) = split_content(&bytes);
    assert!(content.starts_with("&lt;mxfile host=&quot;DiaCraft&quot;"), "{}", &content[..60.min(content.len())]);
    assert_eq!(content.matches("&lt;diagram ").count(), 2, "every page inside");
    assert!(!content.contains("compressed=&quot;true&quot;"));
    assert_eq!(without.as_bytes(), &bytes_of(&plain)[..], "the picture is the first page's export, and `content` the one thing added");
    let (pages, result) = reopened(&path);
    assert_eq!(pages, two_page_names());
    assert_eq!(result["file"]["form"], "svg");
    // Saved twice: the same bytes. An edit, and Save writes the image again.
    run(&mut s, "file.save", json!({}));
    assert_eq!(bytes_of(&path), bytes, "the same drawing gives the same bytes");
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 5.0 }));
    assert_eq!(status(&mut s)["dirty"], true);
    let again = run(&mut s, "file.save", json!({}));
    assert_eq!((again["variant"].clone(), again["dirty"].clone()), (json!("drawio_svg"), json!(false)), "{again}");
    assert_eq!(reopened(&path).0, vec![("Plan".to_owned(), 2), ("Detail".to_owned(), 1)]);
}

#[test]
fn v38_a_drawing_saved_as_a_drawio_png_is_the_pages_picture_with_the_file_in_a_text_chunk() {
    let dir = Dir::new();
    let mut s = two_pages();
    let plain = dir.path("plain.png");
    run(&mut s, "file.export", json!({ "path": plain }));
    let path = dir.path("flow.drawio.png");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["variant"], "drawio_png", "{saved}");
    assert_eq!(status(&mut s)["variant"], "drawio_png");
    let bytes = bytes_of(&path);
    let mut all = chunks(&bytes);
    assert_eq!(&all[0].0, b"IHDR");
    let (kind, data) = all.remove(1);
    assert_eq!(&kind, b"tEXt");
    let text = data.strip_prefix(b"mxfile\0").expect("the keyword");
    assert!(text.starts_with(b"%3Cmxfile%20host%3D%22DiaCraft%22"), "{}", String::from_utf8_lossy(&text[..60]));
    assert_eq!(all, chunks(&bytes_of(&plain)), "the rest is the first page's export, the same size");
    let (pages, result) = reopened(&path);
    assert_eq!(pages, two_page_names());
    assert_eq!(result["file"]["form"], "png");
    run(&mut s, "file.save", json!({}));
    assert_eq!(bytes_of(&path), bytes, "the same drawing gives the same bytes");
    // An edit, then Save, writes it again, and it reads back with the edit.
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 5.0 }));
    run(&mut s, "file.save", json!({}));
    assert_eq!(reopened(&path).0[0].1, 2);
}

#[test]
fn the_compressed_form_of_the_file_inside_is_the_save_as_choice_and_save_keeps_it() {
    let dir = Dir::new();
    let mut s = two_pages();
    let path = dir.path("c.drawio.svg");
    run(&mut s, "file.save_as", json!({ "path": path, "compressed": true }));
    assert!(split_content(&bytes_of(&path)).0.contains("compressed=&quot;true&quot;"));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 5.0 }));
    run(&mut s, "file.save", json!({}));
    assert!(split_content(&bytes_of(&path)).0.contains("compressed=&quot;true&quot;"), "Save keeps the form");
    assert_eq!(reopened(&path).0[0].1, 2);
}

#[test]
fn v38_export_writes_the_named_pages_picture_and_every_page_inside_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = two_pages();
    run(&mut s, "file.save_as", json!({ "path": dir.path("own.diacraft") }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 5.0 }));
    let before = unjournaled(&s);
    let second = s.document().unwrap().pages.iter().nth(1).unwrap().id;
    let plain = dir.path("plain.png");
    run(&mut s, "file.export", json!({ "path": plain, "page": second, "dpi": 192 }));
    let path = dir.path("b.drawio.png");
    let done = run(&mut s, "file.export", json!({ "path": path, "page": second, "dpi": 192 }));
    assert_eq!((done["format"].clone(), done["variant"].clone(), done["pages"].clone()), (json!("drawio"), json!("drawio_png"), json!(2)), "{done}");
    assert_eq!(done["written"]["name"], "b.drawio.png");
    assert_eq!(done["page"]["id"], json!(second));
    let mut all = chunks(&bytes_of(&path));
    assert_eq!(&all.remove(1).0, b"tEXt");
    assert_eq!(all, chunks(&bytes_of(&plain)), "the second page at 192 dpi");
    assert_eq!(reopened(&path).0.len(), 2, "both pages inside");
    assert_eq!(unjournaled(&s), before, "an export is a copy");
    assert_eq!(s.path().unwrap(), std::path::Path::new(&dir.path("own.diacraft")));
    // The picture's parameters act as the export's do for that type.
    let svg = dir.path("b.drawio.svg");
    let words = refusal(s.execute("file.export", &json!({ "path": path, "text": "outlines" })));
    assert!(words.contains("`text` is for an SVG or a PDF"), "{words}");
    let words = refusal(s.execute("file.export", &json!({ "path": svg, "dpi": 96 })));
    assert!(words.contains("`dpi` is for a PNG"), "{words}");
    assert!(!std::path::Path::new(&svg).exists());
    run(&mut s, "file.export", json!({ "path": svg, "text": "outlines", "transparent": true, "compressed": true }));
    let (content, without) = split_content(&bytes_of(&svg));
    assert!(content.contains("compressed=&quot;true&quot;"));
    let plain_svg = dir.path("plain.svg");
    run(&mut s, "file.export", json!({ "path": plain_svg, "text": "outlines", "transparent": true }));
    assert_eq!(without.as_bytes(), &bytes_of(&plain_svg)[..]);
    run(&mut s, "file.export", json!({ "path": path, "transparent": true }));
    let mut again = chunks(&bytes_of(&path));
    again.remove(1);
    run(&mut s, "file.export", json!({ "path": plain, "transparent": true }));
    assert_eq!(again, chunks(&bytes_of(&plain)));
    // A page that is not there is refused, and the drawing's own file is never written.
    assert!(refusal(s.execute("file.export", &json!({ "path": path, "page": 999 }))).contains("no page has id 999"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ DS

#[test]
fn v7_a_drawing_opened_from_an_image_saved_as_that_image_becomes_its_own_file() {
    for (name, variant) in [("flow.drawio.svg", "drawio_svg"), ("flow.drawio.png", "drawio_png")] {
        let dir = Dir::new();
        let mut s = two_pages();
        let first = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": first }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": first }));
        let words = refusal(s.execute("file.save", &json!({})));
        assert!(words.contains("use file.save_as"), "an opened image is a new drawing: {words}");
        run(&mut s, "file.save_as", json!({ "path": first }));
        assert_eq!(status(&mut s), json!({ "dirty": false, "has_file": true, "format": "drawio", "variant": variant, "kind": "drawing" }));
        run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 5.0 }));
        run(&mut s, "file.save", json!({}));
        assert_eq!(reopened(&first).0[0].1, 2, "{name}: written again with the edit");
    }
}

#[test]
fn v8_the_names_that_are_images_and_the_names_that_are_not() {
    let dir = Dir::new();
    let mut s = two_pages();
    // A plain picture's name is no type a drawing is saved as, and its words list the images.
    for name in ["a.svg", "a.png"] {
        let words = refusal(s.execute("file.save_as", &json!({ "path": dir.path(name) })));
        assert!(words.contains(".drawio.svg, .drawio.png"), "{words}");
        assert!(!std::path::Path::new(&dir.path(name)).exists());
    }
    // A plain export stays a plain picture.
    let plain = dir.path("a.png");
    let done = run(&mut s, "file.export", json!({ "path": plain }));
    assert_eq!(done["format"], "png");
    assert!(chunks(&bytes_of(&plain)).iter().all(|(kind, _)| kind != b"tEXt"));
    assert!(!s.save_as_allows("svg") && !s.save_as_allows("png"));
    // In any case, and with another name around it.
    for name in ["A.Drawio.SVG", "b.c.DRAWIO.png"] {
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert!(saved["variant"].as_str().unwrap().starts_with("drawio_"), "{name}: {saved}");
    }
    // `file.check_compatibility` answers with the writer and writes nothing.
    let check = run(&mut s, "file.check_compatibility", json!({ "path": dir.path("z.drawio.png") }));
    assert_eq!((check["writer"].clone(), check["variant"].clone()), (json!("drawio_model"), json!("drawio_png")), "{check}");
    assert!(!std::path::Path::new(&dir.path("z.drawio.png")).exists());
}

#[test]
fn a_stencil_is_not_saved_as_a_diagram_in_a_picture() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("s.diacraft-stencil") }));
    assert!(!s.save_as_allows("drawio.svg") && !s.save_as_allows("drawio.png"));
    for name in ["s.drawio.svg", "s.drawio.png"] {
        for command in ["file.save_as", "file.export"] {
            let words = refusal(s.execute(command, &json!({ "path": dir.path(name) })));
            assert!(words.contains("a stencil is not saved as a draw.io diagram"), "{command} {name}: {words}"); // brand-ok: the refusal's own words
            assert!(!std::path::Path::new(&dir.path(name)).exists());
        }
    }
}

#[test]
fn v39_a_drawing_whose_file_passes_the_cap_of_content_is_not_saved_as_an_svg_and_nothing_is_written() {
    let dir = Dir::new();
    let mut s = two_pages();
    let path = dir.write("big.drawio.svg", b"what was there");
    let small = FileLimits { max_svg_content: 4096, ..FileLimits::default() };
    // Pad the drawing past 4 KiB of diagram file.
    for i in 0..30 {
        run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 0.2 * f64::from(i), "y": 4.0 }));
    }
    let words = with_drawio_caps(small, || refusal(s.execute("file.save_as", &json!({ "path": path, "force": true }))));
    assert!(words.contains("4096 bytes"), "{words}");
    assert_eq!(bytes_of(&path), b"what was there");
    let words = with_drawio_caps(small, || refusal(s.execute("file.export", &json!({ "path": path }))));
    assert!(words.contains("4096 bytes"), "{words}");
    assert_eq!(bytes_of(&path), b"what was there");
    // The same drawing as a `.drawio` file is within its own caps, and as a PNG too.
    with_drawio_caps(small, || run(&mut s, "file.export", json!({ "path": dir.path("fine.drawio.png") })));
    // The whole image's cap holds a PNG too.
    let image = FileLimits { max_file_bytes: 2048, ..FileLimits::default() };
    let words = with_drawio_caps(image, || refusal(s.execute("file.export", &json!({ "path": dir.path("no.drawio.png") }))));
    assert!(words.contains("2048 bytes"), "{words}");
    assert!(!std::path::Path::new(&dir.path("no.drawio.png")).exists());
}
