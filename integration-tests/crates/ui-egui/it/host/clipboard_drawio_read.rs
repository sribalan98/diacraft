//! A paste of what draw.io's desktop app puts on the clipboard gives its shapes, never a text box that holds its encoded markup (by
//! the order). A Windows tester saw draw.io desktop 32.7 on Windows 11 offer a copied rectangle as, in this order: `HTML Format`
//! (CF_HTML), whose fragment's `<span>` holds the diagram's model percent-encoded as a URI component; `UnicodeText`, the same text; then Chromium's
//! internal formats, `Locale`, `Text` and `OEMText`. The tests compose that clipboard from those words, with a diagram written here (a rectangle, an
//! ellipse and a connector between them), and read it as the window reads a system's clipboard (`read_offer_on`), by the names the Windows backend
//! lists (`CF_UNICODETEXT`, `CF_TEXT`, and `format <n>` for a standard format it has no name for). **Assumptions** (no tester has seen them):
//! draw.io's desktop app on macOS and Linux offers the same pair, the HTML holding the encoded text beside the plain text, under those systems'
//! names; the `<span>`'s style, the names of Chromium's internal formats and the `<meta>` before the HTML on macOS and Linux are this file's own
//! composition of what a browser writes, not bytes anyone captured. No test reaches a real clipboard.

use std::sync::Arc;

use diacraft_engine::doc::{Document, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::external::{Content, External};
use diacraft_engine::{ClipboardOffer, Received, Session};
use diacraft_testkit::mxfile::{ROOT_CELLS, uri_encode};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{Platform, ShapesOffer};
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, blank, paste, shapes, window};
use crate::host::clipboard_external_read::{Clip, read};
use crate::support::{Rest, run_command};

/// The diagram: a rectangle "Start", an ellipse "End" and a right-angle connector from the first to the second, as an editor's copy writes its model.
const DIAGRAM: &str = concat!(
    r#"<mxCell id="2" value="Start" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell>"#,
    r#"<mxCell id="3" value="End" style="ellipse;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="280" y="30" width="80" height="80" as="geometry"/></mxCell>"#,
    r#"<mxCell id="4" value="" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;" edge="1" parent="1" source="2" target="3"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
);

