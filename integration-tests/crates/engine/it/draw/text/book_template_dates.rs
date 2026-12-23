//! **A drawing made from a template has its own document dates**.
//!
//! A template saved with `dcterms:modified` 2001-02-03 and a `DOCLASTSAVE()` field cached `2001-02-03` makes a new drawing whose field shows the
//! time the drawing is made (2030-04-05, the session's clock pinned), and the template opened itself for editing (`edit_template`) still shows
//! 2001-02-03. Each vector is run twice: for a shape's own text and for a text it inherits from its master (the reader).

use diacraft_doc::{Owner, Resolver, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::run;
use crate::stencil::store::stencil_open::Dir;

/// 2030-04-05 12:00 UTC: the session's clock for the vectors.
const NOW: i64 = 1_901_620_800;
/// 2030-04-05 12:00 UTC as the model holds a date: the making time of a drawing made at [`NOW`].
const MADE: &str = "2030-04-05T12:00:00Z";
/// The template's own last-save date, in its core properties and in its field.
const OLD: &str = "2001-02-03";

/// The content type of a template, from the format's own table.
fn template_type() -> &'static str {
    diacraft_vsdx::Variant::from_extension("vstx").unwrap().content_type()
}

/// The whole `docProps/core.xml` of the template: `dcterms:modified` is 2001-02-03.
fn core() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>Book C7</dc:title><dcterms:created xsi:type="dcterms:W3CDTF">2000-01-02T03:04:05Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">2001-02-03T04:05:06Z</dcterms:modified></cp:coreProperties>"#
}

/// A shape whose one field reads `DOCLASTSAVE()` with the picture `{{yyyy-MM-dd}}`, cached 2001-02-03.
fn field_shape(pin: &str) -> String {
    format!(
        r#"<Cell N="PinX" V="{pin}"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="0.5"/>
<Section N="Field"><Row IX="0"><Cell N="Value" V="2001-02-03T00:00:00" F="DOCLASTSAVE()" U="DATE"/><Cell N="Format" V="{{{{yyyy-MM-dd}}}}" U="STR"/><Cell N="Type" V="5"/></Row></Section>
<Text><fld IX="0">{OLD}</fld></Text>"#
    )
}

/// A template whose page holds shape 5 with the field in its own text.
fn own_text_template() -> Vec<u8> {
    VsdxBuilder::new().document_type(template_type()).core(core()).page(PageSpec::new(1, "Page-1").shapes(&shape(5, &field_shape("2")))).build()
}

/// A template whose master **Tag** (shape 5) holds the field, and whose page holds instance 1 with no text of its own, which shows the master's.
fn inherited_text_template() -> Vec<u8> {
    let instance = shape_with(1, r#" Type="Shape" Master="1" MasterShape="5""#, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>"#);
    VsdxBuilder::new()
        .document_type(template_type())
        .core(core())
        .master(MasterSpec::new(1, "Tag").shapes(&shape(5, &field_shape("1"))))
        .page(PageSpec::new(1, "Page-1").shapes(&instance))
        .build()
}

fn session_at_now() -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(NOW));
    s
}

/// What the shape `id` of page 1 shows, characters and fields' results in order, as the shared reader gives it.
fn shown(s: &Session, id: u32) -> String {
    let d = s.document().unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    shown_parts_with(&res, &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

// ---- V1: a new drawing made from the template shows the time it is made --------------------------------------------------------------

#[test]
fn v1_a_drawing_made_from_a_template_shows_its_own_last_save_date() {
    let dir = Dir::new();
    let path = dir.write("own.vstx", &own_text_template());
    let mut opened = session_at_now();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(shown(&opened, 5), "2030-04-05", "file.open with a template is a new drawing");
    let mut started = session_at_now();
    run(&mut started, "file.new", json!({"template": path}));
    assert_eq!(shown(&started, 5), "2030-04-05", "file.new from the same template is the same new drawing");
}

#[test]
fn v1_a_drawing_made_from_a_template_shows_its_own_last_save_date_in_inherited_text() {
    let dir = Dir::new();
    let path = dir.write("inherited.vstx", &inherited_text_template());
    let mut opened = session_at_now();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(shown(&opened, 1), "2030-04-05", "the instance shows the new drawing's date, not the master's cached text");
    let mut started = session_at_now();
    run(&mut started, "file.new", json!({"template": path}));
    assert_eq!(shown(&started, 1), "2030-04-05");
}

// ---- V2, the control: the template itself, opened for editing, keeps its own date ------------------------------------------------

#[test]
fn v2_the_template_opened_for_editing_keeps_its_own_last_save_date() {
    let dir = Dir::new();
    let path = dir.write("own.vstx", &own_text_template());
    let mut s = session_at_now();
    run(&mut s, "file.open", json!({"path": path, "edit_template": true}));
    assert_eq!(shown(&s, 5), OLD);
}

#[test]
fn v2_the_template_opened_for_editing_keeps_its_own_last_save_date_in_inherited_text() {
    let dir = Dir::new();
    let path = dir.write("inherited.vstx", &inherited_text_template());
    let mut s = session_at_now();
    run(&mut s, "file.open", json!({"path": path, "edit_template": true}));
    assert_eq!(shown(&s, 1), OLD);
}

// ---- the creation date of a new drawing ----------------------------------------------------------------------------------

/// A template with one shape (5) whose field reads `DOCCREATION()` to the minute, cached with the template's own creation date.
fn creation_template() -> Vec<u8> {
    let body = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="0.5"/>
<Section N="Field"><Row IX="0"><Cell N="Value" V="2000-01-02T03:04:05" F="DOCCREATION()" U="DATE"/><Cell N="Format" V="{{yyyy-MM-dd HH:mm}}" U="STR"/><Cell N="Type" V="5"/></Row></Section>
<Text><fld IX="0">2000-01-02 03:04</fld></Text>"#;
    // The page has a size, as an `.odg` needs one.
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&shape(5, body));
    VsdxBuilder::new().document_type(template_type()).core(core()).page(page).build()
}

fn created(s: &Session) -> Option<&str> {
    s.document().unwrap().props.created.as_deref()
}

/// The entry `name` of the package at `path`, as text: a VSDX file's part (`/docProps/core.xml`) or an `.odg`'s entry (`meta.xml`).
fn entry(path: &str, name: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    if !name.starts_with('/') {
        return crate::support::odg_build::part_of(&bytes, name);
    }
    let package = Package::read(&bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part(name).unwrap_or_else(|| panic!("no part {name}")).to_vec()).unwrap()
}

#[test]
fn a_new_drawings_creation_date_stays_the_time_it_was_made_when_its_fields_are_refreshed_later() {
    let dir = Dir::new();
    let path = dir.write("created.vstx", &creation_template());
    let mut s = session_at_now();
    run(&mut s, "file.new", json!({"template": path}));
    assert_eq!(shown(&s, 5), "2030-04-05 12:00", "the time the drawing is made");
    s.pin_clock(Some(NOW + 60));
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown(&s, 5), "2030-04-05 12:00", "DOCCREATION is the making time, not the refresh's");
}

