//! A `.vsdx` with embedded objects, the chain of saves through the engine's sessions, and what the file written holds.

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use diacraft_doc::{Document, ShapeList};
use diacraft_opc::name::{fold, resolve};
use diacraft_testkit::fixtures::blank_session;
use diacraft_testkit::package::{MasterSpec, PageSpec, Pkg, VsdxBuilder};

use crate::read_ok;

const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
pub const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines
const CT_OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";
/// The size of a page of the files made here: an `.odg` is saved only from a first page that has one.
pub const SIZE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// The attributes of the object shape's `ForeignData`, as the files of the corpus hold them.
const ATTRS: &str = r#"ForeignType="Object" ObjectType="33280" ShowAsIcon="0" ObjectWidth="2" ObjectHeight="1""#;

/// An object a shape of the file shows: the page or master, the shape's `ID`, the attributes of its `ForeignData`, and the bytes and content type of the part its `Rel` leads to.
#[derive(Debug, PartialEq)]
pub struct Shown {
    pub place: String,
    pub shape: u32,
    pub attrs: Vec<(String, String)>,
    pub bytes: Vec<u8>,
    pub content_type: String,
}

/// A folder of its own, gone when the test ends.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new() -> Dir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("diacraft-vsdx-embed-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// A compound file as far as R9 asks: 1,536 bytes, the header and a root entry.
pub fn compound() -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    bytes[1024 + 0x42] = 5;
    bytes
}

/// A PNG of 2 by 2 pixels of the grey `shade`.
pub fn png(shade: u8) -> Vec<u8> {
    let chunk = |out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        crc.update(data);
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        out.extend_from_slice(&crc.finalize().to_be_bytes());
    };
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    chunk(&mut out, b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 0, 0, 0, 0]);
    let mut rows = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    rows.write_all(&[0, shade, shade, 0, shade, shade]).unwrap();
    chunk(&mut out, b"IDAT", &rows.finish().unwrap());
    chunk(&mut out, b"IEND", &[]);
    out
}

/// A shape of `Type` `Foreign` whose `Rel` names the row `rel_id`, with the cells a file holds for one.
pub fn object_shape(id: u32, pin_x: u32, rel_id: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Foreign"><Cell N="PinX" V="{pin_x}"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/><ForeignData {ATTRS}><Rel r:id="{rel_id}"/></ForeignData></Shape>"#
    )
}

/// The object part, the picture `picture` that stands in for it, and the relationship between them.
fn object_parts(extension: &str, content_type: &str, picture: Vec<u8>) -> Pkg {
    Pkg::new()
        .default_type(extension, content_type)
        .part("/visio/embeddings/oleObject1.bin", CT_OLE, compound()) // brand-ok: a part name the format defines
        .part_without_override(&format!("/visio/media/image1.{extension}"), picture) // brand-ok: a part name the format defines
        .rel("/visio/embeddings/oleObject1.bin", "rId1", &format!("{OD}image"), &format!("../media/image1.{extension}")) // brand-ok: a part name the format defines
}

/// A page whose shapes are `shapes`, each `Rel` naming the row `rId1` to the object.
pub fn page_file(shapes: &str) -> Vec<u8> {
    page_file_shown_by(shapes, "png", "image/png", png(40))
}

/// [`page_file`] with the picture `picture`, of the type that `extension` and `content_type` name, standing in for the object.
pub fn page_file_shown_by(shapes: &str, extension: &str, content_type: &str, picture: Vec<u8>) -> Vec<u8> {
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").sheet(SIZE).shapes(shapes).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin"))
        .with(object_parts(extension, content_type, picture))
        .build()
}

/// A master `Obj` that holds one object shape, and a page whose shapes are `page_shapes`. A page with shapes has the row `rId1` to the master and the row `rId2` to the master's object, for an
/// instance that names it.
pub fn master_file(page_shapes: &str) -> Vec<u8> {
    let mut page = PageSpec::new(1, "Page-1").sheet(SIZE).shapes(page_shapes);
    if !page_shapes.is_empty() {
        page = page.rel("rId1", &format!("{VIS}master"), "../masters/master1.xml").rel(
            "rId2",
            &format!("{OD}oleObject"),
            "../embeddings/oleObject1.bin",
        );
    }
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Obj").shapes(&object_shape(5, 1, "rId1")).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin"))
        .page(page)
        .with(object_parts("png", "image/png", png(40)))
        .build()
}

