use super::*;

const PNG: PictureType = PictureType { media: "image/png", ext: "png" };

fn arc(bytes: &[u8]) -> Arc<[u8]> {
    Arc::from(bytes)
}

/// The book holds the names the package has, in every spelling the reader resolves, and a link that is no path in the package counts as held; a path that names no entry is not held, and
/// is made a link out of the package.
#[test]
fn the_book_tells_a_link_that_names_an_entry_from_one_that_names_none() {
    let mut book = PictureBook::default();
    let mut work = WriteWork::default();
    for entry in ["Pictures/p1.svg", "Pictures/b c.png"] {
        book.reserve(entry, &mut work).unwrap();
    }
    for held in [
        "Pictures/p1.svg",
        "./Pictures/p1.svg",
        "%2E/Pictures/p1.svg",
        "Pictures/p%31.svg",
        "Pictures/b%20c.png",
        "pictures/P1.SVG",
        "../plan.svg",
        "https://example.org/a.svg",
        "#x",
        "ObjectReplacements/Object 1",
    ] {
        assert!(book.holds_name(held), "{held} is held");
    }
    for not_held in ["plan.svg", "Pictures/p2.svg", "./Pictures/gone.png", "Pictures/sub/p1.svg"] {
        assert!(!book.holds_name(not_held), "{not_held} names no entry");
        assert_eq!(out_of_the_package(not_held), Some(format!("../{}", not_held.strip_prefix("./").unwrap_or(not_held))));
    }
    for outside in ["../plan.svg", "https://example.org/a.svg", "#x", "", "/tmp/x.png", "ObjectReplacements/Object 1"] {
        assert_eq!(out_of_the_package(outside), None, "{outside:?} is no path in the package");
    }
}

#[test]
fn a_picture_is_told_by_its_first_bytes_and_by_nothing_else() {
    let t = |b: &[u8]| picture_type(b).map(|t| (t.media, t.ext));
    assert_eq!(t(&[0x89, b'P', b'N', b'G', 1]), Some(("image/png", "png")));
    assert_eq!(t(&[0xFF, 0xD8, 0]), Some(("image/jpeg", "jpg")));
    assert_eq!(t(b"GIF89a"), Some(("image/gif", "gif")));
    assert_eq!(t(b"BM\0\0"), Some(("image/bmp", "bmp")));
    let mut emf = vec![0u8; 40];
    emf.extend_from_slice(b" EMF");
    assert_eq!(t(&emf), Some(("image/emf", "emf")));
    assert_eq!(t(&[0xD7, 0xCD, 0xC6, 0x9A, 0, 0]), Some(("image/wmf", "wmf")));
    assert_eq!(t(br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#), Some(("image/svg+xml", "svg")));
    assert_eq!(t(b"RIFF\0\0\0\0WEBPVP8L"), Some(("image/webp", "webp")));
    // Near misses and other formats are none: too short, the wrong byte, the signature at another place, TIFF, a cut SVG, another XML.
    for none in [&b""[..], b"GIF", b"B", &[0xFF, 0xD7], &[0x89, b'P', b'N'], b"<svg xmlns=", b"II*\0\x08\0\0\0", b"<html/>"] {
        assert_eq!(t(none), None, "{none:?}");
    }
    let mut late = vec![0u8; 41];
    late.extend_from_slice(b" EMF");
    assert_eq!(t(&late), None, "the signature of a metafile is at bytes 40 to 43");
    assert_eq!(t(&emf[..43]), None, "four bytes of it, not three");
}

#[test]
fn the_same_bytes_are_one_entry_by_address_and_by_content_and_other_bytes_are_another() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let mut book = PictureBook { cursor: 1, parts_left: 10, bytes_left: 1 << 20, rows_left: 10, part_cap: 1 << 20, ..PictureBook::default() };
    let a = arc(b"\x89PNG one");
    let first = book.add(&a, PNG, &limits, &mut work).unwrap().to_owned();
    assert_eq!(first, "Pictures/image1.png");
    assert_eq!(book.add(&a, PNG, &limits, &mut work).unwrap(), first, "the same Arc");
    assert_eq!(book.add(&arc(b"\x89PNG one"), PNG, &limits, &mut work).unwrap(), first, "the same bytes in another Arc");
    assert_eq!(book.add(&arc(b"\x89PNG two"), PNG, &limits, &mut work).unwrap(), "Pictures/image2.png", "other bytes of the same length");
    assert_eq!(book.add(&arc(b"\x89PNG one!"), PNG, &limits, &mut work).unwrap(), "Pictures/image3.png", "other bytes of another length");
    assert_eq!(book.entries.len(), 3);
    // The room: the entries, the rows and the bytes are each taken once for an entry and not for a picture that is one already made.
    assert_eq!((book.parts_left, book.rows_left, book.bytes_left), (7, 7, (1 << 20) - 8 - 8 - 9));
}

/// A picture is compared with no more than [`BUCKET_MAX`] others of its length and hash, whatever its key's list holds, and a list the method adds to never grows past it.
#[test]
fn a_picture_is_compared_with_at_most_four_others_of_its_length_and_hash() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let mut book = PictureBook { cursor: 1, parts_left: 100, bytes_left: 1 << 20, rows_left: 100, part_cap: 1 << 20, ..PictureBook::default() };
    let len = 16;
    let picture = |n: u8| {
        let mut bytes = vec![0x89, b'P', b'N', b'G'];
        bytes.extend_from_slice(&[n, 1, 2, 3]);
        bytes.resize(len, 7);
        arc(&bytes)
    };
    for n in 0..50 {
        book.add(&picture(n), PNG, &limits, &mut work).unwrap();
    }
    assert!(book.by_content.values().all(|list| list.len() <= BUCKET_MAX), "no list the method added to holds more than {BUCKET_MAX}");
    let one = picture(200);
    let mut hasher = std::hash::DefaultHasher::new();
    hasher.write(&one);
    let key = (one.len(), hasher.finish());
    book.by_content.insert(key, (0..50).collect());
    let before = work.bytes_copied;
    book.add(&one, PNG, &limits, &mut work).unwrap();
    let charged = work.bytes_copied - before;
    assert!(charged <= 4 * len as u64, "at most four comparisons were charged, and {} were", charged / len as u64);
}

