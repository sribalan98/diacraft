//! The writer of whole draw.io files (W-R1 to W-R13, vectors), each file read back by this crate's own reader
//! with its default limits and no refusal.

use std::io::Read as _;

use diacraft_mxfile::write::{Cell, Shape, share, style};
use diacraft_mxfile::write_file::{
    BackgroundPage, File, FileCell, FileLimits, FileWriteError, LabelPlace, Layer, Page, Wrapper, property_name, write_cells_model, write_file,
};
use diacraft_mxfile::write_stencil::{Figure, Paint, Part, Segment, Stencil, stencil_value};
use diacraft_mxfile::{Limits, Read, decode, read};
use proptest::prelude::*;

use crate::model::mapping_vectors::shapes_model::{S, only, top};
use crate::model::text_vectors::named_rows;

const V24_PLAN_MODEL: &str = r#"<mxGraphModel page="1" pageScale="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="s1" value="Alpha" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#;
const V24_NOTES_MODEL: &str = r#"<mxGraphModel page="1" pageScale="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel>"#;

// ---------------------------------------------------------------------------------------------------------------------------------------------------- builders

fn cell(id: &str, parent: &str, label: &str, keys: &[(&'static str, &str)], shape: Shape) -> FileCell {
    FileCell {
        cell: Cell {
            id: id.to_owned(),
            parent: parent.to_owned(),
            label: label.to_owned(),
            style: keys.iter().map(|(k, v)| (*k, (*v).to_owned())).collect(),
            link: None,
            shape,
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    }
}

fn boxed(x: f64, y: f64, width: f64, height: f64) -> Shape {
    Shape::Vertex { x, y, width, height }
}

fn vertex(id: &str, parent: &str, label: &str) -> FileCell {
    cell(id, parent, label, &[("rounded", "0"), ("whiteSpace", "wrap")], boxed(40.0, 40.0, 120.0, 60.0))
}

fn page(id: &str, name: &str, cells: Vec<FileCell>) -> Page {
    Page { id: id.to_owned(), name: name.to_owned(), units: "IN_F".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, cells, ..Page::default() }
}

fn file(pages: Vec<Page>) -> File {
    File { agent: "DiaCraft 0.2.6".to_owned(), pages, ..File::default() }
}

/// The file's text. Every file written this way is also read back, with no refusal.
fn written(file: &File) -> String {
    let bytes = write_file(file, &FileLimits::default()).expect("written");
    read_back(&bytes);
    String::from_utf8(bytes).expect("UTF-8")
}

/// The reader reads the bytes with its own default limits: no refusal, and the drawing holds the model's caps.
fn read_back(bytes: &[u8]) -> Read {
    let read = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the reader refused our own file: {e:?}"));
    read.doc.check_limits().expect("the drawing holds the model's caps");
    read
}

fn cell_number(sheet: &diacraft_doc::Sheet, name: &str) -> f64 {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("no number in {name}"))
}

/// The `diagram` elements' texts of a compressed file.
fn diagram_texts(xml: &str) -> Vec<String> {
    xml.split("<diagram ")
        .skip(1)
        .map(|piece| {
            let after = &piece[piece.find('>').expect("the start tag ends") + 1..];
            after[..after.find("</diagram>").expect("the diagram ends")].to_owned()
        })
        .collect()
}

/// The steps 1 to 3 of a compressed page's text.
fn unpacked(text: &str) -> (Vec<u8>, String) {
    let bytes = decode::base64_forgiving(text).expect("Base64");
    let mut inflated = Vec::new();
    flate2::read::DeflateDecoder::new(&bytes[..]).read_to_end(&mut inflated).expect("raw DEFLATE");
    let xml = decode::uri_decode(&inflated).expect("percent-encoded UTF-8");
    (bytes, xml)
}

fn v24() -> File {
    file(vec![page("p0", "Plan", vec![vertex("s1", "1", "Alpha")]), page("p3", "Détail & <notes>", Vec::new())])
}

fn check_v24_read(read: &Read) {
    assert_eq!(read.doc.pages.len(), 2);
    let names: Vec<String> = read.doc.pages.iter().map(|p| p.name.to_string()).collect();
    assert_eq!(names, ["Plan", "Détail & <notes>"]);
    for p in read.doc.pages.iter() {
        assert!((cell_number(&p.sheet, "PageWidth") - 8.5).abs() < 1e-9);
        assert!((cell_number(&p.sheet, "PageHeight") - 11.0).abs() < 1e-9);
    }
    // Measured in Inches (W-R3): the reader gives the code of each page to the mapping.
    let units: Vec<Option<&str>> = read.report.page_units.iter().map(|p| p.units).collect();
    assert_eq!(units, [Some("IN_F"), Some("IN_F")]);
    let shapes = top(read);
    assert_eq!(shapes.len(), 1);
    assert!((S(&shapes[0]).n("Width") - 1.2).abs() < 1e-9);
    assert!((S(&shapes[0]).n("Height") - 0.6).abs() < 1e-9);
}

#[test]
fn v24_two_pages_are_written_exactly_and_read_back() {
    let xml = written(&v24());
    let expected = format!(
        r#"<mxfile host="DiaCraft" agent="DiaCraft 0.2.6" compressed="false" pages="2"><diagram id="p0" name="Plan" diacraftUnits="IN_F">{V24_PLAN_MODEL}</diagram><diagram id="p3" name="Détail &amp; &lt;notes&gt;" diacraftUnits="IN_F">{V24_NOTES_MODEL}</diagram></mxfile>"#
    );
    assert_eq!(xml, expected);
    check_v24_read(&read_back(xml.as_bytes()));
}

/// W-R3: every `diagram` writes its page's units after its name; a page the caller gives none holds the inch, decimal.
#[test]
fn w_r3_every_page_writes_its_units_after_its_name() {
    let units = |code: &str, id: &str, name: &str| Page { units: code.to_owned(), ..page(id, name, Vec::new()) };
    let default = Page { id: "p7".to_owned(), name: "Default".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, ..Page::default() };
    let xml = written(&file(vec![units("MM", "p1", "Metric"), units("F_I", "p2", "Feet"), default]));
    for head in [
        r#"<diagram id="p1" name="Metric" diacraftUnits="MM">"#,
        r#"<diagram id="p2" name="Feet" diacraftUnits="F_I">"#,
        r#"<diagram id="p7" name="Default" diacraftUnits="IN">"#,
    ] {
        assert!(xml.contains(head), "{head} in {xml}");
    }
    let read = read_back(xml.as_bytes());
    assert_eq!(read.report.page_units.iter().map(|p| p.units).collect::<Vec<_>>(), [Some("MM"), Some("F_I"), Some("IN")]);
}

#[test]
fn v24_a_file_of_one_page_has_no_pages_attribute() {
    let xml = written(&file(vec![page("p0", "Plan", Vec::new())]));
    assert!(xml.starts_with(r#"<mxfile host="DiaCraft" agent="DiaCraft 0.2.6" compressed="false"><diagram "#), "{xml}");
}

#[test]
fn v25_the_compressed_form_holds_the_same_models_and_reads_back_the_same() {
    let mut f = v24();
    f.compressed = true;
    let xml = written(&f);
    assert!(xml.starts_with(r#"<mxfile host="DiaCraft" agent="DiaCraft 0.2.6" compressed="true" pages="2">"#), "{xml}");
    // W-R3: the attribute is on each `diagram` of either form.
    assert!(
        xml.contains(r#"<diagram id="p0" name="Plan" diacraftUnits="IN_F">"#)
            && xml.contains(r#"name="Détail &amp; &lt;notes&gt;" diacraftUnits="IN_F">"#),
        "{xml}"
    );
    let texts = diagram_texts(&xml);
    assert_eq!(texts.len(), 2);
    for (text, model) in texts.iter().zip([V24_PLAN_MODEL, V24_NOTES_MODEL]) {
        assert!(!text.contains(['\n', '\r', ' ', '<']), "no line break and only Base64: {text}");
        assert_eq!(text.len() % 4, 0, "padded Base64");
        assert_eq!(unpacked(text).1, model);
    }
    check_v24_read(&read_back(xml.as_bytes()));
}

#[test]
fn v25_a_page_that_would_pass_the_readers_ratio_is_stored_so_that_the_reader_takes_it() {
    // A label of 3 MiB of one letter deflates far past 200 to 1, which the reader refuses as a bomb.
    let mut f = file(vec![page("p0", "Plan", vec![vertex("s1", "1", &"a".repeat(3 << 20))])]);
    f.compressed = true;
    let xml = written(&f);
    let (bytes, model) = unpacked(&diagram_texts(&xml)[0]);
    assert!(model.len() > 3 << 20);
    assert!(model.len() <= bytes.len() * 200, "{} bytes in {}", model.len(), bytes.len());
    read_back(xml.as_bytes());
}

#[test]
fn v25_the_compressed_form_holds_the_percent_encoded_text_to_the_page_cap_as_the_reader_counts_it() {
    // Spaces are one byte in the XML and three in the percent-encoded text.
    let mut f = file(vec![page("p0", "Plan", vec![vertex("s1", "1", &" ".repeat(900))])]);
    let limits = FileLimits { max_page_bytes: 2_000, ..FileLimits::default() };
    assert!(write_file(&f, &limits).is_ok(), "the XML itself is under the cap");
    f.compressed = true;
    assert_eq!(write_file(&f, &limits), Err(FileWriteError::PageTooLarge { page: "Plan".to_owned(), cap: 2_000 }));
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- V26

fn v26_cell() -> FileCell {
    let mut s2 = vertex("s2", "1", "Box");
    s2.cell.style = vec![("rounded", "0".to_owned())];
    s2.cell.link = Some("https://example.com/?a=1&b=2".to_owned());
    s2.wrapper = Wrapper {
        tooltip: Some("Line 1\nLine 2".to_owned()),
        link_new_window: true,
        placeholders: true,
        tags: None,
        properties: [("Cost", "12"), ("cost center", "7"), ("id", "x"), ("1st", "a"), ("xmlns", "b"), ("Cost", "13")]
            .into_iter()
            .map(|(n, v)| (n.to_owned(), v.to_owned()))
            .collect(),
    };
    s2
}

#[test]
fn v26_a_wrapped_cell_has_its_attributes_in_order_and_its_property_names_held() {
    let xml = written(&file(vec![page("p0", "Plan", vec![v26_cell()])]));
    let expected = r#"<UserObject label="Box" tooltip="Line 1&#xa;Line 2" link="https://example.com/?a=1&amp;b=2" linkTarget="_blank" placeholders="1" Cost="12" cost_center="7" id_2="x" _1st="a" _xmlns="b" Cost_2="13" id="s2"><mxCell style="rounded=0;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></UserObject>"#;
    assert!(xml.contains(expected), "{xml}");
    let read = read_back(xml.as_bytes());
    let shape = only(&read);
    let values: Vec<String> = named_rows(&shape.sheet, "Property").into_iter().map(|(_, c)| c["Value"].text.clone()).collect();
    assert_eq!(values, ["12", "7", "x", "a", "b", "13"]);
    assert_eq!(S(&shape).t("Comment").as_deref(), Some("Line 1\nLine 2"));
    let links = named_rows(&shape.sheet, "Hyperlink");
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].1["Address"].text, "https://example.com/?a=1&b=2");
    assert_eq!(links[0].1["NewWindow"].num, Some(1.0));
}

#[test]
fn w_r8_a_cell_is_wrapped_for_a_tooltip_placeholders_or_properties_alone_and_a_new_window_alone_is_nothing() {
    let wrapped = |f: &dyn Fn(&mut FileCell)| {
        let mut c = vertex("s1", "1", "");
        f(&mut c);
        written(&file(vec![page("p0", "Plan", vec![c])]))
    };
    assert!(wrapped(&|c| c.wrapper.tooltip = Some("t".to_owned())).contains(r#"<UserObject label="" tooltip="t" id="s1">"#));
    assert!(wrapped(&|c| c.wrapper.placeholders = true).contains(r#"<UserObject label="" placeholders="1" id="s1">"#));
    assert!(wrapped(&|c| c.wrapper.properties = vec![("a".to_owned(), "1".to_owned())]).contains(r#"<UserObject label="" a="1" id="s1">"#));
    let plain = wrapped(&|c| c.wrapper.link_new_window = true);
    assert!(!plain.contains("UserObject") && !plain.contains("linkTarget"), "{plain}");
    // A shape with no text has no value.
    assert!(plain.contains(r#"<mxCell id="s1" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1">"#), "{plain}");
}

#[test]
fn w_r8_tags_are_written_after_placeholders_and_before_properties() {
    let mut c = vertex("s1", "1", "Box");
    c.wrapper = Wrapper {
        placeholders: true,
        tags: Some("red blue".to_owned()),
        properties: vec![("Cost".to_owned(), "12".to_owned())],
        ..Wrapper::default()
    };
    let xml = written(&file(vec![page("p0", "Plan", vec![c])]));
    assert!(xml.contains(r#"<UserObject label="Box" placeholders="1" tags="red blue" Cost="12" id="s1">"#), "{xml}");
    let read = read_back(xml.as_bytes());
    let shape = only(&read);
    let rows = named_rows(&shape.sheet, "Property");
    assert!(rows.iter().any(|(name, cells)| name == "drawio_tags" && cells["Value"].text == "red blue"), "{rows:?}");
    assert!(rows.iter().all(|(name, _)| name != "tags"), "{rows:?}");
}

#[test]
fn w_r8_a_wrapper_with_empty_or_no_tags_writes_no_tags_attribute() {
    let tagged = |tags: Option<&str>| {
        let mut c = vertex("s1", "1", "");
        c.wrapper = Wrapper { tags: tags.map(str::to_owned), ..Wrapper::default() };
        written(&file(vec![page("p0", "Plan", vec![c])]))
    };
    let plain = tagged(None);
    assert!(!plain.contains("UserObject") && !plain.contains("tags"), "{plain}");
    let empty = tagged(Some(""));
    assert!(!empty.contains("UserObject") && !empty.contains("tags"), "{empty}");
}

#[test]
fn w_r8_a_hidden_shape_and_glued_ends_are_written_after_the_parent() {
    let mut e = cell(
        "s3",
        "1",
        "",
        &[],
        Shape::Edge {
            source: Some("s1".to_owned()),
            target: Some("s2".to_owned()),
            source_point: (0.0, 0.0),
            target_point: (10.0, 0.0),
            points: Vec::new(),
        },
    );
    e.visible = false;
    let xml = written(&file(vec![page("p0", "Plan", vec![vertex("s1", "1", ""), vertex("s2", "1", ""), e])]));
    assert!(xml.contains(r#"<mxCell id="s3" style="" edge="1" parent="1" source="s1" target="s2" visible="0">"#), "{xml}");
    read_back(xml.as_bytes());
}

#[test]
fn w_r9_a_property_name_is_always_a_name_xml_takes() {
    let none: [String; 0] = [];
    for (name, held) in [
        ("Cost", "Cost"),
        ("cost center", "cost_center"),
        ("a:b", "a_b"),
        ("1st", "_1st"),
        ("-a", "_-a"),
        (".a", "_.a"),
        ("", "_"),
        ("   ", "___"),
        ("xmlns", "_xmlns"),
        ("XmL", "_XmL"),
        ("é Ω", "é_Ω"),
        // A letter to Unicode, and no character of an XML name.
        ("ª", "_"),
        // The wrapper's own attributes.
        ("id", "id_2"),
        ("label", "label_2"),
        ("tooltip", "tooltip_2"),
        ("link", "link_2"),
        ("linkTarget", "linkTarget_2"),
        ("placeholders", "placeholders_2"),
        ("tags", "tags_2"),
        ("ID", "ID"),
    ] {
        assert_eq!(property_name(name, &none), held, "{name:?}");
    }
    let taken = ["Cost".to_owned(), "Cost_2".to_owned()];
    assert_eq!(property_name("Cost", &taken), "Cost_3");
    assert_eq!(property_name("id", &["id_2".to_owned()]), "id_3");
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- V27

#[test]
fn v27_a_style_keeps_equals_signs_in_values_and_leaves_semicolons_out() {
    let keys = [("image", "data:image/png,iVBORw0KGgo=".to_owned()), ("fontFamily", "a;b=c".to_owned()), ("shape", "stencil(eJw=)".to_owned())];
    assert_eq!(style(&keys), "image=data:image/png,iVBORw0KGgo=;fontFamily=ab=c;shape=stencil(eJw=);");
}

#[test]
fn v27_a_share_has_four_decimals_at_most() {
    assert_eq!(style(&[("exitX", share(1.0 / 3.0)), ("exitY", share(2.0 / 3.0))]), "exitX=0.3333;exitY=0.6667;");
    for (n, text) in [(0.0, "0"), (-0.00001, "0"), (0.5, "0.5"), (1.0, "1"), (-0.25, "-0.25"), (100.0, "100"), (f64::NAN, "0"), (f64::INFINITY, "0")]
    {
        assert_eq!(share(n), text, "{n}");
    }
    assert_eq!(share(1e300).find("NaN"), None);
}

#[test]
fn v26_of_the_style_spec_a_picture_address_is_kept_whole_in_a_style() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#;
    let address = format!("data:image/svg+xml,{}", diacraft_mxfile::write::encode_component(svg, 1 << 20).unwrap());
    assert_eq!(
        style(&[("image", address), ("imageAspect", "0".to_owned())]),
        "image=data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%221%22%20height%3D%221%22%2F%3E;imageAspect=0;"
    );
}

// ----------------------------------------------------------------------------------------------------------------------------------------------------, pages

fn v28_page() -> Page {
    let layer =
        |id: &str, name: &str, visible: bool, locked: bool| Layer { id: id.to_owned(), name: name.to_owned(), visible, locked, ..Layer::default() };
    Page {
        data: vec![("Owner".to_owned(), "Ann".to_owned())],
        layers: vec![layer("1", "Base", true, false), layer("L2", "Notes", false, false), layer("L3", "Locked", true, true)],
        ..page(
            "p0",
            "Plan",
            vec![
                vertex("s4", "1", ""),
                cell("s5", "L2", "", &[("group", "")], boxed(100.0, 100.0, 300.0, 200.0)),
                vertex("s6", "s5", ""),
                vertex("s7", "s5", ""),
            ],
        )
    }
}

#[test]
fn v28_the_root_holds_the_data_the_layers_and_the_cells_each_after_its_parent() {
    let xml = written(&file(vec![v28_page()]));
    let root = &xml[xml.find("<root>").unwrap() + "<root>".len()..];
    let head = r#"<UserObject label="" Owner="Ann" id="0"><mxCell/></UserObject><mxCell id="1" value="Base" parent="0"/><mxCell id="L2" value="Notes" parent="0" visible="0"/><mxCell id="L3" value="Locked" style="locked=1;" parent="0"/>"#;
    assert!(root.starts_with(head), "{root}");
    let ids: Vec<&str> = root[head.len()..].split(" id=\"").skip(1).map(|s| &s[..s.find('"').unwrap()]).collect();
    assert_eq!(ids, ["s4", "s5", "s6", "s7"]);
    for (id, parent) in [("s4", "1"), ("s5", "L2"), ("s6", "s5"), ("s7", "s5")] {
        let at = root.find(&format!(" id=\"{id}\"")).unwrap();
        assert!(root[at..].contains(&format!("parent=\"{parent}\"")), "{id}");
    }
    let read = read_back(xml.as_bytes());
    let page = read.doc.pages.get(0).unwrap();
    let layers = page.sheet.sections.iter().find(|s| s.name.as_str() == "Layer").unwrap();
    let cells: Vec<[String; 3]> =
        layers.rows.iter().map(|r| ["Name", "Visible", "Lock"].map(|c| r.cells[c].value.as_ref().unwrap().text().to_owned())).collect();
    assert_eq!(cells, [["Base", "1", "0"], ["Notes", "0", "0"], ["Locked", "1", "1"]].map(|r| r.map(str::to_owned)));
    let data = named_rows(&page.sheet, "Property");
    assert_eq!(data.len(), 1);
    assert_eq!((data[0].1["Label"].text.as_str(), data[0].1["Value"].text.as_str()), ("Owner", "Ann"));
}

#[test]
fn w_r6_the_root_wrapper_writes_the_page_tags_after_label_and_properties_after_tags() {
    let xml = written(&file(vec![Page { tags: Some("draft review".to_owned()), ..v28_page() }]));
    let root = &xml[xml.find("<root>").expect("the root")..];
    assert!(root.starts_with(r#"<root><UserObject label="" tags="draft review" Owner="Ann" id="0"><mxCell/></UserObject>"#), "{root}");
    let read = read_back(xml.as_bytes());
    let page = read.doc.pages.get(0).expect("a page");
    let rows = named_rows(&page.sheet, "Property");
    assert!(rows.iter().any(|(name, cells)| name == "drawio_tags" && cells["Value"].text == "draft review"), "{rows:?}");
    assert!(rows.iter().all(|(name, _)| name != "tags"), "{rows:?}");
}

#[test]
fn w_r6_a_page_with_only_empty_tags_writes_the_plain_root_cell() {
    for tags in [None, Some(String::new())] {
        let xml = written(&file(vec![Page { tags, ..page("p0", "Plan", Vec::new()) }]));
        assert!(xml.contains(r#"<root><mxCell id="0"/><mxCell id="1" parent="0"/></root>"#), "{xml}");
    }
}

#[test]
fn w_r6_a_page_with_no_layer_has_one_with_no_name() {
    let xml = written(&file(vec![page("p0", "Plan", Vec::new())]));
    assert!(xml.contains(r#"<root><mxCell id="0"/><mxCell id="1" parent="0"/></root>"#), "{xml}");
}

#[test]
fn a_layer_with_data_is_in_a_wrapper_and_one_without_is_not() {
    let data = Wrapper { tags: Some("draft".to_owned()), properties: vec![("Owner".to_owned(), "Ann".to_owned())], ..Wrapper::default() };
    let layers = vec![
        Layer { id: "1".to_owned(), visible: true, ..Layer::default() },
        Layer {
            id: "L2".to_owned(),
            name: "Notes".to_owned(),
            locked: true,
            link: Some("https://example.com".to_owned()),
            wrapper: data,
            visible: false,
        },
    ];
    let xml = written(&file(vec![Page { layers, ..page("p0", "Plan", Vec::new()) }]));
    let head = r#"<root><mxCell id="0"/><mxCell id="1" parent="0"/><UserObject label="Notes" link="https://example.com" tags="draft" Owner="Ann" id="L2"><mxCell style="locked=1;" parent="0" visible="0"/></UserObject></root>"#;
    assert!(xml.contains(head), "{xml}");
}

#[test]
fn v31_the_same_file_gives_the_same_bytes_and_properties_keep_their_order() {
    for compressed in [false, true] {
        let mut f = file(vec![v28_page(), page("p1", "Two", vec![v26_cell()])]);
        f.compressed = compressed;
        assert_eq!(write_file(&f, &FileLimits::default()), write_file(&f, &FileLimits::default()), "{compressed}");
    }
    let mut s2 = v26_cell();
    s2.wrapper.properties.reverse();
    let xml = written(&file(vec![page("p0", "Plan", vec![s2])]));
    assert!(xml.contains(r#"Cost="13" _xmlns="b" _1st="a" id_2="x" cost_center="7" Cost_2="12""#), "{xml}");
}

#[test]
fn w_r2_and_r5_vars_and_background_pages_and_colours() {
    let mut f = file(vec![
        Page { background_page: Some(BackgroundPage { id: "p1".to_owned(), width: 850.0, height: 1100.0 }), ..page("p0", "Front", Vec::new()) },
        page("p1", "Back", Vec::new()),
        Page { background: Some("#FF8000".to_owned()), ..page("p2", "Colour", Vec::new()) },
    ]);
    f.vars = vec![("site".to_owned(), "a\"b\\c\n\u{1}".to_owned()), ("n".to_owned(), "1".to_owned())];
    let xml = written(&f);
    assert!(
        xml.starts_with(r#"<mxfile host="DiaCraft" agent="DiaCraft 0.2.6" compressed="false" pages="3" vars="{&quot;site&quot;:&quot;a\&quot;b\\c\n&quot;,&quot;n&quot;:&quot;1&quot;}">"#),
        "{xml}"
    );
    assert!(
        xml.contains(r#"pageHeight="1100" backgroundImage="{&quot;src&quot;:&quot;data:page/id,p1&quot;,&quot;width&quot;:850,&quot;height&quot;:1100}"><root>"#),
        "{xml}"
    );
    assert!(xml.contains(r##"pageHeight="1100" background="#FF8000"><root>"##), "{xml}");
    let read = read_back(xml.as_bytes());
    assert!(!read.report.warnings.contains_key("drawio_attribute_unreadable"), "{:?}", read.report.warnings);
}

#[test]
fn w_r5_the_page_scale_keeps_four_decimals_where_other_numbers_keep_two() {
    // W-R10: a hundredth would write a scale under 0.005 as 0.
    let mut p = page("p0", "Plan", Vec::new());
    p.scale = 1.0 / 48.0;
    p.width = 850.123;
    let xml = written(&file(vec![p]));
    assert!(xml.contains(r#"<mxGraphModel page="1" pageScale="0.0208" pageWidth="850.12" pageHeight="1100">"#), "{xml}");
    let mut p = page("p0", "Plan", Vec::new());
    p.scale = 0.001;
    assert!(written(&file(vec![p])).contains(r#"pageScale="0.001""#));
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- V29

fn v29_edge(place: Option<LabelPlace>) -> FileCell {
    let mut e = cell(
        "s9",
        "s5",
        "mid",
        &[("edgeStyle", "none")],
        Shape::Edge {
            source: Some("s6".to_owned()),
            target: None,
            source_point: (1.0, 2.0),
            target_point: (3.0, 4.0),
            points: vec![(5.0, 6.0), (7.0, 8.0)],
        },
    );
    e.label_place = place;
    e
}

#[test]
fn v29_a_connectors_geometry_holds_its_label_place_ends_points_and_offset_in_order() {
    let group = cell("s5", "1", "", &[("group", "")], boxed(100.0, 100.0, 300.0, 200.0));
    let member = cell("s6", "s5", "", &[("rounded", "0")], boxed(0.0, 0.0, 20.0, 10.0));
    let xml = written(&file(vec![page("p0", "Plan", vec![group, member, v29_edge(Some(LabelPlace { x: -0.5, y: 10.0, dx: 3.0, dy: 4.0 }))])]));
    let expected = r#"<mxCell id="s9" value="mid" style="edgeStyle=none;" edge="1" parent="s5" source="s6"><mxGeometry x="-0.5" y="10" relative="1" as="geometry"><mxPoint x="1" y="2" as="sourcePoint"/><mxPoint x="3" y="4" as="targetPoint"/><Array as="points"><mxPoint x="5" y="6"/><mxPoint x="7" y="8"/></Array><mxPoint x="3" y="4" as="offset"/></mxGeometry></mxCell>"#;
    assert!(xml.contains(expected), "{xml}");
    let read = read_back(xml.as_bytes());
    let group = &top(&read)[0];
    let edge = S(group).members()[1].clone();
    let e = S(&edge);
    // The target is free: (3, 4) px from the group's top-left corner, the group 2 in high and y up.
    assert!((e.n("EndX") - 0.03).abs() < 1e-9, "{}", e.n("EndX"));
    assert!((e.n("EndY") - 1.96).abs() < 1e-9, "{}", e.n("EndY"));
    let geometry = edge.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(geometry.rows.len(), 4, "the start, two waypoints and the end");
}

#[test]
fn v29_a_label_at_the_middle_with_no_offset_writes_neither() {
    for place in [None, Some(LabelPlace::default()), Some(LabelPlace { x: 0.000_01, y: -0.001, dx: 0.0, dy: 0.004 })] {
        let xml = written(&file(vec![page("p0", "Plan", vec![v29_edge(place)])]));
        assert!(xml.contains(r#"<mxGeometry relative="1" as="geometry"><mxPoint x="1" y="2" as="sourcePoint"/>"#), "{place:?}: {xml}");
        assert!(!xml.contains("as=\"offset\""), "{place:?}");
    }
    let xml = written(&file(vec![page("p0", "Plan", vec![v29_edge(Some(LabelPlace { dx: 2.0, ..LabelPlace::default() }))])]));
    assert!(xml.contains(r#"<mxGeometry relative="1" as="geometry">"#), "{xml}");
    assert!(xml.contains(r#"</Array><mxPoint x="2" y="0" as="offset"/></mxGeometry>"#), "{xml}");
}

/// The place of a label along its path is a share of the path, written with four decimals: a hundredth moved a label on a long connector by some px at each save. A distance stays a hundredth.
#[test]
fn a_label_place_along_the_path_keeps_four_decimals() {
    let label = cell("s10", "s9", "L", &[], Shape::Label { x: -0.123_46, y: 10.006, offset: (0.0, 0.0), size: (0.0, 0.0) });
    let edge = v29_edge(Some(LabelPlace { x: 0.123_46, y: 10.006, dx: 0.0, dy: 0.0 }));
    let group = cell("s5", "1", "", &[("group", "")], boxed(100.0, 100.0, 300.0, 200.0));
    let member = cell("s6", "s5", "", &[("rounded", "0")], boxed(0.0, 0.0, 20.0, 10.0));
    let xml = written(&file(vec![page("p0", "Plan", vec![group, member, edge, label])]));
    assert!(xml.contains(r#"<mxGeometry x="0.1235" y="10.01" relative="1" as="geometry">"#), "{xml}");
    assert!(xml.contains(r#"<mxGeometry x="-0.1235" y="10.01" relative="1""#), "{xml}");
}

#[test]
fn w_r11_a_shape_takes_no_label_place_and_sizes_are_never_negative() {
    let mut c = cell("s1", "1", "", &[], boxed(f64::NAN, 2.5, -5.0, 1e300));
    c.label_place = Some(LabelPlace { x: 1.0, y: 1.0, dx: 1.0, dy: 1.0 });
    let xml = written(&file(vec![page("p0", "Plan", vec![c])]));
    assert!(xml.contains(r#"<mxGeometry x="0" y="2.5" width="0" height="#), "{xml}");
    assert!(!xml.contains("inf") && !xml.contains("NaN") && !xml.contains("offset"), "{xml}");
    read_back(xml.as_bytes());
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- V30

#[test]
fn v30_more_pages_than_the_cap_are_refused_naming_it() {
    let f = file((0..3).map(|i| page(&format!("p{i}"), "P", Vec::new())).collect());
    let limits = FileLimits { max_pages: 2, ..FileLimits::default() };
    let refused = write_file(&f, &limits).unwrap_err();
    assert_eq!(refused, FileWriteError::TooManyPages { pages: 3, cap: 2 });
    assert!(refused.to_string().contains('3') && refused.to_string().contains('2'), "{refused}");
}

#[test]
fn v30_more_cells_than_the_cap_are_refused_counting_the_root_and_the_layers() {
    let cells = |n: usize| (0..n).map(|i| vertex(&format!("s{i}"), "1", "")).collect::<Vec<_>>();
    let limits = FileLimits { max_cells_per_page: 5, ..FileLimits::default() };
    assert!(write_file(&file(vec![page("p0", "Plan", cells(3))]), &limits).is_ok(), "the root, a layer and three shapes");
    let refused = write_file(&file(vec![page("p0", "Plan", cells(4))]), &limits).unwrap_err();
    assert_eq!(refused, FileWriteError::TooManyCells { page: "Plan".to_owned(), cells: 6, cap: 5 });
    assert!(refused.to_string().contains("Plan") && refused.to_string().contains('5'), "{refused}");
    let mut two_layers = page("p0", "Plan", cells(3));
    two_layers.layers =
        vec![Layer { id: "1".to_owned(), visible: true, ..Layer::default() }, Layer { id: "L2".to_owned(), visible: true, ..Layer::default() }];
    assert_eq!(write_file(&file(vec![two_layers]), &limits), Err(FileWriteError::TooManyCells { page: "Plan".to_owned(), cells: 6, cap: 5 }));
}

#[test]
fn v30_a_page_past_its_byte_cap_is_refused_naming_the_page_and_the_cap() {
    let cells: Vec<FileCell> = (0..100).map(|i| vertex(&format!("s{i}"), "1", "a label of some length")).collect();
    let f = file(vec![page("p0", "Plan", cells)]);
    let limits = FileLimits { max_page_bytes: 4_096, ..FileLimits::default() };
    let refused = write_file(&f, &limits).unwrap_err();
    assert_eq!(refused, FileWriteError::PageTooLarge { page: "Plan".to_owned(), cap: 4_096 });
    assert!(refused.to_string().contains("Plan") && refused.to_string().contains("4096 bytes"), "{refused}");
}

#[test]
fn w_r12_an_attribute_past_its_cap_is_refused_as_escaped_as_the_reader_counts_it() {
    let limits = FileLimits { max_attr_bytes: 100, ..FileLimits::default() };
    let refused = |c: FileCell| write_file(&file(vec![page("p0", "Plan", vec![c])]), &limits);
    // 30 ampersands are 150 bytes in the file.
    assert_eq!(refused(vertex("s1", "1", &"&".repeat(30))), Err(FileWriteError::AttributeTooLarge { page: "Plan".to_owned(), cap: 100 }));
    assert!(refused(vertex("s1", "1", &"x".repeat(100))).is_ok());
    assert!(refused(vertex("s1", "1", &"x".repeat(101))).is_err());
    let mut c = vertex("s1", "1", "");
    c.wrapper.properties = vec![("n".repeat(101), "v".to_owned())];
    assert!(refused(c).is_err(), "a property's name is an attribute's name");
}

#[test]
fn w_r12_the_file_and_all_its_pages_are_held_to_the_file_cap() {
    let two = file(vec![page("p0", "Plan", vec![vertex("s1", "1", "aaaa")]), page("p1", "Two", vec![vertex("s2", "1", "bbbb")])]);
    let size = write_file(&two, &FileLimits::default()).unwrap().len();
    assert!(write_file(&two, &FileLimits { max_file_bytes: size, ..FileLimits::default() }).is_ok());
    let refused = write_file(&two, &FileLimits { max_file_bytes: size - 1, ..FileLimits::default() });
    assert_eq!(refused, Err(FileWriteError::FileTooLarge { cap: size - 1 }));
    assert!(refused.unwrap_err().to_string().contains(&format!("{} bytes", size - 1)));
}

#[test]
fn w_r12_the_elements_and_items_the_reader_counts_are_capped_too() {
    let f = file(vec![page("p0", "Plan", (0..10).map(|i| vertex(&format!("s{i}"), "1", "")).collect())]);
    // The model, its root, the root cell, the layer, and ten cells with their geometries: 24 elements.
    assert!(write_file(&f, &FileLimits { max_page_elements: 24, ..FileLimits::default() }).is_ok());
    assert_eq!(
        write_file(&f, &FileLimits { max_page_elements: 23, ..FileLimits::default() }),
        Err(FileWriteError::TooManyElements { page: "Plan".to_owned(), cap: 23 })
    );
    let refused = write_file(&f, &FileLimits { max_page_items: 40, ..FileLimits::default() }).unwrap_err();
    assert_eq!(refused, FileWriteError::TooManyElements { page: "Plan".to_owned(), cap: 40 });
    assert!(refused.to_string().contains("Plan"), "{refused}");
    // The element count is the reader's own: the reader takes the page the writer takes at its cap, and refuses it one lower.
    let bytes = write_file(&f, &FileLimits::default()).unwrap();
    assert!(read(&bytes, &Limits { max_page_elements: 24, ..Limits::default() }).is_ok());
    assert!(read(&bytes, &Limits { max_page_elements: 23, ..Limits::default() }).is_err());
}

#[test]
fn w_r12_the_default_limits_are_the_readers() {
    let reader = Limits::default();
    let writer = FileLimits::default();
    assert_eq!(writer.max_pages, reader.max_pages);
    assert_eq!(writer.max_cells_per_page, reader.max_shapes_per_page);
    assert_eq!(writer.max_attr_bytes, reader.max_attr_bytes);
    assert_eq!(writer.max_page_bytes as u64, reader.max_page_text);
    assert_eq!(writer.max_file_bytes as u64, reader.max_file_text.min(reader.max_file_bytes));
    assert_eq!(writer.max_page_elements, reader.max_page_elements);
    assert_eq!(writer.max_page_items, reader.max_page_items);
}

#[test]
fn hostile_a_label_of_forty_mebibytes_is_refused() {
    let f = file(vec![page("p0", "Plan", vec![vertex("s1", "1", &"a".repeat(40 << 20))])]);
    assert_eq!(write_file(&f, &FileLimits::default()), Err(FileWriteError::AttributeTooLarge { page: "Plan".to_owned(), cap: 32 << 20 }));
}

#[test]
fn hostile_a_hundred_thousand_properties_of_one_name_get_distinct_names() {
    let mut c = vertex("s1", "1", "");
    c.wrapper.properties = (0..100_000).map(|i| ("n".to_owned(), i.to_string())).collect();
    let xml = written(&file(vec![page("p0", "Plan", vec![c])]));
    assert!(xml.contains(r#" n="0" n_2="1" n_3="2""#), "the first three");
    assert!(xml.contains(r#" n_100000="99999" id="s1">"#), "the last");
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- any file

/// Any text, with the characters XML escapes, cannot hold, or white space often.
fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        proptest::collection::vec(
            prop_oneof![
                Just('&'),
                Just('<'),
                Just('>'),
                Just('"'),
                Just('\''),
                Just('%'),
                Just('\n'),
                Just('\r'),
                Just('\t'),
                Just('\u{0}'),
                Just('\u{FFFE}'),
                Just('a'),
                Just(' ')
            ],
            0..12
        )
        .prop_map(|c| c.into_iter().collect()),
    ]
}

fn any_cell(n: usize) -> impl Strategy<Value = FileCell> {
    (
        text(),
        proptest::option::of(text()),
        proptest::option::of(text()),
        any::<bool>(),
        any::<bool>(),
        proptest::collection::vec((text(), text()), 0..4),
    )
        .prop_map(move |(label, link, tooltip, new_window, placeholders, properties)| {
            let mut c = vertex(&format!("s{n}"), "1", &label);
            c.cell.link = link;
            c.wrapper = Wrapper { tooltip, link_new_window: new_window, placeholders, tags: None, properties };
            c
        })
}

fn any_page(i: usize) -> impl Strategy<Value = Page> {
    let cells = (0usize..20).prop_flat_map(|n| (0..n).map(any_cell).collect::<Vec<_>>());
    (text(), cells, proptest::collection::vec((text(), text()), 0..3)).prop_map(move |(name, cells, data)| {
        let mut p = page(&format!("p{i}"), &format!("P{i} {}", name.chars().take(20).collect::<String>()), cells);
        p.data = data;
        p
    })
}

/// A page name as the reader keeps what the writer writes: without what XML cannot hold, a control character as a space.
fn kept_name(name: &str) -> String {
    name.chars().filter(|c| decode::keep_char(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn any_file_is_read_with_no_refusal(
        pages in (1usize..4).prop_flat_map(|n| (0..n).map(any_page).collect::<Vec<_>>()),
        vars in proptest::collection::vec((text(), text()), 0..3),
        compressed in any::<bool>(),
    ) {
        let mut f = file(pages);
        f.vars = vars;
        f.compressed = compressed;
        let bytes = write_file(&f, &FileLimits::default()).expect("written");
        let read = read_back(&bytes);
        let names: Vec<String> = read.doc.pages.iter().map(|p| p.name.to_string()).collect();
        prop_assert_eq!(names, f.pages.iter().map(|p| kept_name(&p.name)).collect::<Vec<_>>());
    }

    #[test]
    fn a_property_name_is_an_xml_name_that_nothing_holds(name in text(), taken in proptest::collection::vec(text(), 0..6)) {
        let held = property_name(&name, &taken);
        prop_assert!(diacraft_container::xml::is_name(&held), "{:?}", held);
        prop_assert!(!held.contains(':'));
        prop_assert!(!taken.contains(&held));
        prop_assert!(!["id", "label", "tooltip", "link", "linkTarget", "placeholders", "tags"].contains(&held.as_str()));
        let mut more = taken.clone();
        more.push(held.clone());
        prop_assert!(property_name(&name, &more) != held);
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- one model of cells

/// A model of cells with their wrappers, as Copy as draw.io Diagram puts it on the clipboard, is a page's model as a file writes it.
#[test]
fn a_model_of_cells_holds_their_wrappers_as_a_file_page_does() {
    let mut wrapped = vertex("2", "1", "Cost %Cost%");
    wrapped.cell.link = Some("https://example.com/".to_owned());
    wrapped.wrapper = Wrapper {
        tooltip: Some("a \"tip\"".to_owned()),
        link_new_window: true,
        placeholders: true,
        tags: None,
        properties: vec![("Cost".to_owned(), "12".to_owned()), ("id".to_owned(), "7".to_owned())],
    };
    let cells = vec![wrapped, vertex("3", "1", "")];
    let xml = write_cells_model(&cells, 1 << 20).expect("written");
    assert!(
        xml.starts_with(r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>"#) && xml.ends_with("</root></mxGraphModel>"),
        "{xml}"
    );
    let page = written(&file(vec![page("p0", "Page-1", cells)]));
    let body = &xml[xml.find("<UserObject").expect("wrapped")..xml.rfind("</root>").expect("the root")];
    assert!(page.contains(body), "{xml}\n{page}");
    assert!(body.contains(r#"label="Cost %Cost%" tooltip="a &quot;tip&quot;" link="https://example.com/" linkTarget="_blank" placeholders="1" Cost="12" id_2="7" id="2""#), "{body}");
    assert!(
        body.contains(r#"<mxCell id="3" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1">"#),
        "a cell with no label has no value: {body}"
    );
    let read = read_back(xml.as_bytes());
    assert_eq!(top(&read).len(), 2);
}

/// One cell, as Copy as draw.io Diagram puts it on the clipboard but for its style, and the percent-encoding of it.
#[test]
fn v2s_model_is_written_as_the_spec_writes_it_but_for_its_style() {
    let xml = write_cells_model(&[vertex("2", "1", "Alpha")], 1 << 20).expect("written");
    assert_eq!(
        xml,
        r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Alpha" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#
    );
    let encoded = diacraft_mxfile::write::encode_component(&xml, 1 << 20).expect("encoded");
    assert!(encoded.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{encoded}");
    assert_eq!(decode::uri_decode(encoded.as_bytes()).expect("percent-encoded UTF-8"), xml);
}

#[test]
fn a_model_of_cells_escapes_its_values_and_leaves_out_what_xml_cannot_hold() {
    let mut cell = vertex("a\"<", "1", "x & <y>\n\"z\"\u{1}\t");
    cell.cell.link = Some("https://e.x/?a=1&b=2".to_owned());
    let xml = write_cells_model(&[cell], 1 << 20).expect("written");
    assert!(
        xml.contains(r#"<UserObject label="x &amp; &lt;y&gt;&#xa;&quot;z&quot;&#x9;" link="https://e.x/?a=1&amp;b=2" id="a&quot;&lt;">"#),
        "{xml}"
    );
    read_back(xml.as_bytes());
}

#[test]
fn a_model_of_cells_is_written_at_exactly_its_bytes_and_refused_one_byte_short() {
    let cells: Vec<FileCell> = (0..10).map(|i| vertex(&format!("s{i}"), "1", "label")).collect();
    let full = write_cells_model(&cells, 1 << 20).expect("written");
    assert_eq!(write_cells_model(&cells, full.len()), Ok(full.clone()));
    assert_eq!(write_cells_model(&cells, full.len() - 1), Err(diacraft_mxfile::write::WriteError::TooLarge(full.len() - 1)));
}

#[test]
fn a_model_of_cells_past_its_bytes_is_refused_before_it_is_held() {
    let cells = vec![vertex("2", "1", &"x".repeat(1000))];
    assert_eq!(write_cells_model(&cells, 500), Err(diacraft_mxfile::write::WriteError::TooLarge(500)));
    assert!(write_cells_model(&cells, 4000).is_ok());
}

/// A cell that holds nothing on the heap, so that a million of them are made quickly and kept small.
fn bare() -> FileCell {
    FileCell {
        cell: Cell {
            id: String::new(),
            parent: String::new(),
            label: String::new(),
            style: Vec::new(),
            link: None,
            shape: boxed(0.0, 0.0, 1.0, 1.0),
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    }
}

#[test]
fn a_model_of_cells_leaves_room_for_the_root_and_the_layer_the_reader_counts() {
    use diacraft_mxfile::write::WriteError;
    // R38 counts the root cell and the layer as cells: a model holds two cells of its own fewer than a page's cap.
    let page = Limits::default().max_shapes_per_page;
    let cells = vec![bare(); page - 1];
    assert_eq!(write_cells_model(&cells, 1_024), Err(WriteError::TooManyCells(page - 1)));
    assert_eq!(write_cells_model(&cells[..page - 2], 1_024), Err(WriteError::TooLarge(1_024)), "at the cap the count is no refusal");
}

/// A file of two pages of a hundred shapes each, with labels, styles and connectors.
fn busy(compressed: bool) -> File {
    let cells = |page: usize| -> Vec<FileCell> {
        (0..100)
            .map(|i| {
                let mut c = vertex(&format!("s{page}_{i}"), "1", &format!("Shape {i} of page {page}"));
                c.cell.style.push(("fillColor", "#DAE8FC".to_owned()));
                c
            })
            .collect()
    };
    let mut f = file(vec![page("p0", "One", cells(0)), page("p1", "Two", cells(1))]);
    f.compressed = compressed;
    f
}

#[test]
fn w_r12_a_file_the_reader_would_refuse_for_its_work_is_not_written() {
    for compressed in [false, true] {
        let file = busy(compressed);
        let bytes = write_file(&file, &FileLimits::default()).expect("written with the reader's own budget");
        let mut work = diacraft_mxfile::ReadWork::default();
        diacraft_mxfile::read_counted(&bytes, &Limits::default(), &mut work).expect("read");
        let cost = work.total();
        let at = |max_read_work| write_file(&file, &FileLimits { max_read_work, ..FileLimits::default() });
        assert_eq!(at(cost).expect("the reader takes it"), bytes);
        match at(cost - 1) {
            Err(FileWriteError::ReadBackRefused { class, reason }) => {
                assert_eq!(class, "drawio_too_complex", "compressed {compressed}: {reason}");
                assert!(reason.contains(&(cost - 1).to_string()), "the refusal names the cap: {reason}");
            }
            other => panic!("compressed {compressed}: {other:?}"),
        }
    }
}

/// `shapes` shapes, each with an inline stencil of its own of 100 curves: a drawing of curved outlines, small as a file.
fn curved(shapes: u32) -> File {
    let cells = (0..shapes)
        .map(|i| {
            let curves = (0..100).map(|k| Segment::Curve {
                x1: f64::from(k + i) * 0.37,
                y1: f64::from(k) * 0.91,
                x2: f64::from(k) * 0.53,
                y2: f64::from(k + i) * 0.17,
                x3: f64::from(k) * 0.71,
                y3: f64::from(i) * 0.29,
            });
            let path = std::iter::once(Segment::Move { x: 0.0, y: 0.0 }).chain(curves).collect();
            let outline = Stencil { width: 120.0, height: 60.0, parts: vec![Part { figure: Figure::Path(path), paint: Paint::Stroke }] };
            let mut c = vertex(&format!("s{i}"), "1", "");
            c.cell.style = vec![("shape", stencil_value(&outline).expect("a stencil the reader builds"))];
            c
        })
        .collect();
    file(vec![page("p0", "Curves", cells)])
}

#[test]
fn w_r12_a_drawing_of_many_curved_outlines_is_written_and_reads_back_a_row_a_curve() {
    // 300 shapes of 100 curves: under a mebibyte of file. At sixteen lines a curve their outlines passed the reader's budget of memory.
    let bytes = write_file(&curved(300), &FileLimits::default()).expect("written");
    assert!(bytes.len() < 1 << 20, "{} bytes", bytes.len());
    let read = read_back(&bytes);
    assert!(read.report.model_bytes < 256 << 20, "{} bytes of model", read.report.model_bytes);
}

#[test]
fn w_r12_a_file_is_written_only_when_the_reader_has_the_memory_for_its_model() {
    for file in [curved(3), busy(false), busy(true)] {
        let bytes = write_file(&file, &FileLimits::default()).expect("written");
        let held = read_back(&bytes).report.model_bytes;
        let at = |max_model_bytes| write_file(&file, &FileLimits { max_model_bytes, ..FileLimits::default() });
        assert_eq!(at(held).expect("the reader takes it"), bytes);
        match at(held - 1) {
            Err(FileWriteError::ReadBackRefused { class, reason }) => {
                assert_eq!(class, "out_of_memory", "{reason}");
                assert!(reason.contains(&(held - 1).to_string()), "the refusal names the budget: {reason}");
            }
            other => panic!("{:?}", other.map(|b| b.len())),
        }
    }
}

#[test]
fn a_plain_label_that_ends_in_a_line_break_reads_back_with_it() {
    // As a text whose one paragraph ends in a break is written: plain, its line breaks line feeds.
    for (label, want) in [("one\n", "one\u{2028}"), ("one\ntwo\n\n", "one\u{2028}two\u{2028}\u{2028}")] {
        let bytes = write_file(&file(vec![page("p0", "P", vec![vertex("s1", "1", label)])]), &FileLimits::default()).expect("written");
        assert_eq!(crate::model::text_vectors::text(&only(&read_back(&bytes))), want, "{label:?}");
    }
}