#[test]
fn every_way_a_drawing_is_made_new_gives_it_the_time_it_is_made_as_its_creation_date() {
    let dir = Dir::new();
    let vstx = dir.write("created.vstx", &creation_template());
    // Template files of the other two kinds, saved from a drawing made earlier: they hold that drawing's creation date, which is not the next one's.
    let (native, otg) = (dir.path("own.diacraft-template"), dir.path("own.otg"));
    let mut earlier = Session::isolated();
    earlier.pin_clock(Some(NOW - 86_400));
    run(&mut earlier, "file.new", json!({}));
    run(&mut earlier, "file.save_as", json!({"path": native}));
    run(&mut earlier, "file.save_as", json!({"path": otg}));
    let ways: Vec<(&str, &str, serde_json::Value)> = vec![
        ("a blank drawing", "file.new", json!({})),
        ("a built-in template", "file.new", json!({"template": "basic_diagram"})),
        ("a VSDX template, file.new", "file.new", json!({"template": vstx})),
        ("a VSDX template, file.open", "file.open", json!({"path": vstx})),
        ("a DiaCraft template, file.new", "file.new", json!({"template": native})),
        ("a DiaCraft template, file.open", "file.open", json!({"path": native})),
        ("an OpenDocument template, file.new", "file.new", json!({"template": otg})),
        ("an OpenDocument template, file.open", "file.open", json!({"path": otg})),
    ];
    for (what, command, params) in ways {
        let mut s = session_at_now();
        run(&mut s, command, params);
        assert_eq!(created(&s), Some(MADE), "{what}");
    }
}

/// The control of [`v2_the_template_opened_for_editing_keeps_its_own_last_save_date`]: the template itself keeps the creation date it holds.
#[test]
fn a_template_opened_for_editing_keeps_its_own_creation_date() {
    let dir = Dir::new();
    let path = dir.write("created.vstx", &creation_template());
    let mut s = session_at_now();
    run(&mut s, "file.open", json!({"path": path, "edit_template": true}));
    assert_eq!(created(&s), Some("2000-01-02T03:04:05Z"));
    assert_eq!(shown(&s, 5), "2000-01-02 03:04");
}

#[test]
fn a_new_drawings_first_files_hold_the_time_it_was_made_and_not_the_time_of_the_save() {
    let dir = Dir::new();
    let template = dir.write("created.vstx", &creation_template());
    let mut s = session_at_now();
    run(&mut s, "file.new", json!({"template": template}));
    // Saved an hour after it was made.
    s.pin_clock(Some(NOW + 3_600));
    for (name, part, wanted) in [
        ("made.vsdx", "/docProps/core.xml", format!("<dcterms:created xsi:type=\"dcterms:W3CDTF\">{MADE}</dcterms:created>")),
        ("made.odg", "meta.xml", format!("<meta:creation-date>{MADE}</meta:creation-date>")),
    ] {
        let mut t = session_at_now();
        run(&mut t, "file.new", json!({"template": template}));
        t.pin_clock(Some(NOW + 3_600));
        let path = dir.path(name);
        let saved = run(&mut t, "file.save_as", json!({"path": path}));
        let lost = saved["checked"]["classes"].as_array().cloned().unwrap_or_default();
        assert!(lost.is_empty(), "{name}: the save check found {}", saved["checked"]);
        let text = entry(&path, part);
        assert!(text.contains(&wanted), "{name}: {text}");
        let mut again = session_at_now();
        again.pin_clock(Some(NOW + 7_200));
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(created(&again), Some(MADE), "{name} reopened");
        run(&mut again, "text.update_fields", json!({}));
        assert_eq!(shown(&again, 5), "2030-04-05 12:00", "{name} reopened and refreshed");
    }
    // The save's own time is the modified time.
    let path = dir.path("modified.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let text = entry(&path, "/docProps/core.xml");
    assert!(text.contains("<dcterms:modified xsi:type=\"dcterms:W3CDTF\">2030-04-05T13:00:00Z</dcterms:modified>"), "{text}");
}