#[test]
fn a_name_that_the_package_the_manifest_or_a_part_holds_is_not_given_whatever_its_case() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let mut book = PictureBook { cursor: 1, parts_left: 10, bytes_left: 1 << 20, rows_left: 10, part_cap: 1 << 20, ..PictureBook::default() };
    book.taken.insert("pictures/image1.png".to_owned());
    book.reserve("./Pictures/IMAGE2.png", &mut work).unwrap();
    book.reserve("Pictures/image%33.png", &mut work).unwrap();
    let name = book.add(&arc(b"\x89PNG"), PNG, &limits, &mut work).unwrap().to_owned();
    assert_eq!(name, "Pictures/image4.png");
    // A name of another extension is another name: the cursor runs on, and each number is tried once.
    let jpeg = PictureType { media: "image/jpeg", ext: "jpg" };
    assert_eq!(book.add(&arc(&[0xFF, 0xD8, 1]), jpeg, &limits, &mut work).unwrap(), "Pictures/image5.jpg");
}

#[test]
fn each_cap_refuses_past_it_and_not_at_it() {
    let limits = Limits::default();
    let book = |parts: usize, bytes: u64, rows: usize, part: u64| PictureBook {
        cursor: 1,
        parts_left: parts,
        bytes_left: bytes,
        rows_left: rows,
        part_cap: part,
        ..PictureBook::default()
    };
    let png = |n: usize| {
        let mut v = vec![0x89, b'P', b'N', b'G'];
        v.resize(n, 9);
        arc(&v)
    };
    let words = |r: Result<&str, WriteError>| match r {
        Err(WriteError::Limit { what, .. }) => what,
        Ok(_) => "no refusal",
        Err(_) => "another error",
    };
    // One picture of exactly the cap for a part is written; one byte more is not.
    assert!(book(1, 100, 1, 10).add(&png(10), PNG, &limits, &mut WriteWork::default()).is_ok());
    assert!(words(book(1, 100, 1, 10).add(&png(11), PNG, &limits, &mut WriteWork::default())).contains("one picture"));
    // The bytes over the package: exactly what is left is written, one more is not.
    assert!(book(1, 10, 1, 100).add(&png(10), PNG, &limits, &mut WriteWork::default()).is_ok());
    assert!(words(book(1, 9, 1, 100).add(&png(10), PNG, &limits, &mut WriteWork::default())).contains("in a package"));
    // The entries and the rows: the last of each is written, none left is refused.
    assert!(book(1, 100, 1, 100).add(&png(5), PNG, &limits, &mut WriteWork::default()).is_ok());
    assert!(words(book(0, 100, 1, 100).add(&png(5), PNG, &limits, &mut WriteWork::default())).contains("entries"));
    assert!(words(book(1, 100, 0, 100).add(&png(5), PNG, &limits, &mut WriteWork::default())).contains("rows of a manifest"));
    // The memory of the save: twice the picture is held, exactly the room is enough and one byte less is not.
    let mut work = WriteWork { memory_room: 20, memory_cap: 20, ..WriteWork::default() };
    assert!(book(1, 100, 1, 100).add(&png(10), PNG, &limits, &mut work).is_ok());
    assert_eq!(work.memory_room, 0);
    let mut work = WriteWork { memory_room: 19, memory_cap: 19, ..WriteWork::default() };
    assert!(words(book(1, 100, 1, 100).add(&png(10), PNG, &limits, &mut work)).contains("memory"));
}

