//! A drawing of a VSDX file is saved as an `.odg`: what the format's markup says is written, what it cannot say rides in DiaCraft's data in the file, and nothing is refused for it.
//!
//! **Every drawing here is composed** from the format's own specification. Each is saved, the file is read again and compared with the drawing ([`Trip::same`]), saved a second time with no change and saved
//! after an edit.

mod alt_text;
mod backward_groups;
mod boxes_of_lines;
mod constructs;
mod deletions;
mod figures;
mod formulas_of_masters;
mod glue;
mod glued_ends;
mod group_angles;
mod last_breaks;
mod line_groups;
mod members;
mod old_pins;
mod pages;
mod pictures;
mod repeated_ids;
mod repeated_sections;
mod route_style;
mod routes;
mod style_looks;
mod text_styles;
mod together;
mod windows_metafile;
mod words_away;

use diacraft_doc::{Document, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::{package, part_bytes, part_names, read_back};

/// A drawing opened from the composed VSDX bytes and saved as an `.odg`.
pub(crate) struct Trip {
    dir: Dir,
    /// The drawing as the VSDX file gave it.
    pub before: Document,
    /// What the save said.
    pub said: Value,
}

impl Trip {
    /// Opens `bytes` and saves the drawing as `b.odg`; a refusal is its words.
    pub fn try_of(bytes: &[u8]) -> Result<Trip, String> {
        let dir = Dir::new();
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", bytes) }));
        let before = s.document().unwrap().clone();
        let said = s.execute("file.save_as", &json!({ "path": dir.path("b.odg") })).map_err(|e| e.to_string())?;
        Ok(Trip { dir, before, said })
    }

    pub fn of(bytes: &[u8]) -> Trip {
        Trip::try_of(bytes).unwrap_or_else(|words| panic!("not saved: {words}"))
    }

    /// The classes the check after the save found to differ.
    pub fn classes(&self) -> Vec<String> {
        assert_eq!(self.said["checked"]["done"], json!(true), "the save read its file back: {}", self.said["checked"]);
        self.said["checked"]["classes"].as_array().unwrap().iter().map(|c| c["class"].as_str().unwrap().to_owned()).collect()
    }

    /// The bytes of the file.
    pub fn bytes(&self) -> Vec<u8> {
        self.dir.read("b.odg")
    }

    /// The file with the text of its part `name` put as `text`, read again: what another program that changed it would give.
    pub fn with_part(&self, name: &str, text: String) -> Document {
        read_back(&self.package_with(name, text)).0
    }

    /// The bytes of the file with the text of its part `name` put as `text`, its pictures with it.
    pub fn package_with(&self, name: &str, text: String) -> Vec<u8> {
        let bytes = self.bytes();
        let mut files: Vec<(String, Vec<u8>)> = part_names(&bytes)
            .into_iter()
            .filter(|name| name != "mimetype" && !name.starts_with("META-INF/"))
            .filter_map(|name| Some((name.clone(), part_bytes(&bytes, &name)?)))
            .collect();
        files.iter_mut().find(|(part, _)| part == name).expect("the file has the part").1 = text.into_bytes();
        package("application/vnd.oasis.opendocument.graphics", files)
    }

    /// The path of a file `name` beside the drawing's.
    pub fn beside(&self, name: &str) -> String {
        self.dir.path(name)
    }

    /// The drawing of the VSDX file, opened and never saved.
    pub fn first(&self) -> Session {
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": self.dir.path("a.vsdx") }));
        s
    }

    /// The file opened as a person opens it.
    pub fn open(&self) -> Session {
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": self.dir.path("b.odg") }));
        s
    }

    /// The file read again.
    pub fn after(&self) -> Document {
        self.open().document().unwrap().clone()
    }

    /// The file holds the whole drawing: the check found nothing, and neither does a comparison here. Then a save with no change, and a save after the first shape of the drawing is moved.
    pub fn same(&self) {
        assert_eq!(self.classes(), Vec::<String>::new(), "the check after the save: {}", self.said["checked"]);
        assert_eq!(differences(&self.before, &self.after()), Vec::<String>::new());
        self.saves_again();
    }

    /// A save of the file with no change leaves its bytes, and one after an edit is written and holds the drawing: the first shape moved, and the page's shapes given another fill.
    pub fn saves_again(&self) {
        let bytes = self.dir.read("b.odg");
        let mut s = self.open();
        run(&mut s, "file.save", json!({}));
        assert!(self.dir.read("b.odg") == bytes, "a save with no change leaves the file as it is");
        let (page, first) = {
            let page = s.document().unwrap().pages.iter().find(|page| !page.shapes.is_empty()).unwrap();
            (page.id, page.shapes.get(0).unwrap().id)
        };
        self.holds_after("shape.move", json!({ "page": page, "ids": [first], "dx": 0.5, "dy": 0.25 }));
    }

    /// The file opened, the command `command` run, and saved into itself: the check of the save finds nothing, and the file read again is the drawing as it was edited. The file is then put back.
    pub fn holds_after(&self, command: &str, params: Value) -> Document {
        let bytes = self.dir.read("b.odg");
        let mut s = self.open();
        run(&mut s, command, params.clone());
        let edited = s.document().unwrap().clone();
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{command} {params}: {said}");
        let after = self.after();
        // A color that a person gives a shape of the file is `RGB(r,g,b)` in the window, and the file says the color alone (`constant_colour`): the check passes over that formula too.
        let chosen = |line: &str| {
            ["FillForegnd", "LineColor"].iter().any(|cell| line.ends_with(&format!("the formula of None.{cell} is lost: RGB(18,52,86)")))
        };
        // Words put another way or taken away leave the formatting that the file's own words had, which a save asks no file for.
        let earlier = |line: &str| params.get("text").is_some() && line.contains("the text held the formatting of");
        let found: Vec<String> = differences(&edited, &after).into_iter().filter(|line| !chosen(line) && !earlier(line)).collect();
        assert_eq!(found, Vec::<String>::new(), "{command} {params}");
        self.dir.write("b.odg", &bytes);
        after
    }
}

/// What the drawing `before` has that `after` has another way. Two things are none: the markup that spells a route or the cells of a member is written again after an edit, so what it held is another
/// text; and the look of a guide, which an `.odg` gives no fill and no line, for it is drawn in no file.
fn differences(before: &Document, after: &Document) -> Vec<String> {
    let guide = |line: &str| {
        line.contains("(\"Guide\")") && ["FillPattern", "LinePattern"].iter().any(|cell| line.contains(&format!("the file adds None.{cell} = \"0\"")))
    };
    let found = diacraft_engine::check::explain(before, after).into_iter();
    found.filter(|line| !line.contains("a held value of the shape did not come back") && !guide(line)).collect()
}

/// The page of every drawing here: letter size, with the cells `more` beside its size.
pub(crate) fn page(more: &str, shapes: &str) -> PageSpec {
    PageSpec::new(1, "Page-1").sheet(&format!(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>{more}"#)).shapes(shapes)
}

/// A rectangle with its own cells, a geometry section and a text, on the root style.
pub(crate) fn rect(id: u32, x: f64, y: f64) -> String {
    format!(
        concat!(
            r#"<Shape ID="{id}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="2"/>"#,
            r#"<Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#,
            r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0"/></Row>"#,
            r#"<Row T="LineTo" IX="2"><Cell N="X" V="2" F="Width*1"/><Cell N="Y" V="0" F="Height*0"/></Row>"#,
            r#"<Row T="LineTo" IX="3"><Cell N="X" V="2" F="Width*1"/><Cell N="Y" V="1" F="Height*1"/></Row>"#,
            r#"<Row T="LineTo" IX="4"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="1" F="Height*1"/></Row>"#,
            r#"<Row T="LineTo" IX="5"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0"/></Row></Section><Text>hello</Text></Shape>"#
        ),
        id = id,
        x = x,
        y = y
    )
}

/// The cells `cells`, each a name, a value and a formula (an empty one for none).
pub(crate) fn cells(cells: &[(&str, f64, &str)]) -> String {
    let formula = |f: &str| if f.is_empty() { String::new() } else { format!(r#" F="{f}""#) };
    cells.iter().map(|(name, v, f)| format!(r#"<Cell N="{name}" V="{v}"{}/>"#, formula(f))).collect()
}

/// The section `Geometry` of the points given, each with no formula: the first moved to, and a line to each of the others.
pub(crate) fn lines(points: &[(f64, f64)]) -> String {
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            format!(r#"<Row T="{}" IX="{}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#, if i == 0 { "MoveTo" } else { "LineTo" }, i + 1)
        })
        .collect();
    format!(r#"<Section N="Geometry" IX="0">{rows}</Section>"#)
}

/// A shape on the root style with the attributes `attrs` beside its `ID`, and the content `inner`.
pub(crate) fn shape(id: u32, attrs: &str, inner: &str) -> String {
    format!(r#"<Shape ID="{id}" LineStyle="0" FillStyle="0" TextStyle="0" {attrs}>{inner}</Shape>"#)
}

/// The drawing of the shapes given, on one page and the root style.
pub(crate) fn drawing(shapes: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(page("", shapes)).build()
}

/// The number the cell `name` of the shape `id` of the first page holds, the shape at any depth.
pub(crate) fn value(doc: &Document, id: u32, name: &str) -> f64 {
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("{name} of shape {id}"));
        }
        stack.extend(shape.children.iter());
    }
    panic!("shape {id} is on the page");
}

/// The characters of the text of the shape `id` of the first page, a field's as it shows them, the shape at any depth.
pub(crate) fn text(doc: &Document, id: u32) -> String {
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            let parts = shape.text.iter().flat_map(|text| text.parts.iter());
            return parts
                .filter_map(|part| match part {
                    TextPart::Chars(chars) => Some(chars.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect();
        }
        stack.extend(shape.children.iter());
    }
    panic!("shape {id} is on the page");
}

/// The root style as a VSDX file holds it, with the cells `more`.
pub(crate) fn root_style(more: &str) -> String {
    format!(
        concat!(
            r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/><Cell N="EnableTextProps" V="1"/>"#,
            r##"<Cell N="LineWeight" V="0.01"/><Cell N="LineColor" V="#000000"/><Cell N="LinePattern" V="1"/><Cell N="FillForegnd" V="#ffffff"/><Cell N="FillPattern" V="1"/>{more}</StyleSheet>"##
        ),
        more = more
    )
}

/// **The page cells of the root style** (`PageLeftMargin` and the others the pages of the drawing follow) ride in DiaCraft's data: one alone, and all of them.
#[test]
fn a_root_style_with_page_cells_is_saved() {
    let cells = [
        r#"<Cell N="PageLeftMargin" V="0.25"/>"#,
        r#"<Cell N="PageRightMargin" V="0.25"/>"#,
        r#"<Cell N="PageTopMargin" V="0.25"/>"#,
        r#"<Cell N="PageBottomMargin" V="0.25"/>"#,
        r#"<Cell N="PrintPageOrientation" V="1"/>"#,
        r#"<Cell N="PageWidth" V="8.5"/>"#,
        r#"<Cell N="PageHeight" V="11"/>"#,
    ];
    for cells in cells.iter().map(|c| (*c).to_owned()).chain([cells.concat()]) {
        let bytes = VsdxBuilder::new().styles(&root_style(&cells)).page(page("", &rect(1, 3.0, 5.0))).build();
        Trip::of(&bytes).same();
    }
}

/// **The order of the root style's sections**: a gradient before the paragraph, after it and on both sides of it, for lines and for fills. The reader puts the paragraph, which the markup says, first.
#[test]
fn a_root_style_with_a_gradient_before_its_paragraph_is_saved() {
    let gradient = |name: &str| {
        format!(
            r#"<Section N="{name}"><Row IX="0"><Cell N="GradientStopColor" V="1"/><Cell N="GradientStopColorTrans" V="0"/><Cell N="GradientStopPosition" V="0"/></Row></Section>"#
        )
    };
    let paragraph = concat!(
        r#"<Section N="Paragraph"><Row IX="0"><Cell N="IndFirst" V="0"/><Cell N="IndLeft" V="0"/><Cell N="IndRight" V="0"/><Cell N="SpLine" V="-1.2"/>"#,
        r#"<Cell N="SpBefore" V="0"/><Cell N="SpAfter" V="0"/><Cell N="HorzAlign" V="1"/></Row></Section>"#
    );
    let (line, fill) = (gradient("LineGradient"), gradient("FillGradient"));
    for sections in [
        [line.as_str(), paragraph, ""],
        [fill.as_str(), paragraph, ""],
        [paragraph, fill.as_str(), line.as_str()],
        [line.as_str(), paragraph, fill.as_str()],
        [fill.as_str(), line.as_str(), paragraph],
    ] {
        let bytes = VsdxBuilder::new().styles(&root_style(&sections.concat())).page(page("", &rect(1, 3.0, 5.0))).build();
        Trip::of(&bytes).same();
    }
}

/// **Style sheets that lack a name**: the `NameU` alone, the `Name` alone, neither (twice), and the same of the root style. A shape stands on one.
#[test]
fn style_sheets_that_lack_a_name_are_saved() {
    let style = |id: u32, names: &str| {
        format!(r#"<StyleSheet ID="{id}"{names} LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="LineWeight" V="0.0{id}"/></StyleSheet>"#)
    };
    let on = |id: u32| {
        rect(1, 3.0, 5.0).replace(r#"LineStyle="0" FillStyle="0" TextStyle="0""#, &format!(r#"LineStyle="{id}" FillStyle="{id}" TextStyle="{id}""#))
    };
    let after_the_root = [style(1, r#" NameU="Made style""#), style(2, r#" Name="Shown style""#), style(3, ""), style(5, "")].concat();
    for styles in [
        root_style("") + &after_the_root,
        root_style("").replace(r#" Name="No Style""#, "") + &style(3, ""),
        root_style("").replace(r#" NameU="No Style""#, "") + &style(3, ""),
        root_style("").replace(r#" NameU="No Style" Name="No Style""#, "") + &style(3, ""),
    ] {
        Trip::of(&VsdxBuilder::new().styles(&styles).page(page("", &on(3))).build()).same();
    }
}

/// **A drawing with no style sheet**, whose shapes name none or one that is not there.
#[test]
fn a_drawing_with_no_style_sheet_is_saved() {
    for shape in [rect(1, 3.0, 5.0), rect(1, 3.0, 5.0).replace(r#" LineStyle="0" FillStyle="0" TextStyle="0""#, "")] {
        let trip = Trip::of(&VsdxBuilder::new().styles("").page(page("", &shape)).build());
        assert_eq!(trip.before.styles.len(), 0, "the drawing has none");
        trip.same();
    }
}
