//! The portable half of the system clipboard: the item a copy puts there, the browser's web custom format map, and the read of what is there,
//! driven against a clipboard of the tests' own. No test reaches a real clipboard.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, Capabilities, ClipboardError, Format, Item, Persistence, Written};
use diacraft_ui_egui::system_clipboard::{
    MAX_MAP_BYTES, MAX_WEB_COPY, OfferRead, Platform, ShapesOffer, Want, copy_item, read_offer, shapes_format, web_data_format, web_map,
    web_map_find, web_map_format,
};

const SHAPES: &str = "application/x-diacraft-shapes";

/// A clipboard of the tests': what it holds by the names the formats go under, whether it is this program's, and the formats asked for.
#[derive(Default)]
struct Holding {
    held: BTreeMap<String, Vec<u8>>,
    owned: bool,
    asked: Vec<String>,
    refuse: Option<ClipboardError>,
}

impl Backend for Holding {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "holding", late_render: false, persistence: Persistence::WhileRunning }
    }

    fn write(&mut self, _item: Item, _deadline: Instant) -> Result<Written, ClipboardError> {
        Err(ClipboardError::Closed)
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        match &self.refuse {
            Some(why) => Err(why.clone()),
            None => Ok(self.held.keys().cloned().collect()),
        }
    }

    fn read(&mut self, format: &Format, cap: usize, _deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let name = key(format);
        self.asked.push(name.clone());
        match self.held.get(&name) {
            Some(bytes) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.cloned()),
        }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        match &self.refuse {
            Some(why) => Err(why.clone()),
            None => Ok(self.owned),
        }
    }
}

fn names(format: &Format) -> (String, String, String) {
    let Format::Custom(custom) = format else { panic!("{format:?}") };
    (custom.windows().to_owned(), custom.mac().to_owned(), custom.mime().to_owned())
}

#[test]
fn the_formats_have_the_names_the_systems_give_them() {
    assert_eq!(names(&shapes_format().unwrap()), ("DiaCraft Shapes".into(), "app.diacraft.shapes".into(), SHAPES.into()));
    assert_eq!(
        names(&web_map_format().unwrap()),
        ("Web Custom Format Map".into(), "org.w3.web-custom-format.map".into(), "application/web;type=\"custom/formatmap\"".into())
    );
    assert_eq!(
        names(&web_data_format(0).unwrap()),
        ("Web Custom Format0".into(), "org.w3.web-custom-format.type-0".into(), "application/web;type=\"custom/format0\"".into())
    );
    assert!(web_data_format(99).is_some() && web_data_format(100).is_none());
}

/// A copy offers the shapes first, then the browser's custom format of them with its map; a copy that holds shapes offers no plain text.
#[test]
fn a_copy_offers_the_shapes_and_the_web_map_and_no_plain_text() {
    for (platform, name) in [
        (Platform::Windows, "Web Custom Format0"),
        (Platform::Mac, "org.w3.web-custom-format.type-0"),
        (Platform::Unix, "application/web;type=\"custom/format0\""),
    ] {
        // The bytes of a copy are the shapes format's: the web page's copy is the fragment without the path of its drawing, which a marker never has.
        let fragment = diacraft_engine::native_fragment::marker(7);
        let (mut item, notes) = copy_item(Some(&fragment), "Alpha\nÜnïcødé ✓", None, platform);
        assert!(notes.is_empty(), "{notes:?}");
        let formats = item.formats();
        assert_eq!(formats, [shapes_format().unwrap(), web_map_format().unwrap(), web_data_format(0).unwrap()]);
        let mut bytes = |f: &Format| item.fetch(f, Instant::now() + Duration::from_secs(5)).unwrap().unwrap().to_vec();
        assert_eq!(bytes(&formats[0]), fragment);
        assert_eq!(bytes(&formats[2]), fragment);
        let map: BTreeMap<String, String> = serde_json::from_slice(&bytes(&formats[1])).unwrap();
        assert_eq!(map, BTreeMap::from([(SHAPES.to_owned(), name.to_owned())]));
        assert_eq!(web_map_find(&web_map(SHAPES, 0, platform), SHAPES), Some(0));
    }
}

/// Bytes that are not the shapes format cannot be cut of a drawing's path, so they go under the shapes' own names only and never to the web page's copy,
/// and a note says the web page cannot read them.
#[test]
fn bytes_that_are_no_fragment_never_reach_the_web_page_s_copy() {
    let (item, notes) = copy_item(Some(b"0123456789"), "", None, Platform::Unix);
    assert_eq!(item.formats(), [shapes_format().unwrap()]);
    assert!(notes.iter().any(|n| n.contains("a web page cannot read")), "{notes:?}");
}