/// A minimal package of a drawing: `mimetype`, the entries given, and a manifest with the root row and `rows`.
fn package_of(entries: &[(&str, Vec<u8>)], rows: &[(&str, &str)]) -> Vec<u8> {
    use diacraft_container::zip::ArchiveWriter;
    let media = "application/vnd.oasis.opendocument.graphics";
    let mut w = ArchiveWriter::new();
    w.add("mimetype", media.as_bytes(), Method::Stored).unwrap();
    for (name, data) in entries {
        if name.ends_with('/') {
            w.add_directory(name).unwrap();
        } else {
            w.add(name, data, Method::Deflated).unwrap();
        }
    }
    let mut manifest = format!(
        "<?xml version=\"1.0\"?>\n<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\">\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{media}\"/>\n"
    );
    for (path, kind) in rows {
        manifest.push_str(&format!(" <manifest:file-entry manifest:full-path=\"{path}\" manifest:media-type=\"{kind}\"/>\n"));
    }
    manifest.push_str("</manifest:manifest>\n");
    w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

fn new_picture(name: &str, bytes: &[u8], media: &'static str) -> NewPicture {
    NewPicture { name: name.to_owned(), bytes: arc(bytes), media }
}

/// The names are tried once each over the save: the cursor only moves on, so the looks in the set are the names the package holds that are in the way, once, and one for each
/// picture made. A search from the first number for each picture would be quadratic (the count would be the product).
#[test]
fn the_names_tried_over_a_save_are_the_ones_in_the_way_once_and_one_for_each_picture() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let mut book = PictureBook { cursor: 1, parts_left: 10_000, bytes_left: 1 << 30, rows_left: 10_000, part_cap: 1 << 20, ..PictureBook::default() };
    let held = 500u64;
    for n in 1..=held {
        book.taken.insert(format!("pictures/image{n}.png"));
    }
    let made = 300u64;
    for k in 0..made {
        let mut bytes = vec![0x89, b'P', b'N', b'G'];
        bytes.extend_from_slice(&k.to_le_bytes());
        let name = book.add(&arc(&bytes), PNG, &limits, &mut work).unwrap().to_owned();
        assert_eq!(name, format!("Pictures/image{}.png", held + k + 1));
    }
    assert_eq!(work.manifest_probes, held + made, "each name in the way once and each name given once");
}

