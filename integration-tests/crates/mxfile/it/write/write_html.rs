//! A label of runs as draw.io's HTML (S-W4, vector V25), read back by this crate's own reader (S-R25).

use diacraft_mxfile::write::{Cell, Shape};
use diacraft_mxfile::write_file::{File, FileCell, FileLimits, Page, Wrapper, write_file};
use diacraft_mxfile::write_html::{Align, Paragraph, Run, Script, html_label, placeholder_text};
use diacraft_mxfile::{Limits, Read, read};

use crate::model::mapping_vectors::shapes_model::only;
use crate::model::text_vectors::text;

fn run(text: &str) -> Run {
    Run { text: text.to_owned(), ..Run::default() }
}

fn para(runs: Vec<Run>) -> Paragraph {
    Paragraph { align: None, bullet: false, runs }
}

fn bullet(align: Option<Align>, t: &str) -> Paragraph {
    Paragraph { align, bullet: true, runs: vec![run(t)] }
}

fn red(text: &str) -> Run {
    Run { colour: Some("#FF0000".to_owned()), ..run(text) }
}

fn bold(text: &str) -> Run {
    Run { bold: true, ..run(text) }
}

/// The reader's drawing of one cell with `value` as its HTML label.
fn read_label(value: &str) -> Read {
    let keys = [("html", "1"), ("fontFamily", "Helvetica"), ("fontSize", "12"), ("fontColor", "#000000"), ("align", "center")];
    let cell = FileCell {
        cell: Cell {
            id: "s1".to_owned(),
            parent: "1".to_owned(),
            label: value.to_owned(),
            style: keys.iter().map(|(k, v)| (*k, (*v).to_owned())).collect(),
            link: None,
            shape: Shape::Vertex { x: 0.0, y: 0.0, width: 300.0, height: 200.0 },
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    };
    let page = Page { id: "p0".to_owned(), name: "P".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, cells: vec![cell], ..Page::default() };
    let file = File { pages: vec![page], ..File::default() };
    let bytes = write_file(&file, &FileLimits::default()).unwrap();
    let escaped = value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    assert!(String::from_utf8_lossy(&bytes).contains(&format!("value=\"{escaped}\"")), "{}", String::from_utf8_lossy(&bytes));
    read(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

/// The `Character` rows of a shape as `(Style, Color)`.
fn character_rows(shape: &diacraft_doc::Shape) -> Vec<(String, String)> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Character")
        .flat_map(|s| s.rows.iter())
        .map(|r| {
            let value = |name: &str| r.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
            (value("Style"), value("Color"))
        })
        .collect()
}

#[test]
fn v25_paragraphs_runs_two_spaces_a_line_break_and_an_empty_line() {
    let value = html_label(&[para(vec![bold("Title")]), para(vec![red("a  b\nc")]), para(Vec::new())]);
    assert_eq!(value, r#"<div><b>Title</b></div><div><span style="color:#FF0000">a &nbsp;b<br>c</span></div><div><br></div>"#);
    let read = read_label(&value);
    let shape = only(&read);
    let shown = text(&shape);
    assert!(shown.starts_with("Title"), "{shown:?}");
    assert!(shown.contains("a \u{a0}b"), "{shown:?}");
    assert!(shown.trim_end().ends_with('c') && shown.ends_with(['\n', '\u{2029}']), "an empty third paragraph: {shown:?}");
    let rows = character_rows(&shape);
    assert!(rows.iter().any(|(style, _)| style == "1"), "a bold run: {rows:?}");
    assert!(rows.iter().any(|(_, colour)| colour.eq_ignore_ascii_case("#FF0000")), "a red run: {rows:?}");
}

#[test]
fn v25_bullets_aligned_right_are_one_list() {
    let value = html_label(&[bullet(Some(Align::Right), "x"), bullet(Some(Align::Right), "y")]);
    assert_eq!(value, r#"<ul><li style="text-align:right">x</li><li style="text-align:right">y</li></ul>"#);
    let shown = text(&only(&read_label(&value)));
    assert!(shown.contains("\u{2022} x") && shown.contains("\u{2022} y"), "{shown:?}");
}

#[test]
fn s_w4_each_alignment_a_list_between_paragraphs_and_an_empty_bullet() {
    let aligned = |a| Paragraph { align: Some(a), bullet: false, runs: vec![run("t")] };
    assert_eq!(
        html_label(&[aligned(Align::Left), aligned(Align::Center), aligned(Align::Justify)]),
        r#"<div style="text-align:left">t</div><div style="text-align:center">t</div><div style="text-align:justify">t</div>"#
    );
    assert_eq!(
        html_label(&[bullet(None, "a"), para(vec![run("m")]), bullet(None, "b"), bullet(None, "")]),
        "<ul><li>a</li></ul><div>m</div><ul><li>b</li><li><br></li></ul>"
    );
    assert_eq!(
        html_label(&[Paragraph { align: Some(Align::Right), bullet: false, runs: vec![run("")] }]),
        r#"<div style="text-align:right"><br></div>"#
    );
    assert_eq!(html_label(&[]), "");
}

#[test]
fn s_w4_a_run_is_a_span_with_only_what_differs_then_b_i_u_s_and_sub_or_sup_inside() {
    let full = Run {
        text: "x".to_owned(),
        font: Some("Arial".to_owned()),
        size_px: Some(14.0),
        colour: Some("#0000FF".to_owned()),
        bold: true,
        italic: true,
        underline: true,
        strike: true,
        script: Script::Sub,
    };
    assert_eq!(
        html_label(&[para(vec![full])]),
        r#"<div><span style="font-family:Arial;font-size:14px;color:#0000FF"><b><i><u><s><sub>x</sub></s></u></i></b></span></div>"#
    );
    let sup = Run { script: Script::Super, ..run("2") };
    let size = Run { size_px: Some(10.556), ..run("s") };
    assert_eq!(html_label(&[para(vec![run("x"), sup, size, run("")])]), r#"<div>x<sup>2</sup><span style="font-size:10.56px">s</span></div>"#);
}

#[test]
fn s_w4_a_font_name_loses_what_would_end_the_value_and_a_bad_size_or_colour_is_left_out() {
    let odd = Run { font: Some("A;r\"i,a<l> & Co".to_owned()), size_px: Some(f64::NAN), colour: Some("red;x".to_owned()), ..run("t") };
    assert_eq!(html_label(&[para(vec![odd])]), r#"<div><span style="font-family:Arial &amp; Co">t</span></div>"#);
    let nothing = Run { font: Some(";\"".to_owned()), size_px: Some(0.0), ..run("t") };
    assert_eq!(html_label(&[para(vec![nothing])]), "<div>t</div>");
}

#[test]
fn s_w4_markup_is_escaped_spaces_and_tabs_are_kept_and_runs_share_the_paragraph() {
    assert_eq!(html_label(&[para(vec![run("a<b>&amp;")])]), "<div>a&lt;b&gt;&amp;amp;</div>");
    // A leading space, a trailing one, spaces after spaces and a tab, across runs.
    assert_eq!(html_label(&[para(vec![run(" a "), run(" b\tc ")])]), "<div>&nbsp;a &nbsp;b&nbsp;&nbsp;&nbsp;&nbsp;c&nbsp;</div>");
    // A run of one space between words stays as it is.
    assert_eq!(html_label(&[para(vec![run("a "), bold("b")])]), "<div>a <b>b</b></div>");
    // A carriage return with a line feed is one break; what XML cannot hold is left out.
    assert_eq!(html_label(&[para(vec![run("a\r\nb\rc\u{1}d")])]), "<div>a<br>b<br>cd</div>");
}

#[test]
fn m_out_text_r5_percent_is_doubled_and_placeholders_are_kept() {
    let parts = [Ok("50% of ".to_owned()), Err("Cost".to_owned()), Ok(" %".to_owned()), Err("page".to_owned())];
    assert_eq!(placeholder_text(&parts), "50%% of %Cost% %%%page%");
    assert_eq!(placeholder_text(&[]), "");
}

#[test]
fn s_w4_a_text_that_ends_in_a_line_break_keeps_the_line() {
    // A `br` at the end of a block makes no line of its own (S-R25), so the writer writes a second one.
    let value = html_label(&[para(vec![run("a\n")]), para(vec![run("b")])]);
    assert_eq!(value, "<div>a<br><br></div><div>b</div>");
    assert_eq!(text(&only(&read_label(&value))), "a\u{2028}\nb");
    assert_eq!(html_label(&[para(vec![run("\n")])]), "<div><br><br></div>");
}

#[test]
fn s_w4_a_space_beside_a_line_break_is_kept_so_that_the_label_reopens_with_it() {
    // S-W4: HTML folds a space beside a `br` away.
    for runs in [vec![run("a \n b")], vec![run("a "), run("\n"), run(" b")]] {
        let value = html_label(&[para(runs)]);
        assert_eq!(value, "<div>a&nbsp;<br>&nbsp;b</div>");
        assert_eq!(text(&only(&read_label(&value))), "a\u{a0}\u{2028}\u{a0}b");
    }
    assert_eq!(html_label(&[para(vec![run("a  \n\n  b")])]), "<div>a &nbsp;<br><br>&nbsp;&nbsp;b</div>");
}

#[test]
fn s_w4_a_font_name_with_an_apostrophe_or_a_backslash_keeps_the_size_and_colour_after_it() {
    // An apostrophe in an unquoted CSS value opens a string, and a backslash escapes what follows it: either swallows the rest of the `style`.
    let rows_of = |name: &str| {
        let styled = Run { font: Some(name.to_owned()), size_px: Some(30.0), colour: Some("#FF0000".to_owned()), ..run("t") };
        let value = html_label(&[para(vec![styled])]);
        assert!(!value.contains(['\'', '\\']), "{value}");
        let shape = only(&read_label(&value));
        let rows: Vec<(String, String)> = shape
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "Character")
            .flat_map(|s| s.rows.iter())
            .map(|r| {
                let value = |name: &str| r.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
                (value("Size"), value("Color"))
            })
            .collect();
        (value, rows)
    };
    let (_, plain) = rows_of("OReilly Sans");
    assert!(plain.iter().any(|(size, colour)| size == "0.3" && colour.eq_ignore_ascii_case("#FF0000")), "{plain:?}");
    for name in ["O'Reilly Sans", "OReilly\\ Sans"] {
        let (value, rows) = rows_of(name);
        assert_eq!(rows, plain, "{value}");
    }
    let nothing = Run { font: Some("'\\".to_owned()), ..run("t") };
    assert_eq!(html_label(&[para(vec![nothing])]), "<div>t</div>");
}

#[test]
fn s_w4_a_return_and_a_line_feed_split_between_two_runs_are_one_break() {
    assert_eq!(html_label(&[para(vec![run("a\r"), run("\nb")])]), "<div>a<br>b</div>");
    assert_eq!(html_label(&[para(vec![bold("a\r"), run("\nb")])]), "<div><b>a<br></b>b</div>");
    // A run of nothing, or of the line feed alone, between them changes nothing.
    assert_eq!(html_label(&[para(vec![run("a\r"), run(""), run("\nb")])]), "<div>a<br>b</div>");
    assert_eq!(html_label(&[para(vec![run("a\r"), run("\n"), run("b")])]), "<div>a<br>b</div>");
    // Two returns are two breaks, and so are a line feed and then another.
    assert_eq!(html_label(&[para(vec![run("a\r"), run("\rb")])]), "<div>a<br><br>b</div>");
    assert_eq!(html_label(&[para(vec![run("a\r\n"), run("\nb")])]), "<div>a<br><br>b</div>");
}