/// The model, percent-encoded as a URI component (the Encoded form): `%3CmxGraphModel%3E...`.
fn encoded() -> String {
    let encoded = uri_encode(&format!("<mxGraphModel><root>{ROOT_CELLS}{DIAGRAM}</root></mxGraphModel>"));
    assert!(encoded.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{encoded}");
    encoded
}

/// What a browser makes of the selected text: a `<span>` with the text's computed style, holding `text`.
fn span(text: &str) -> String {
    format!(
        "<span style=\"color: rgb(0, 0, 0); font-family: Helvetica, Arial, sans-serif; font-size: 12px; font-style: normal; font-weight: 400; \
         letter-spacing: normal; text-align: start; text-indent: 0px; text-transform: none; white-space: normal; word-spacing: 0px; \
         background-color: rgb(255, 255, 255); display: inline !important; float: none;\">{text}</span>"
    )
}

/// Windows' `HTML Format`: the header of byte offsets, each ten digits, then the document with the fragment between its comments, and the NUL
/// that ends the block.
fn cf_html(fragment: &str) -> Vec<u8> {
    let head = |a: usize, b: usize, c: usize, d: usize| {
        format!("Version:0.9\r\nStartHTML:{a:010}\r\nEndHTML:{b:010}\r\nStartFragment:{c:010}\r\nEndFragment:{d:010}\r\n")
    };
    let pre = "<html>\r\n<body>\r\n<!--StartFragment-->";
    let post = "<!--EndFragment-->\r\n</body>\r\n</html>";
    let start = head(0, 0, 0, 0).len();
    let (fragment_start, fragment_end) = (start + pre.len(), start + pre.len() + fragment.len());
    let mut out = head(start, fragment_end + post.len(), fragment_start, fragment_end).into_bytes();
    out.extend_from_slice(pre.as_bytes());
    out.extend_from_slice(fragment.as_bytes());
    out.extend_from_slice(post.as_bytes());
    out.push(0);
    let text = String::from_utf8_lossy(&out);
    assert_eq!(text.get(fragment_start..fragment_end), Some(fragment), "the offsets are the fragment's");
    out
}

/// The clipboard of draw.io desktop on Windows as the tester saw it, in its order, with `html` the fragment of `HTML Format` and `text` the plain text.
fn windows(html: &str, text: &str) -> Clip {
    Clip::new(
        Platform::Windows,
        &[
            ("HTML Format", &cf_html(html)[..]),
            ("CF_UNICODETEXT", text.as_bytes()),
            ("Chromium internal source URL", &b"app://-/index.html\0"[..]),
            ("Chromium internal source RFH token", &[0u8; 16][..]),
            // CF_LOCALE (16) and CF_OEMTEXT (7), which the backend lists by their numbers.
            ("format 16", &0x0409u32.to_le_bytes()[..]),
            ("CF_TEXT", text.as_bytes()),
            ("format 7", text.as_bytes()),
        ],
    )
}

/// The same pair under macOS' names (assumed).
fn mac(html: &str, text: &str) -> Clip {
    Clip::new(Platform::Mac, &[("public.html", format!("<meta charset='utf-8'>{html}").as_bytes()), ("public.utf8-plain-text", text.as_bytes())])
}

/// The same pair under Linux's names (assumed).
fn linux(html: &str, text: &str) -> Clip {
    Clip::new(Platform::Unix, &[("text/html", format!("<meta charset='utf-8'>{html}").as_bytes()), ("text/plain;charset=utf-8", text.as_bytes())])
}

/// The draw.io desktop clipboard of each system, named.
fn each_system(html: &str, text: &str) -> [(&'static str, Clip); 3] {
    [("Windows", windows(html, text)), ("macOS", mac(html, text)), ("Linux", linux(html, text))]
}

/// What the read of `clip` gives.
fn external(clip: &mut Clip, system: &str) -> Arc<External> {
    match read(clip) {
        ShapesOffer::External(content) => content,
        other => panic!("{system}: {other:?}, asked {:?}", clip.asked),
    }
}

/// The text a shape of page 1 shows.
fn words(d: &Document, id: u32) -> String {
    let res = diacraft_engine::doc::Resolver::new(d);
    let at = d.find_shape(diacraft_engine::doc::Owner::Page(1), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

/// `content` pasted on page 1 of a new drawing, as the window pastes it: the drawing and the ids of the shapes made.
fn pasted(content: &Arc<External>) -> (Document, Vec<u32>) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(content)).unwrap(), Received::External);
    let answer = s.execute("edit.paste_external", &json!({"x": 4.0, "y": 5.0})).unwrap();
    let ids = answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    (s.document().unwrap().clone(), ids)
}

/// The diagram's three shapes: "Start" and "End", and a connector glued to both; no shape holds the markup as its text.
fn holds_the_diagram(content: &Arc<External>, system: &str) {
    assert!(matches!(content.content, Content::Shapes(_)), "{system}: the draw.io shapes, not {:?}", content.content);
    let (d, ids) = pasted(content);
    let page = d.page(1).unwrap();
    assert_eq!(ids.len(), 3, "{system}: a rectangle, an ellipse and a connector: {ids:?}");
    let all: Vec<String> = page.shapes.iter().map(|shape| words(&d, shape.id)).collect();
    assert!(all.iter().all(|w| !w.contains("mxGraphModel") && !w.contains("%3C")), "{system}: no shape holds the markup: {all:?}");
    let named =
        |label: &str| page.shapes.iter().find(|shape| words(&d, shape.id) == label).unwrap_or_else(|| panic!("{system}: {label} in {all:?}")).id;
    let (start, end) = (named("Start"), named("End"));
    let connector = page.shapes.iter().find(|shape| shape.id != start && shape.id != end).unwrap();
    assert_ne!(connector.kind, ShapeType::Group, "{system}");
    let glued: Vec<u32> = page.connects.iter().filter(|c| c.from_sheet == connector.id).map(|c| c.to_sheet).collect();
    assert!(glued.contains(&start) && glued.contains(&end), "{system}: the connector is glued to {glued:?}, want {start} and {end}");
}

/// The tester's case: `HTML Format` read first, its `<span>` holding the encoded model, pastes the diagram's shapes on Windows; the same pair does on macOS and
/// Linux (assumed). Only the HTML is read: the plain text beside it is not needed.
#[test]
fn a_drawio_desktop_copy_pastes_its_shapes_on_each_system() {
    let encoded = encoded();
    for (system, mut clip) in each_system(&span(&encoded), &encoded) {
        let content = external(&mut clip, system);
        holds_the_diagram(&content, system);
        assert_eq!(clip.asked.len(), 1, "{system}: only the HTML is read: {:?}", clip.asked);
    }
}

/// The same clipboard with the HTML fragment's `<span>` bare, as the brief words it: the shapes too.
#[test]
fn a_drawio_desktop_copy_with_a_bare_span_pastes_its_shapes() {
    let encoded = encoded();
    for (system, mut clip) in each_system(&format!("<span>{encoded}</span>"), &encoded) {
        holds_the_diagram(&external(&mut clip, system), system);
    }
}

/// HTML of a web page that only mentions the model's root in a sentence is the text it is, on each system: no diagram is claimed and nothing is refused.
#[test]
fn html_that_mentions_mxgraphmodel_in_a_sentence_pastes_as_its_text() {
    let sentence = "A draw.io file keeps its cells in an <mxGraphModel> element, and a copy encodes it as %3CmxGraphModel%3E.";
    let html = "<p>A draw.io file keeps its cells in an <code>&lt;mxGraphModel&gt;</code> element, and a copy encodes it as <code>%3CmxGraphModel%3E</code>.</p>";
    for (system, mut clip) in each_system(html, sentence) {
        match &external(&mut clip, system).content {
            Content::Text(text) => assert_eq!(text.as_ref(), sentence, "{system}"),
            other => panic!("{system}: the sentence as text, not {other:?}"),
        }
    }
}

/// Through the window's own paste, on the system this test runs on (Linux's names): the pair pastes the diagram's three shapes, selected, in one undo step,
/// and the window says nothing went wrong.
#[test]
fn the_window_pastes_a_drawio_desktop_copy_as_its_shapes() {
    let encoded = encoded();
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    let html = format!("<meta charset='utf-8'>{}", span(&encoded));
    desk.lock().unwrap().other_program_puts(&[("text/html", html.as_bytes()), ("text/plain;charset=utf-8", encoded.as_bytes())]);
    let before = w.state().session().document().unwrap().clone();
    paste(&mut w);
    assert_eq!(shapes(&w), 3, "the rectangle, the ellipse and the connector: {:?}", w.state().notice());
    let d = w.state().session().document().unwrap().clone();
    let labels: Vec<String> = d.page(1).unwrap().shapes.iter().map(|shape| words(&d, shape.id)).collect();
    assert!(labels.contains(&"Start".to_owned()) && labels.contains(&"End".to_owned()), "{labels:?}");
    assert_eq!(w.state().selection().len(), 3, "the shapes pasted are selected");
    run_command(&mut w, "edit.undo", serde_json::Value::Null);
    assert_eq!(w.state().session().document().unwrap(), &before, "one undo step");
}

/// A picture of the window after the paste of a draw.io desktop copy, written to the folder `DRAWIO_PASTE_DUMP` names, for a person to look at. Not a test of
/// anything.
#[test]
#[ignore = "writes a picture of the window to DRAWIO_PASTE_DUMP, for a person to look at"]
fn a_look_at_a_pasted_drawio_desktop_copy() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWIO_PASTE_DUMP").expect("DRAWIO_PASTE_DUMP names the folder to write to"));
    let encoded = encoded();
    let textures = crate::stencils::stencils::Textures::default();
    let desk = Shared::default();
    let app = DiacraftApp::new(blank(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))));
    let mut w = egui_kittest::Harness::builder()
        .with_size([1100.0, 760.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    let html = format!("<meta charset='utf-8'>{}", span(&encoded));
    desk.lock().unwrap().other_program_puts(&[("text/html", html.as_bytes()), ("text/plain;charset=utf-8", encoded.as_bytes())]);
    paste(&mut w);
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    w.rest();
    assert_eq!(shapes(&w), 3, "{:?}", w.state().notice());
    crate::stencils::stencils::save_png(&dir.join("drawio-desktop-paste.png"), crate::stencils::stencils::paint(&w, &textures));
}

/// A PNG of noise, `width` by `height` pixels of RGB, that deflate cannot shrink: about three bytes a pixel.
fn noise_png(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let pixels: Vec<u8> = (0..width as usize * height as usize * 3)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect();
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }
    out
}

