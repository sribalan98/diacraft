//! A drawing that holds many things an `.odg` says in its own way, each of which refused the save by itself: the save is written, and tells only what the file says otherwise.

use diacraft_testkit::package::{PageSpec, VsdxBuilder};

use super::windows_metafile::{on_page, part, pictured};
use super::{Trip, rect, root_style};

/// A root style with page cells and a gradient before its paragraph, a style sheet with a `NameU` alone and one with no name, pages with margins they inherit, with no size and with a background page the
/// drawing lacks, and a picture whose bytes are a Windows metafile's.
#[test]
fn a_drawing_with_every_reason_at_once_is_saved() {
    let root = concat!(
        r#"<Cell N="PageLeftMargin" V="0.25"/><Cell N="PrintPageOrientation" V="1"/><Cell N="DrawingScale" V="1"/>"#,
        r#"<Section N="LineGradient"><Row IX="0"><Cell N="GradientStopColor" V="1"/><Cell N="GradientStopColorTrans" V="0"/><Cell N="GradientStopPosition" V="0"/></Row></Section>"#,
        r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="1"/></Row></Section>"#
    );
    let links = r#"LineStyle="0" FillStyle="0" TextStyle="0""#;
    let more = format!(r#"<StyleSheet ID="3" NameU="Thin" {links}><Cell N="LineWeight" V="0.02"/></StyleSheet><StyleSheet ID="5" {links}/>"#);
    let on = |id: u32| rect(id, 3.0, 5.0).replace(links, &links.replace('0', if id == 1 { "3" } else { "5" }));
    let margins = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="PageLeftMargin" V="0.25" F="Inh"/>"#;
    let first = PageSpec::new(1, "Page-1").sheet(margins).shapes(&[on(1), on(2), pictured("EnhMetaFile")].concat()).attrs(r#" BackPage="9""#);
    let second = PageSpec::new(2, "Page-2").sheet("").shapes(&rect(1, 3.0, 5.0));
    let trip = Trip::of(&VsdxBuilder::new().styles(&root_style(root)).more_styles(&more).page(on_page(first)).page(second).with(part()).build());
    let warnings: Vec<&str> = trip.said["warnings"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings[0].starts_with("1 page of the drawing has no width or no height"), "{warnings:?}");
    assert!(warnings[1].starts_with("1 page of the drawing names a background page that the drawing does not have"), "{warnings:?}");
    assert!(warnings[2].starts_with("2 shapes of the drawing follow the style sheets of the drawing"), "{warnings:?}");
    assert_eq!(trip.classes(), Vec::<String>::new(), "{}", trip.said["checked"]);
    // What is told is all that differs.
    let mut wanted = trip.before.clone();
    let told = trip.after();
    for (at, page) in told.pages.iter().enumerate() {
        let was = std::sync::Arc::make_mut(wanted.pages.get_mut(at).unwrap());
        was.back_page = None;
        for name in ["PageWidth", "PageHeight"] {
            if let Some(cell) = page.sheet.cells.get(name) {
                std::sync::Arc::make_mut(&mut was.sheet).cells.insert(diacraft_doc::CellName::new(name), cell.clone());
            }
        }
    }
    assert_eq!(diacraft_engine::check::explain(&wanted, &told), Vec::<String>::new());
    assert_eq!(told.pages.get(0).unwrap().sheet.cells.get("PageLeftMargin"), trip.before.pages.get(0).unwrap().sheet.cells.get("PageLeftMargin"));
    trip.saves_again();
}