/// The drawing `start` (a `.vsdx` file) is when it has been saved as `.odg` and opened again.
pub fn from_odg(start: &[u8]) -> Document {
    let dir = Dir::new();
    std::fs::write(dir.path("start.vsdx"), start).unwrap();
    let mut session = blank_session();
    session.execute("file.open", &at(&dir.path("start.vsdx")).parse().unwrap()).unwrap();
    session.execute("file.save_as", &at(&dir.path("through.odg")).parse().unwrap()).unwrap();
    session = blank_session();
    session.execute("file.open", &at(&dir.path("through.odg")).parse().unwrap()).unwrap();
    session.document().unwrap().clone()
}

/// The parameters of a command that names a file.
fn at(path: &std::path::Path) -> String {
    format!(r#"{{"path":"{}"}}"#, path.display())
}

/// Saves the `.vsdx` file `start` through each name of `via` in turn, each opened again in a session of its own, then as `end`. → the bytes of `end`, after an unedited Save that
/// must leave them as they are.
pub fn through(start: &[u8], via: &[&str], end: &str) -> Vec<u8> {
    let dir = Dir::new();
    std::fs::write(dir.path("start.vsdx"), start).unwrap();
    let mut name = "start.vsdx".to_owned();
    let mut session = blank_session();
    session.execute("file.open", &at(&dir.path(&name)).parse().unwrap()).unwrap();
    for (step, next) in via.iter().enumerate() {
        name = format!("step-{step}.{next}");
        session.execute("file.save_as", &at(&dir.path(&name)).parse().unwrap()).unwrap();
        session = blank_session();
        session.execute("file.open", &at(&dir.path(&name)).parse().unwrap()).unwrap();
    }
    let end = dir.path(end);
    session.execute("file.save_as", &at(&end).parse().unwrap()).unwrap();
    let written = std::fs::read(&end).unwrap();
    session.execute("file.save", &"{}".parse().unwrap()).unwrap();
    assert!(std::fs::read(&end).unwrap() == written, "an unedited Save wrote other bytes");
    written
}

fn shown_in(doc: &Document, place: &str, part: Option<&str>, shapes: &ShapeList, out: &mut Vec<Shown>) {
    for (shape, _) in shapes.walk() {
        let Some(foreign) = shape.foreign.as_ref().filter(|f| f.attr("ForeignType") == Some("Object")) else { continue };
        let target = part.zip(foreign.rel_id.as_deref()).and_then(|(part, id)| {
            let held = doc.vsdx.as_ref()?;
            let rel = held.rels.iter().find(|r| fold(&r.source) == fold(part) && r.id.eq_ignore_ascii_case(id) && r.kind.ends_with("/oleObject"))?;
            resolve(&rel.source, &rel.target)
        });
        let found = target.and_then(|name| doc.parts.iter().find(|p| fold(&p.name) == fold(&name)));
        let mut attrs: Vec<(String, String)> = foreign.attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        attrs.sort();
        out.push(Shown {
            place: place.to_owned(),
            shape: shape.id,
            attrs,
            bytes: found.map(|p| p.bytes.to_vec()).unwrap_or_default(),
            content_type: found.map(|p| p.media_type.to_string()).unwrap_or_default(),
        });
    }
}

/// The objects every shape of the file `bytes` shows, pages first and then masters.
pub fn shown(bytes: &[u8]) -> Vec<Shown> {
    let (doc, _) = read_ok(bytes);
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        shown_in(&doc, &page.name, page.part_name.as_deref(), &page.shapes, &mut out);
    }
    for master in doc.masters.iter() {
        shown_in(&doc, master.name.as_deref().unwrap_or_default(), master.part_name.as_deref(), &master.shapes, &mut out);
    }
    out
}

/// What [`shown`] gives for a shape that shows the object with the attributes of [`object_shape`].
pub fn whole(place: &str, shape: u32) -> Shown {
    let mut attrs: Vec<(String, String)> =
        [("ForeignType", "Object"), ("ObjectType", "33280"), ("ShowAsIcon", "0"), ("ObjectWidth", "2"), ("ObjectHeight", "1")]
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
    attrs.sort();
    Shown { place: place.to_owned(), shape, attrs, bytes: compound(), content_type: CT_OLE.to_owned() }
}