/// The diagram with a picture beside its shapes, held as draw.io holds one, in the style (`image=data:image/png,<base64>`), percent-encoded: a copy of a few
/// shapes whose text is longer than the 4 MiB of HTML whose text a paste takes, and shorter than the 16 MiB a diagram may have.
fn large_encoded() -> String {
    use base64::Engine as _;
    let picture = base64::engine::general_purpose::STANDARD.encode(noise_png(1_200, 1_200));
    let cell = format!(
        r#"<mxCell id="5" value="" style="shape=image;verticalLabelPosition=bottom;verticalAlign=top;aspect=fixed;imageAspect=0;image=data:image/png,{picture};" vertex="1" parent="1"><mxGeometry x="40" y="160" width="120" height="120" as="geometry"/></mxCell>"#
    );
    let encoded = uri_encode(&format!("<mxGraphModel><root>{ROOT_CELLS}{DIAGRAM}{cell}</root></mxGraphModel>"));
    assert!((5 << 20..12 << 20).contains(&encoded.len()), "{} bytes", encoded.len());
    encoded
}

/// A large copy (the HTML's text over 4 MiB) of draw.io desktop on each system pastes its shapes too, as the 16 MiB says: the rectangle, the
/// ellipse, the connector and the shape of the picture (the reader of draw.io files holds no picture of a shape yet), and it is never refused as HTML too
/// large to take the text of.
#[test]
fn a_large_drawio_desktop_copy_pastes_its_shapes_on_each_system() {
    let encoded = large_encoded();
    for (system, mut clip) in each_system(&span(&encoded), &encoded) {
        let content = external(&mut clip, system);
        assert!(matches!(content.content, Content::Shapes(_)), "{system}: the draw.io shapes, not {:?}", content.content);
        let (d, ids) = pasted(&content);
        assert_eq!(ids.len(), 4, "{system}: the three shapes and the picture: {ids:?}");
        let labels: Vec<String> = d.page(1).unwrap().shapes.iter().map(|shape| words(&d, shape.id)).collect();
        assert!(labels.contains(&"Start".to_owned()) && labels.contains(&"End".to_owned()), "{system}: {labels:?}");
        assert!(labels.iter().all(|w| !w.contains("%3C") && !w.contains("mxGraphModel")), "{system}: no shape holds the markup");
    }
}