/// A copy that holds shapes offers no plain text (item 6): the labels travel in the shapes' format and in
/// the HTML, and a program that prefers text does not take them in place of the picture.
#[test]
fn a_copy_of_shapes_offers_no_plain_text() {
    // A shapes-format marker, so the web page's copy goes too (sends only fragments there).
    let fragment = diacraft_engine::native_fragment::marker(7);
    let (item, notes) = copy_item(Some(&fragment), "Alpha\nÜnïcødé ✓", None, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(item.formats(), [shapes_format().unwrap(), web_map_format().unwrap(), web_data_format(0).unwrap()]);
    assert!(!item.formats().contains(&Format::Text), "{:?}", item.formats());
}

/// A copy of text alone still offers plain text: a text box's copy is text, not shapes.
#[test]
fn a_copy_of_text_alone_offers_plain_text() {
    assert_eq!(copy_item(None, "Beta", None, Platform::Unix).0.formats(), [Format::Text]);
}

/// Shapes with no label put no text there: none is made up.
#[test]
fn shapes_with_no_label_put_no_text() {
    let (item, notes) = copy_item(Some(&diacraft_engine::native_fragment::marker(3)), "", None, Platform::Unix);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(!item.formats().contains(&Format::Text), "{:?}", item.formats());
    assert_eq!(item.formats().len(), 3);
    // With no shapes either there is nothing to put.
    assert!(copy_item(None, "", None, Platform::Unix).0.is_empty());
    assert_eq!(copy_item(None, "Beta", None, Platform::Unix).0.formats(), [Format::Text]);
}

#[test]
fn a_large_fragment_goes_without_the_web_copy_and_a_fragment_past_the_cap_leaves_no_text_either() {
    let (item, notes) = copy_item(Some(&vec![7_u8; MAX_WEB_COPY + 1]), "x", None, Platform::Unix);
    assert_eq!(item.formats(), [shapes_format().unwrap()]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    let (item, notes) = copy_item(Some(&vec![7_u8; diacraft_clipboard::MAX_OFFER_BYTES + 1]), "x", None, Platform::Unix);
    assert!(item.is_empty(), "a copy that holds shapes offers no plain text when its shapes cannot go: {:?}", item.formats());
    assert!(!notes.is_empty());
}

#[test]
fn a_web_map_is_read_only_for_the_numbered_names_and_hostile_maps_find_nothing() {
    for (value, want) in [
        ("Web Custom Format3", Some(3)),
        ("org.w3.web-custom-format.type-12", Some(12)),
        ("application/web;type=\"custom/format99\"", Some(99)),
        ("Web Custom Format100", None),
        ("Web Custom Format-1", None),
        ("Web Custom Format03", None),
        ("Web Custom Format", None),
        ("Web Custom Format3x", None),
        ("PNG", None),
        ("CF_UNICODETEXT", None),
    ] {
        let map = serde_json::to_vec(&BTreeMap::from([(SHAPES, value)])).unwrap();
        assert_eq!(web_map_find(&map, SHAPES), want, "{value}");
    }
    let other = serde_json::to_vec(&BTreeMap::from([("text/x-other", "Web Custom Format0")])).unwrap();
    assert_eq!(web_map_find(&other, SHAPES), None);
    for bytes in [&b""[..], b"[]", b"\"x\"", b"{", b"{\"a\":1}", b"{\"a\":{\"b\":\"c\"}}", &[0xFF; 100]] {
        assert_eq!(web_map_find(bytes, SHAPES), None, "{bytes:?}");
    }
    // A map past the cap is not parsed, however well formed.
    let mut large = format!("{{\"{SHAPES}\":\"Web Custom Format0\",\"pad\":\"").into_bytes();
    large.extend(std::iter::repeat_n(b'a', MAX_MAP_BYTES));
    large.extend_from_slice(b"\"}");
    assert_eq!(web_map_find(&large, SHAPES), None);
    // Padding a Windows block may carry after the object.
    let mut padded = web_map(SHAPES, 0, Platform::Windows);
    padded.extend([0_u8; 9]);
    assert_eq!(web_map_find(&padded, SHAPES), Some(0));
}

fn key(format: &Format) -> String {
    format.mime_names()[0].to_owned()
}

fn read(holding: &mut Holding, trust_own: bool) -> ShapesOffer {
    read_offer(holding, trust_own, Instant::now() + Duration::from_secs(5))
}

#[test]
fn a_read_finds_the_shapes_by_their_own_name_or_by_the_web_map() {
    let mut holding = Holding::default();
    holding.held.insert(SHAPES.to_owned(), b"own".to_vec());
    holding.held.insert("text/plain;charset=utf-8".to_owned(), b"t".to_vec());
    assert_eq!(read(&mut holding, false), ShapesOffer::Shapes(b"own".to_vec()));
    assert_eq!(holding.asked, [SHAPES], "only the shapes are asked for");
    // A browser's page writes only the map and its format.
    let mut web = Holding::default();
    web.held.insert("application/web;type=\"custom/formatmap\"".to_owned(), web_map(SHAPES, 0, Platform::Unix));
    web.held.insert("application/web;type=\"custom/format0\"".to_owned(), b"0123456789".to_vec());
    assert_eq!(read(&mut web, false), ShapesOffer::Shapes(b"0123456789".to_vec()));
    // A map that names no data, or data that is not there: not shapes.
    web.held.remove("application/web;type=\"custom/format0\"");
    assert_eq!(read(&mut web, false), ShapesOffer::Other);
}

#[test]
fn a_read_says_what_else_is_there_and_why_it_could_not_be_read() {
    let mut holding = Holding::default();
    assert_eq!(read(&mut holding, false), ShapesOffer::Empty);
    holding.held.insert("application/x-other".to_owned(), b"Alpha".to_vec());
    assert_eq!(read(&mut holding, false), ShapesOffer::Other);
    assert!(holding.asked.is_empty(), "a format DiaCraft does not paste is not asked for");
    holding.held.insert(SHAPES.to_owned(), vec![0; diacraft_clipboard::MAX_OFFER_BYTES + 1]);
    assert!(matches!(read(&mut holding, false), ShapesOffer::Unreadable(_)), "larger than a format may be");
    for (why, want_unavailable) in [
        (ClipboardError::Unavailable("none".into()), true),
        (ClipboardError::Closed, true),
        (ClipboardError::Timeout, false),
        (ClipboardError::Busy, false),
        (ClipboardError::Failed("x".into()), false),
    ] {
        let mut refusing = Holding { refuse: Some(why.clone()), ..Holding::default() };
        match read(&mut refusing, false) {
            ShapesOffer::Unavailable => assert!(want_unavailable, "{why:?}"),
            ShapesOffer::Unreadable(words) => assert!(!want_unavailable && !words.is_empty(), "{why:?}"),
            other => panic!("{why:?}: {other:?}"),
        }
    }
}

/// What this program wrote is recognised by the clipboard's own word that it holds it, only when the window may take it for its copy; no text and no bytes
/// are compared.
#[test]
fn ownership_is_the_clipboards_word_and_only_when_trusted() {
    let mut holding = Holding { owned: true, ..Holding::default() };
    holding.held.insert(SHAPES.to_owned(), b"mine".to_vec());
    assert_eq!(read(&mut holding, true), ShapesOffer::Own);
    assert!(holding.asked.is_empty(), "nothing is read");
    assert_eq!(read(&mut holding, false), ShapesOffer::Shapes(b"mine".to_vec()), "a window with no such copy reads it");
    holding.owned = false;
    assert_eq!(read(&mut holding, true), ShapesOffer::Shapes(b"mine".to_vec()));
}

/// A host whose reads come back later (GNOME's) drives the same steps one at a time.
#[test]
fn the_read_can_be_driven_one_step_at_a_time() {
    let mut steps = OfferRead::new(true);
    assert!(matches!(steps.want(), Want::Owns));
    steps.owns(Ok(false));
    // The change count first, so that a change between the count and the list is seen.
    assert!(matches!(steps.want(), Want::Generation));
    steps.types(Ok(vec!["too early".to_owned()]));
    assert!(matches!(steps.want(), Want::Generation), "an answer given when another is wanted changes nothing");
    steps.generation(None);
    assert!(matches!(steps.want(), Want::Types));
    steps.types(Ok(vec!["application/web;type=\"custom/formatmap\"".to_owned()]));
    let Want::Load(format, cap) = steps.want() else { panic!() };
    assert_eq!((format, cap), (web_map_format().unwrap(), MAX_MAP_BYTES));
    steps.loaded(Ok(Some(web_map(SHAPES, 7, Platform::Unix))));
    let Want::Load(format, cap) = steps.want() else { panic!() };
    assert_eq!((format, cap), (web_data_format(7).unwrap(), diacraft_clipboard::MAX_OFFER_BYTES));
    steps.loaded(Ok(Some(b"w".to_vec())));
    assert!(matches!(steps.want(), Want::Done(ShapesOffer::Shapes(b)) if b == b"w"));
    // An answer given when none is wanted changes nothing.
    steps.loaded(Ok(Some(b"later".to_vec())));
    assert!(matches!(steps.want(), Want::Done(ShapesOffer::Shapes(b)) if b == b"w"));
}
