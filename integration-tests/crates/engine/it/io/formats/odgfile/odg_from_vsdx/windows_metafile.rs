//! A picture that is a Windows metafile: a VSDX file often holds one in a part named `.emf`. It is a picture of the `.odg`, told by its bytes.

use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder};

use super::{Trip, page, root_style};

/// A Windows metafile in memory of 1000 by 1000 units that holds one rectangle.
fn wmf() -> Vec<u8> {
    let record = |function: u16, args: &[i16]| -> Vec<u8> {
        let words = u32::try_from(args.len()).unwrap() + 3;
        let args = args.iter().flat_map(|arg| arg.to_le_bytes());
        words.to_le_bytes().into_iter().chain(function.to_le_bytes()).chain(args).collect()
    };
    let body = [record(0x020B, &[0, 0]), record(0x020C, &[1000, 1000]), record(0x041B, &[900, 900, 100, 100]), record(0, &[])].concat();
    let words = u32::try_from(9 + body.len() / 2).unwrap();
    let head = [1u16, 9, 0x300].iter().flat_map(|v| v.to_le_bytes()).chain(words.to_le_bytes()).chain([0, 0, 7, 0, 0, 0, 0, 0]);
    head.chain(body).collect()
}

/// A picture shape whose data is the relationship `rId1`, and the page it is on.
pub(super) fn pictured(kind: &str) -> String {
    format!(
        concat!(
            r#"<Shape ID="7" Type="Foreign" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="PinX" V="5"/><Cell N="PinY" V="8"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/>"#,
            r#"<Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="1"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="2"/>"#,
            r#"<ForeignData ForeignType="{}"><Rel r:id="rId1"/></ForeignData></Shape>"#
        ),
        kind
    )
}

/// `spec` with the relationship of [`pictured`] to the part `image1.emf`.
pub(super) fn on_page(spec: PageSpec) -> PageSpec {
    spec.rel("rId1", &format!("{OD}image"), "../media/image1.emf")
}

/// The part `image1.emf`, whose bytes are a Windows metafile's.
pub(super) fn part() -> Pkg {
    Pkg::new().default_type("emf", "image/x-emf").part_without_override(&format!("{DIR}/media/image1.emf"), wmf())
}

/// The media type of the manifest row that names `entry`.
fn typed(bytes: &[u8], entry: &str) -> String {
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let manifest = String::from_utf8(package.part("META-INF/manifest.xml").unwrap().to_vec()).unwrap();
    let row = manifest.split('<').find(|row| row.contains(entry)).unwrap_or_else(|| panic!("{entry} is not in {manifest}"));
    row.split("media-type=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap().to_owned()
}

/// Under both words a file has for it: the picture is an entry named and typed by its bytes, and the shape read back has the bytes and its `ForeignType`.
#[test]
fn a_windows_metafile_in_a_part_named_emf_is_saved_and_read_back() {
    for kind in ["EnhMetaFile", "MetaFile"] {
        let trip = Trip::of(&VsdxBuilder::new().styles(&root_style("")).page(on_page(page("", &pictured(kind)))).with(part()).build());
        trip.same();
        let after = trip.after();
        let foreign = after.pages.get(0).unwrap().shapes.get(0).unwrap().foreign.clone().unwrap();
        assert_eq!((foreign.attr("ForeignType"), &foreign.picture.as_ref().unwrap().bytes[..]), (Some(kind), &wmf()[..]));
        assert_eq!(typed(&trip.bytes(), "Pictures/image1.wmf"), "image/wmf", "{kind}");
    }
}