/// The entries of the pictures go into the changes first, with the model's own bytes shared (no copy), and their rows are given in the same order with the media type.
#[test]
fn the_pictures_are_put_into_the_changes_in_order_with_their_bytes_shared_and_their_rows() {
    let (a, b) = (new_picture("Pictures/image1.png", b"\x89PNG a", "image/png"), new_picture("Pictures/image2.jpg", b"\xFF\xD8 b", "image/jpeg"));
    let mut changes = Changes::default();
    let rows = put_in(&[a.clone(), b.clone()], &mut changes);
    assert_eq!(rows, [("Pictures/image1.png".to_owned(), "image/png".to_owned()), ("Pictures/image2.jpg".to_owned(), "image/jpeg".to_owned())]);
    let names: Vec<&str> = changes.pictures.iter().map(|(n, ..)| n.as_str()).collect();
    assert_eq!(names, ["Pictures/image1.png", "Pictures/image2.jpg"]);
    assert!(changes.pictures.iter().zip([&a, &b]).all(|((_, bytes, method), p)| Arc::ptr_eq(bytes, &p.bytes) && *method == Method::Deflated));
    assert!(changes.add.is_empty() && put_in(&[], &mut Changes::default()).is_empty());
}

/// The check of the package made: each new picture has an entry of its name and size and a row that says what it is; one that lacks any is the save's fault, in words. No
/// picture, nothing is opened.
#[test]
fn the_check_of_the_package_made_wants_each_entry_with_its_size_and_a_row_that_says_what_it_is() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let pic = b"\x89PNG data".to_vec();
    let wanted = [new_picture("Pictures/image1.png", &pic, "image/png")];
    let good = package_of(&[("Pictures/image1.png", pic.clone())], &[("Pictures/image1.png", "image/png")]);
    assert!(check_made(&good, &wanted, &limits, &mut work).is_ok());
    assert!(check_made(b"not a package", &[], &limits, &mut work).is_ok(), "no pictures: nothing is opened");
    let why = |bytes: &[u8]| match check_made(bytes, &wanted, &limits, &mut WriteWork::default()) {
        Err(WriteError::SelfCheck(why)) => why,
        other => panic!("not a fault of the save: {other:?}"),
    };
    assert!(why(&package_of(&[], &[("Pictures/image1.png", "image/png")])).contains("not in the package"));
    assert!(
        why(&package_of(&[("Pictures/image1.png", b"\x89PNG".to_vec())], &[("Pictures/image1.png", "image/png")]))
            .contains("another number of bytes")
    );
    assert!(why(&package_of(&[("Pictures/image1.png", pic.clone())], &[])).contains("no manifest row"));
    assert!(why(&package_of(&[("Pictures/image1.png", pic.clone())], &[("Pictures/image1.png", "image/jpeg")])).contains("no manifest row"));
    // A folder of that name is no entry of the picture's.
    assert!(why(&package_of(&[("Pictures/image1.png/", Vec::new())], &[("Pictures/image1.png", "image/png")])).contains("not in the package"));
    // A package that does not open is a fault of the save, and the ratio is the picture's own, in words.
    assert!(matches!(check_made(b"not a package", &wanted, &limits, &mut work), Err(WriteError::SelfCheck(_))));
    let mut zeros = vec![0x89, b'P', b'N', b'G'];
    zeros.resize(3_000_000, 0);
    let squeezed = package_of(&[("Pictures/image1.png", zeros.clone())], &[("Pictures/image1.png", "image/png")]);
    let wanted = [new_picture("Pictures/image1.png", &zeros, "image/png")];
    assert!(matches!(check_made(&squeezed, &wanted, &limits, &mut work), Err(WriteError::Unsupported(w)) if w == WORDS_RATIO));
}

