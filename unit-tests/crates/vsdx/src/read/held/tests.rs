use super::*;
use diacraft_opc::{Limits as OpcLimits, PackageWriter};

const TYPES: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"bin\" ContentType=\"application/octet-stream\"/></Types>";

fn package() -> Package {
    let mut writer = PackageWriter::new(TYPES.as_bytes()).unwrap();
    writer.add("/page.xml", &[b'p'; 400]).unwrap();
    writer.add("/other.xml", &[b'o'; 300]).unwrap();
    writer.add("/held.bin", &[7u8; 50]).unwrap();
    writer.add("/held2.bin", &[8u8; 60]).unwrap();
    let bytes = writer.finish().unwrap();
    Package::read(&bytes, &OpcLimits::default()).unwrap()
}

fn pending(name: &str, len: usize) -> PendingPart {
    PendingPart { name: Arc::from(name), media_type: Arc::from("application/octet-stream"), role: PartRole::Other, rels: Arc::new(Vec::new()), len }
}

#[test]
fn the_move_lets_go_of_every_part_it_does_not_keep_and_gives_the_held_ones_to_the_model() {
    let mut pkg = package();
    assert_eq!(pkg.part("/page.xml").map(<[u8]>::len), Some(400));
    let mut doc = Document::new_blank();
    let mut report = ReadReport::default();
    move_parts(&mut pkg, vec![pending("/held.bin", 50), pending("/held2.bin", 60)], &mut doc, &mut report);
    // What the model does not hold is let go before the copies are made (the package keeps the names, with no bytes).
    assert_eq!(pkg.part("/page.xml").map(<[u8]>::len), Some(0), "a part nothing keeps is freed");
    assert_eq!(pkg.part("/other.xml").map(<[u8]>::len), Some(0));
    // What it holds moved: the bytes are the model's, and the package has none of them.
    let held: Vec<(&str, &[u8])> = doc.parts.iter().map(|p| (&*p.name, &*p.bytes)).collect();
    assert_eq!(held, [("/held.bin", &[7u8; 50][..]), ("/held2.bin", &[8u8; 60][..])]);
    assert_eq!(pkg.part("/held.bin").map(<[u8]>::len), Some(0));
    // The figure of the model's own memory gains what moved, and a read that held nothing moves nothing.
    assert!(report.stats.memory_bytes >= 110, "{}", report.stats.memory_bytes);
    let mut again = package();
    let mut none = Document::new_blank();
    move_parts(&mut again, Vec::new(), &mut none, &mut ReadReport::default());
    assert_eq!(again.part("/page.xml").map(<[u8]>::len), Some(400), "nothing is let go when nothing is held");
    assert!(none.parts.is_empty());
}
