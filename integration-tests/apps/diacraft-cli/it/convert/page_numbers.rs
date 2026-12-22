//! Public issue #19: `--page N` of `export` and `convert`, `document.inspect` of `run` and the MCP server's `doc_inspect` all number the pages one way: **the foreground
//! pages first, in the order the file lists them, then the background pages, in theirs** (the ruling "Tab order"). A file lists its background pages
//! first, so `--page 1` drew the background page of such a file and `document.inspect` listed it first. A save keeps the file's order.
//!
//! The fixture is our own, built in code from the structure the issue describes. No file of the issue is used.

use serde_json::{Value, json};

use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};

use crate::{TempDir, cli, json_lines, s, text};

/// The pages as they are numbered, page 1 first: `(name, the colour of its own box)`.
const NUMBERED: [(&str, &str); 3] = [("Main", "#ff0000"), ("Second", "#00ff00"), ("Frame", "#0000ff")];

/// A 4 by 3 inch box of `fill`, [1, 3] x [1, 2] in paper inches.
fn boxed(fill: &str) -> String {
    shape(
        1,
        &format!(
            r##"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/>
<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{fill}"/><Cell N="LinePattern" V="0"/>
<Section N="Geometry" IX="0">
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row>
<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
</Section>"##
        ),
    )
}

/// The pages index lists the background page `Frame` (a blue box) first, then `Main` (red) and `Second` (green), which both show it: 4 by 3 inch pages.
fn background_then_two() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Frame").attrs(r#" Background="1""#).sheet(sheet).shapes(&boxed("#0000FF")))
        .page(PageSpec::new(2, "Main").attrs(r#" BackPage="1""#).sheet(sheet).shapes(&boxed("#FF0000")))
        .page(PageSpec::new(3, "Second").attrs(r#" BackPage="1""#).sheet(sheet).shapes(&boxed("#00FF00")))
        .build()
}

/// The name of the page `export` drew, and the SVG it wrote.
fn exported(drawing: &std::path::Path, out: &std::path::Path, page: Option<&str>) -> (String, String) {
    let mut args = vec!["export", s(drawing), "--out", s(out)];
    if let Some(n) = page {
        args.extend(["--page", n]);
    }
    let run = cli(&args, None);
    assert!(run.status.success(), "--page {page:?}: {}", text(&run.stderr));
    let name = json_lines(&run.stdout)[0]["page"]["name"].as_str().unwrap().to_owned();
    (name, std::fs::read_to_string(out).unwrap())
}

#[test]
fn page_n_of_export_counts_the_foreground_pages_first_then_the_background_pages() {
    let dir = TempDir::new("page-numbers-export");
    let drawing = dir.write("issue19.vsdx", &background_then_two());
    let out = dir.path("p.svg");
    for (n, (name, fill)) in NUMBERED.iter().enumerate() {
        let number = (n + 1).to_string();
        let (drawn, svg) = exported(&drawing, &out, Some(&number));
        assert_eq!(drawn, *name, "--page {number}");
        assert!(svg.contains(&format!("fill=\"{fill}\"")), "--page {number}: the box of {name}");
        if *name != "Frame" {
            assert!(svg.contains("fill=\"#0000ff\""), "--page {number}: {name} shows its background page behind its own shapes");
        }
    }
    // With no `--page`, page 1.
    assert_eq!(exported(&drawing, &out, None).0, "Main");
    // Past the last page: refused in words, and nothing written.
    let missing = dir.path("missing.svg");
    let run = cli(&["export", s(&drawing), "--page", "4", "--out", s(&missing)], None);
    assert!(!run.status.success());
    assert!(text(&run.stderr).contains("the drawing has 3 pages: there is no page 4"), "{}", text(&run.stderr));
    assert!(!missing.exists());
    // `convert` to a picture is export's.
    let picture = dir.path("c.svg");
    let run = cli(&["convert", s(&drawing), "--page", "2", "--out", s(&picture)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert_eq!(json_lines(&run.stdout)[0]["page"]["name"], "Second");
}

/// The names `document.inspect` lists, in order, and whether each is a background page.
fn inspected(doc: &Value) -> Vec<(String, bool)> {
    doc["pages"].as_array().unwrap().iter().map(|p| (p["name"].as_str().unwrap().to_owned(), p["background"].as_bool().unwrap())).collect()
}

#[test]
fn document_inspect_the_mcp_server_and_export_give_a_page_the_same_number() {
    let dir = TempDir::new("page-numbers-agree");
    let drawing = dir.write("issue19.vsdx", &background_then_two());
    let want: Vec<(String, bool)> = NUMBERED.iter().map(|(name, _)| ((*name).to_owned(), *name == "Frame")).collect();

    // `run`: the command line's steps.
    let open = json!({"path": s(&drawing)}).to_string();
    let run = cli(&["run", "--cmd", "file.open", "--params", &open, "--cmd", "document.inspect"], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let lines = json_lines(&run.stdout);
    let by_run = inspected(&lines[1]["result"]);
    assert_eq!(by_run, want, "{}", lines[1]);

    // The MCP server, with no window.
    let request = |id: u64, tool: &str, arguments: Value| {
        format!("{}\n", json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}))
    };
    let input = [
        format!(
            "{}\n",
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}})
        ),
        format!("{}\n", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})),
        request(2, "command_run", json!({"id": "file.open", "params": {"path": s(&drawing)}})),
        request(3, "doc_inspect", json!({})),
    ]
    .concat();
    let mcp = cli(&["mcp", "--headless"], Some(input.as_bytes()));
    assert_eq!(mcp.status.code(), Some(0), "{}", text(&mcp.stderr));
    let replies = json_lines(&mcp.stdout);
    let doc: Value = serde_json::from_str(replies[2]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(inspected(&doc), by_run, "the MCP server lists the pages as `run` does");

    // Page N of `export` is the N-th page `document.inspect` lists.
    let out = dir.path("p.svg");
    for (n, (name, _)) in by_run.iter().enumerate() {
        assert_eq!(&exported(&drawing, &out, Some(&(n + 1).to_string())).0, name, "page {}", n + 1);
    }
}

#[test]
fn a_save_keeps_the_order_the_file_lists_its_pages_in() {
    let dir = TempDir::new("page-numbers-save");
    let drawing = dir.write("issue19.vsdx", &background_then_two());
    let copy = dir.path("copy.vsdx");
    let run = cli(&["convert", s(&drawing), "--out", s(&copy)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let bytes = std::fs::read(&copy).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    // The pages index, the part the format names `pages/pages.xml` in its folder.
    let name = package.parts().find(|name| name.ends_with("/pages/pages.xml")).expect("a pages index").to_owned();
    let index = String::from_utf8(package.part(&name).expect("a pages index").to_vec()).unwrap();
    let at: Vec<usize> = ["Frame", "Main", "Second"]
        .iter()
        .map(|name| {
            index.find(&format!("Name='{name}'")).or_else(|| index.find(&format!("Name=\"{name}\""))).unwrap_or_else(|| panic!("{name} in {index}"))
        })
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "the copy lists Frame, Main, Second, as the file did: {index}");
    // And the copy is numbered as the file was.
    let out = dir.path("p.svg");
    assert_eq!(exported(&copy, &out, Some("1")).0, "Main");
    assert_eq!(exported(&copy, &out, Some("3")).0, "Frame");
}