/// The names a part already names are reserved as the reader resolves them: with a leading `./` taken off and percent-decoded, in any case.
#[test]
fn an_href_is_reserved_in_both_spellings_the_reader_tries_and_each_new_name_costs_the_saves_memory() {
    let mut book = PictureBook::default();
    let mut work = WriteWork { memory_room: 10_000, memory_cap: 10_000, ..WriteWork::default() };
    for href in [
        "./Pictures/A.png",
        "Pictures/b%20c.png",
        "Pictures/plain.png",
        "%2E/Pictures/Dot.png",
        ".%2FPictures/Slash.png",
        "./Pictures/x%2Ey.png",
        "Pictures/plain.png",
    ] {
        book.reserve(href, &mut work).unwrap();
    }
    let mut held: Vec<&str> = book.taken.iter().map(String::as_str).collect();
    held.sort_unstable();
    assert_eq!(
        held,
        [
            "%2e/pictures/dot.png",
            ".%2fpictures/slash.png",
            "pictures/a.png",
            "pictures/b c.png",
            "pictures/b%20c.png",
            "pictures/dot.png",
            "pictures/plain.png",
            "pictures/slash.png",
            "pictures/x%2ey.png",
            "pictures/x.y.png",
        ],
        "the href decoded and then stripped of ./, and as written with ./ stripped, in lower case; a name held is held once"
    );
    let cost: u64 = held.iter().map(|n| n.len() as u64 + NAME_BYTES).sum();
    assert_eq!(work.memory_room, 10_000 - cost, "each name held costs its bytes and the table's slot, once");
    // Past the room: a limit, and nothing taken.
    let mut tight = WriteWork { memory_room: NAME_BYTES + 3, memory_cap: 99, ..WriteWork::default() };
    let mut other = PictureBook::default();
    assert!(matches!(other.reserve("a.png", &mut tight), Err(WriteError::Limit { max: 99, .. })));
    assert!(other.taken.is_empty(), "{:?}", other.taken);
}

/// A copy of a picture costs the hash of its bytes in the scan (each picture does) and the comparison in the copies it saves; the first picture, and the same `Arc` again, cost
/// no comparison. Each edge is one byte wide.
#[test]
fn a_copy_costs_a_hash_in_the_scan_and_a_comparison_in_the_copies_it_saves() {
    let limits = Limits { max_write_bytes: 200, ..Limits::default() };
    let mut book = PictureBook { cursor: 1, parts_left: 10, bytes_left: 1 << 20, rows_left: 10, part_cap: 1 << 20, ..PictureBook::default() };
    let mut bytes = vec![0x89, b'P', b'N', b'G'];
    bytes.resize(100, 7);
    let (first, copy) = (arc(&bytes), arc(&bytes));
    let mut work = WriteWork::default();
    book.add(&first, PNG, &limits, &mut work).unwrap();
    assert_eq!((work.scan_bytes, work.bytes_copied), (100, 0), "a picture of its own: a hash");
    book.add(&first, PNG, &limits, &mut work).unwrap();
    assert_eq!((work.scan_bytes, work.bytes_copied), (100, 0), "the same Arc: nothing");
    book.add(&copy, PNG, &limits, &mut work).unwrap();
    assert_eq!((work.scan_bytes, work.bytes_copied), (200, 100), "a copy: a hash, and the comparison against the copy it saves");
    // The comparison's edge: 100 bytes of copies already, and it is exactly the ceiling of 200; one more byte of copies is a limit in its own words.
    let words = |copied: u64| {
        let mut book = PictureBook { cursor: 1, parts_left: 10, bytes_left: 1 << 20, rows_left: 10, part_cap: 1 << 20, ..PictureBook::default() };
        let mut work = WriteWork::default();
        book.add(&arc(&bytes), PNG, &limits, &mut work).unwrap();
        work.scan_bytes = 0;
        work.bytes_copied = copied;
        match book.add(&arc(&bytes), PNG, &limits, &mut work) {
            Err(WriteError::Limit { what, max: 200 }) => Some(what),
            Err(other) => panic!("{other:?}"),
            Ok(_) => None,
        }
    };
    assert_eq!(words(100), None, "at the ceiling");
    assert!(words(101).is_some_and(|w| w.contains("compared")), "one past it");
    // The hash's edge is the scan's: a ceiling of 99 refuses a picture of 100 bytes in the words of the hash.
    let low = Limits { max_write_bytes: 99, ..Limits::default() };
    let mut work = WriteWork::default();
    let mut big = vec![0x89, b'P', b'N', b'G'];
    big.resize(100, 9);
    assert!(matches!(book.add(&arc(&big), PNG, &low, &mut work), Err(WriteError::Limit { what, .. }) if what.contains("looked at")));
}

