use diacraft_testkit::package::{MasterSpec, OD, PageSpec, Pkg, VsdxBuilder};

use super::support::{SIZE, VIS, png, through};
use crate::read_ok;
use crate::write::model::model_writer::package;

/// An instance of the master that says nothing of the picture itself.
const INSTANCE: &str = r#"<Shape ID="1" Type="Foreign" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="2"/></Shape>"#;

/// A shape of `Type` `Foreign` that shows the picture its `Rel` `rel_id` names.
fn picture_shape(id: u32, pin_x: u32, rel_id: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Foreign"><Cell N="PinX" V="{pin_x}"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="{rel_id}"/></ForeignData></Shape>"#
    )
}

/// A master whose one shape shows a picture, and the page `page` that holds an instance of it; `own` gives the file a second picture, for the page.
fn file(page: PageSpec, own: bool) -> Vec<u8> {
    let mut parts = Pkg::new().default_type("png", "image/png").part_without_override("/visio/media/image1.png", png(40)); // brand-ok: a part name the format defines
    if own {
        parts = parts.part_without_override("/visio/media/image2.png", png(200)); // brand-ok: a part name the format defines
    }
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Picture").shapes(&picture_shape(5, 1, "rId1")).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .page(page)
        .with(parts)
        .build()
}

/// Each shape of a page of `bytes` whose `ForeignData` has a `Rel`: its `ID`, and the bytes of the part the `Rel` leads to from the page, when the row is one to a picture.
fn led_to(bytes: &[u8]) -> Vec<(u32, Option<Vec<u8>>)> {
    let (doc, _) = read_ok(bytes);
    let pkg = package(bytes);
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        let rows = pkg.rels(page.part_name.as_deref().unwrap()).unwrap().items;
        for (shape, _) in page.shapes.walk() {
            let Some(id) = shape.foreign.as_ref().and_then(|f| f.rel_id.as_deref()) else { continue };
            let row = rows.iter().find(|r| r.id == id && r.ty.ends_with("/image"));
            let picture = row.and_then(|r| r.target.as_deref()).and_then(|name| pkg.part(name)).map(<[u8]>::to_vec);
            out.push((shape.id, picture));
        }
    }
    out
}

#[test]
fn a_picture_that_a_shape_takes_from_its_master_is_led_to_from_the_page_after_an_odg_file() {
    let page = PageSpec::new(1, "Page-1").sheet(SIZE).shapes(INSTANCE).rel("rId1", &format!("{VIS}master"), "../masters/master1.xml");
    let written = through(&file(page, false), &["odg"], "back.vsdx");
    assert_eq!(led_to(&written), [(1, Some(png(40)))]);
}

#[test]
fn a_picture_taken_from_a_master_does_not_lead_to_another_picture_of_the_page_after_an_odg_file() {
    let shapes = format!("{INSTANCE}{}", picture_shape(2, 6, "rId1"));
    let page = PageSpec::new(1, "Page-1").sheet(SIZE).shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image2.png").rel(
        "rId2",
        &format!("{VIS}master"),
        "../masters/master1.xml",
    );
    let written = through(&file(page, true), &["odg"], "back.vsdx");
    assert_eq!(led_to(&written), [(1, Some(png(40))), (2, Some(png(200)))]);
}