/// The package made is refused as the cap it passed says: the ratio is the picture's own fault, the entries, the bytes and the rows of the manifest are limits, and any other
/// refusal is a fault of the save.
#[test]
fn what_the_package_made_refused_as_is_said_in_the_words_of_its_cause() {
    use crate::{LimitKind, OdgError};
    let limits = Limits { max_manifest_entries: 7, ..Limits::default() };
    let why = |e: OdgError| made_error(&e, &limits);
    assert!(matches!(why(OdgError::Limit { kind: LimitKind::ManifestEntries, max: 7 }), WriteError::Limit { what: "rows of a manifest", max: 7 }));
    let class = |e: OdgError| why(e).class();
    assert_eq!(class(OdgError::Limit { kind: LimitKind::ManifestEntries, max: 7 }), "write_limit");
    assert_eq!(class(OdgError::EncryptedPackage), "write_self_check", "any other refusal is the save's own fault");
}

/// A picture link is broken when it is a path in the package that names no entry, in every spelling the reader resolves; a link that is not a path in the package is not (the
/// forms LibreOffice opens), nor one at `ObjectReplacements/`.
#[test]
fn a_picture_link_is_broken_when_it_is_a_path_in_the_package_that_names_no_entry() {
    let index: std::collections::HashMap<String, usize> =
        [("Pictures/a.png", 0), ("Pictures/", 1), ("Pictures/b c.png", 2)].into_iter().map(|(n, i)| (n.to_owned(), i)).collect();
    for held in [
        "Pictures/a.png",
        "./Pictures/a.png",
        "%2E/Pictures/a.png",
        ".%2FPictures/a.png",
        "Pictures/%61.png",
        "Pictures/b%20c.png",
        "Pictures/",
        "./Pictures/b c.png",
    ] {
        assert!(!is_broken_link(held, &index), "{held} names an entry");
    }
    for broken in [
        "Pictures/gone.png",
        "./Pictures/gone.png",
        "%2E/Pictures/gone.png",
        "gone.png",
        "./Object 1",
        "Pictures/sub/a.png",
        "pictures/a.png",
        "Pictures/a.PNG",
        "Pictures/a.png/",
    ] {
        assert!(is_broken_link(broken, &index), "{broken} names no entry");
    }
    for outside in [
        "",
        "http://example.org/x.png",
        "https://example.org/Pictures/a.png",
        "file:///tmp/x.png",
        "mailto:someone@example.org",
        "C:/x.png",
        "/tmp/x.png",
        "#Page 2",
        "../x.png",
        "..",
        "./../x.png",
        "Pictures/../x.png",
        "ObjectReplacements/Object 1",
        "./ObjectReplacements/Object 1",
        "%2E/ObjectReplacements/Object%201",
    ] {
        assert!(!is_broken_link(outside, &index), "{outside} is no path of the package's");
    }
    // What only looks like a scheme is a path: a colon after a slash is a file name's.
    assert!(is_broken_link("Pictures/a:b.png", &index));
    assert!(is_broken_link("1x:y.png", &index), "a scheme begins with a letter");
}

/// The index of the entries costs the bytes of each name and a slot for it, and none for no entry.
#[test]
fn the_index_of_the_entries_costs_each_name_and_its_slot() {
    assert_eq!(index_cost(std::iter::empty()), 0);
    assert_eq!(index_cost(["a", "bb"].into_iter()), 1 + NAME_BYTES + 2 + NAME_BYTES);
    assert_eq!(index_cost(["Pictures/image1.png"].into_iter()), 19 + NAME_BYTES);
}
