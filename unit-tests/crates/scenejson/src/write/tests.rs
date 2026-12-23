use super::*;
use crate::tables::Dash;
use diacraft_color::Rgba;
use serde_json::{Value, json};

const NOW: i64 = 1_765_700_000_000;
const FIELDS: &str = include_str!("tests.tsv");

fn ink(colour: Rgba, transparency: f64) -> Option<Ink> {
    Some(Ink { colour, transparency })
}
fn of(shape: u32) -> Of {
    Of { stream: Stream::of(1, shape), ..Of::default() }
}
fn at(x: f64, y: f64, width: f64, height: f64) -> Place {
    Place { x, y, width, height, angle: 0. }
}
fn plain() -> Look {
    Look { line: ink(Rgba::BLACK, 0.), fill: ink(Rgba::rgb(0xa5, 0xd8, 0xff), 0.), width: 2., dash: Dash::Solid }
}
fn words(text: &str, face: &str, width: f64) -> Words {
    Words {
        text: text.to_owned(),
        original: text.to_owned(),
        size: 20.,
        face: face.to_owned(),
        align: Align::Center,
        vertical: VerticalAlign::Middle,
        line_height: None,
        width,
        ink: Ink { colour: Rgba::BLACK, transparency: 0. },
    }
}
fn file_of(writer: Writer<'_>) -> Value {
    let scene = writer.finish(NOW).unwrap();
    serde_json::from_slice(&scene.file(Rgba::WHITE).unwrap()).unwrap()
}
fn elements(writer: Writer<'_>) -> Vec<Value> {
    file_of(writer)["elements"].as_array().unwrap().clone()
}

/// The envelope of a page with nothing on it, to the letter.
#[test]
fn an_empty_page_is_the_whole_envelope() {
    let limits = Limits::default();
    let text = Writer::new(&limits).finish(NOW).unwrap().file(Rgba::WHITE).unwrap();
    let wanted = r##"{
  "type": "excalidraw",
  "version": 2,
  "source": "https://diacraft.dev",
  "elements": [],
  "appState": {
    "viewBackgroundColor": "#ffffff"
  },
  "files": {}
}"##;
    assert_eq!(String::from_utf8(text.clone()).unwrap(), wanted);
    let read = crate::read(&text, &limits).unwrap();
    assert!(read.report.notes.is_empty(), "{:?}", read.report.notes);
}

/// Every field of a plain rectangle.
#[test]
fn a_rectangle_has_every_field_of_an_element() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    w.shape(BoxKind::Rectangle, at(96., 48., 192., 96.), &plain(), None, of(1)).unwrap();
    let all = elements(w);
    let e = &all[0];
    for row in diacraft_testkit_base::tsv::rows(FIELDS).iter().filter(|row| row.get("case") == "rectangle") {
        let name = row.get("name");
        let wanted: Value = serde_json::from_str(row.get("wanted")).unwrap();
        assert_eq!(e[name], wanted, "{name}");
    }
}

/// The angle, and a turn that is no more than a rounding.
#[test]
fn a_turn_is_written_from_nothing_to_less_than_a_whole_one() {
    use std::f64::consts::{PI, TAU};
    assert_eq!(place::turn(-PI / 6.), 5.759586531581287);
    for nothing in [0., -0., TAU, -TAU, -1e-12, TAU - 1e-12] {
        assert_eq!(place::turn(nothing).to_bits(), 0f64.to_bits(), "{nothing}");
    }
}

/// The radius is written as it is, and whether the source editor draws it so is known.
#[test]
fn a_corner_past_a_quarter_of_the_side_is_not_kept() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    for radius in [10., 100.] {
        w.shape(BoxKind::Rectangle, at(0., 0., 400., 300.), &plain(), Some(radius), of(1)).unwrap();
    }
    let all = elements(w);
    assert_eq!(all[0]["roundness"], json!({"type": 3, "value": 10}));
    assert_eq!(all[1]["roundness"], json!({"type": 3, "value": 100}));
    assert!(corner_is_kept(BoxKind::Rectangle, 400., 300., 10.) && corner_is_kept(BoxKind::Rectangle, 400., 300., 75.));
    assert!(!corner_is_kept(BoxKind::Rectangle, 400., 300., 100.) && !corner_is_kept(BoxKind::Diamond, 400., 300., 10.));
}

/// One transparency is the opacity, two are the colours' own.
#[test]
fn one_transparency_is_the_opacity_and_two_are_the_colours() {
    let limits = Limits::default();
    let (red, green) = (Rgba::rgb(255, 0, 0), Rgba::rgb(0, 255, 0));
    let mut w = Writer::new(&limits);
    for (line, fill) in [
        (ink(red, 0.4), ink(green, 0.4)),
        (ink(red, 0.4), ink(green, 0.)),
        (None, ink(green, 0.4)),
        (None, None),
        (ink(red, f64::NAN), None),
        (ink(red, 0.), ink(green, 1.)),
        (ink(red, 0.001), ink(green, 0.4)),
        (ink(red, 1.), ink(green, 0.4)),
        (ink(red, 1.), ink(green, 1.)),
    ] {
        w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &Look { line, fill, ..plain() }, None, of(1)).unwrap();
    }
    let said: Vec<_> = elements(w).iter().map(|e| json!([e["opacity"], e["strokeColor"], e["backgroundColor"]])).collect();
    assert_eq!(
        said,
        [
            json!([60, "#ff0000", "#00ff00"]),
            json!([100, "#ff000099", "#00ff00"]),
            json!([60, "transparent", "#00ff00"]),
            json!([100, "transparent", "transparent"]),
            json!([100, "#ff0000", "transparent"]),
            // A colour nobody sees is none, and one with nearly nothing behind it is whole.
            json!([100, "#ff0000", "transparent"]),
            json!([100, "#ff0000", "#00ff0099"]),
            json!([60, "transparent", "#00ff00"]),
            json!([100, "transparent", "transparent"]),
        ]
    );
    let mut w = Writer::new(&limits);
    w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &Look { line: ink(red, 1.), dash: Dash::Dashed, ..plain() }, None, of(1)).unwrap();
    assert_eq!(elements(w)[0]["strokeStyle"], json!("solid"), "no line has no dashes");
}

/// A dashed line says half a pixel less than it is drawn, and none says nothing.
#[test]
fn a_dashed_line_says_less_than_its_width() {
    for (width, dash, said) in [
        (2., Dash::Dashed, 1.5),
        (1., Dash::Dotted, 0.5),
        (0.9, Dash::Dotted, 1.),
        (0., Dash::Solid, 1.),
        (0.4, Dash::Solid, 1.),
        (0.5, Dash::Solid, 0.5),
        (f64::NAN, Dash::Solid, 1.),
    ] {
        assert_eq!(look::stroke_width(width, dash), said, "{width} {dash:?}");
    }
}

/// A number past what the reader takes is written as the nearest it takes, for it would read the usual one in its place.
#[test]
fn the_numbers_of_a_text_and_a_line_stay_within_what_is_read() {
    let limits = Limits::default();
    for (size, line_height, said) in
        [(0.2, Some(0.0001), [1., 0.1]), (20_000., Some(40.), [10_000., 10.]), (f64::NAN, Some(f64::NAN), [20., 1.25]), (8., None, [8., 1.25])]
    {
        let mut w = Writer::new(&limits);
        w.free_text(&Words { size, line_height, ..words("Hi", "Excalifont", 10.) }, [0., 0.], 0., of(1)).unwrap();
        let all = elements(w);
        assert_eq!([&all[0]["fontSize"], &all[0]["lineHeight"]].map(|n| n.as_f64().unwrap()), said);
    }
    assert_eq!(look::stroke_width(1e9, Dash::Dashed), 10_000.);
}

/// A text is never written narrower than its lines, or a reader that breaks its lines at the width would break them once more.
#[test]
fn the_width_of_a_text_is_rounded_up() {
    let limits = Limits::default();
    for (width, said) in [(9.908_342_1, 9.909), (20., 20.), (20.000_000_1, 20.001), (0., 0.)] {
        let mut w = Writer::new(&limits);
        w.free_text(&words("Hi", "Excalifont", width), [0., 0.], 0., of(1)).unwrap();
        assert_eq!(elements(w)[0]["width"].as_f64(), Some(said), "{width}");
    }
}

/// Both keys of the ends are there, `null` for none.
#[test]
fn a_line_names_both_its_ends() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    w.line(&[[0., 0.], [10., 0.]], &plain(), of(1)).unwrap();
    w.arrow(&[[0., 0.], [10., 0.]], &plain(), [arrowhead(27.).0, None], of(2)).unwrap();
    let all = elements(w);
    for (e, kind, start) in [(&all[0], "line", json!(null)), (&all[1], "arrow", json!("cardinality_many"))] {
        assert_eq!((&e["type"], &e["startArrowhead"], &e["endArrowhead"]), (&json!(kind), &start, &json!(null)));
        assert!(e.as_object().unwrap().contains_key("endArrowhead"));
        // A path with two ends has no fill.
        assert_eq!(e["backgroundColor"], "transparent");
        assert_eq!((&e["startBinding"], &e["endBinding"]), (&json!(null), &json!(null)));
    }
    assert_eq!((&all[0]["polygon"], &all[1]["elbowed"]), (&json!(false), &json!(false)));
}

/// An end held to a shape, and to the point of a turned one.
#[test]
fn an_arrow_is_held_at_its_share_of_the_unturned_box() {
    use std::f64::consts::FRAC_PI_2;
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let level = w.shape(BoxKind::Rectangle, at(0., 0., 192., 96.), &plain(), None, of(1)).unwrap();
    let turned = w.shape(BoxKind::Rectangle, Place { angle: FRAC_PI_2, ..at(0., 0., 192., 96.) }, &plain(), None, of(2)).unwrap();
    let one = w.arrow(&[[300., 48.], [192., 48.]], &plain(), [None, None], of(3)).unwrap();
    let two = w.arrow(&[[300., 48.], [96., 144.]], &plain(), [None, None], of(4)).unwrap();
    w.bind(one, false, level, false);
    w.bind(two, false, turned, true);
    let all = elements(w);
    assert_eq!(all[2]["startBinding"], json!(null));
    assert_eq!(all[2]["endBinding"], json!({"elementId": all[0]["id"], "mode": "orbit", "fixedPoint": [1, 0.5001], "focus": 0, "gap": 6}));
    assert_eq!(all[0]["boundElements"], json!([{"id": all[2]["id"], "type": "arrow"}]));
    assert_eq!(all[3]["endBinding"]["mode"], "inside");
    assert_eq!(all[3]["endBinding"]["fixedPoint"], json!([1, 0.5001]));
}

/// The target holds an arrow once, whichever ends of it, after its text.
#[test]
fn a_target_lists_its_text_first_and_an_arrow_once() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let shape = w.shape(BoxKind::Rectangle, at(0., 0., 192., 96.), &plain(), None, of(1)).unwrap();
    let arrow = w.arrow(&[[0., 0.], [50., 50.], [0., 96.]], &plain(), [None, None], of(2)).unwrap();
    w.bind(arrow, true, shape, true);
    w.bind(arrow, false, shape, true);
    w.text_in(shape, &words("Hi", "Excalifont", 20.), of(1)).unwrap();
    let all = elements(w);
    assert_eq!(all[0]["boundElements"], json!([{"id": all[2]["id"], "type": "text"}, {"id": all[1]["id"], "type": "arrow"}]));
    assert_eq!(all[1]["startBinding"]["fixedPoint"], json!([0, 0]));
    assert_eq!(all[1]["endBinding"]["fixedPoint"], json!([0, 1]));
}

/// A text in the middle of a rectangle.
#[test]
fn a_text_stands_in_its_container() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let shape = w.shape(BoxKind::Rectangle, at(0., 0., 200., 100.), &plain(), None, of(1)).unwrap();
    w.text_in(shape, &words("Hi", "Excalifont", 20.), of(1)).unwrap();
    let all = elements(w);
    let text = &all[1];
    for row in diacraft_testkit_base::tsv::rows(FIELDS).iter().filter(|row| row.get("case") == "text") {
        let name = row.get("name");
        let wanted: Value = row.option("wanted").map_or_else(|| all[0]["id"].clone(), |text| serde_json::from_str(text).unwrap());
        assert_eq!(text[name], wanted, "{name}");
    }
    assert!(!text.as_object().unwrap().contains_key("labelPosition"));
}

/// The places gives a text in an ellipse and a diamond, and by its alignments.
#[test]
fn a_text_in_an_ellipse_or_a_diamond_stands_in_the_box_inside_it() {
    let limits = Limits::default();
    for (kind, align, vertical, x, y) in [
        // 141 by 71 inside the ellipse of 200 by 100, less 5 px a side: 131 by 61 from (34.5, 19.5).
        (BoxKind::Ellipse, Align::Left, VerticalAlign::Top, 34.5, 19.5),
        (BoxKind::Ellipse, Align::Center, VerticalAlign::Middle, 90., 37.5),
        (BoxKind::Ellipse, Align::Right, VerticalAlign::Bottom, 145.5, 55.5),
        // 100 by 50 inside the diamond: 90 by 40 from (55, 30).
        (BoxKind::Diamond, Align::Left, VerticalAlign::Top, 55., 30.),
        (BoxKind::Diamond, Align::Right, VerticalAlign::Bottom, 125., 45.),
        (BoxKind::Rectangle, Align::Right, VerticalAlign::Bottom, 175., 70.),
    ] {
        let mut w = Writer::new(&limits);
        let shape = w.shape(kind, at(0., 0., 200., 100.), &plain(), None, of(1)).unwrap();
        w.text_in(shape, &Words { align, vertical, ..words("Hi", "Excalifont", 20.) }, of(1)).unwrap();
        let all = elements(w);
        assert_eq!((all[1]["x"].as_f64(), all[1]["y"].as_f64()), (Some(x), Some(y)), "{kind:?} {align:?} {vertical:?}");
    }
}

/// The text at the left of a box turned a quarter is above its middle: it goes round the middle of the box, and turns with it.
#[test]
fn a_text_turns_with_its_box() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let shape = w.shape(BoxKind::Rectangle, Place { angle: std::f64::consts::FRAC_PI_2, ..at(0., 0., 200., 100.) }, &plain(), None, of(1)).unwrap();
    w.text_in(shape, &Words { align: Align::Left, ..words("Hi", "Excalifont", 20.) }, of(1)).unwrap();
    let text = &elements(w)[1];
    // 25 px high: its middle is 85 px to the left of the box's, and so 85 px above it.
    let near = |key: &str, want: f64| (text[key].as_f64().unwrap() - want).abs() < 1e-5;
    assert!(near("x", 90.) && near("y", 50. - 85. - 12.5) && near("angle", std::f64::consts::FRAC_PI_2), "{text}");
}

/// The numbers: a face the editor has, in any letter case, and one it has not.
#[test]
fn a_face_is_written_by_its_number_or_as_liberation_sans() {
    for (face, number, own) in
        [("Comic Shanns", 8, true), ("excalifont", 5, true), ("Calibri", 9, false), ("", 9, false), ("Liberation Sans", 9, true)]
    {
        let (family, known) = family_of(face);
        assert_eq!((family.number, known), (number, own), "{face}");
        assert_eq!(has_family(face), own);
    }
}

/// The keys of 64 elements, and that they rise to the last element a scene holds.
#[test]
fn order_keys_rise_as_texts() {
    let first: Vec<String> = (0..64).map(|n| order::key(n).unwrap()).collect();
    let wanted: Vec<String> =
        ('0'..='9').chain('A'..='Z').chain('a'..='z').map(|c| format!("a{c}")).chain(["b00".to_owned(), "b01".to_owned()]).collect();
    assert_eq!(first, wanted);
    let mut before = String::new();
    for n in 0..=100_000 {
        let key = order::key(n).unwrap();
        assert!(before < key, "{before} {key}");
        assert!(key.bytes().all(|b| b.is_ascii_alphanumeric()));
        before = key;
    }
    assert_eq!((order::key(3_906).as_deref(), order::key(242_233).as_deref(), order::key(242_234)), (Some("c000"), Some("czzz"), None));
}

/// The same page gives the same file, its ids are the editor's kind and all different.
#[test]
fn ids_and_seeds_are_the_same_at_every_save() {
    let limits = Limits::default();
    let page = || {
        let mut w = Writer::new(&limits);
        for n in 0..64 {
            w.shape(BoxKind::Rectangle, at(f64::from(n), 0., 10., 10.), &plain(), None, of(n)).unwrap();
        }
        // Shapes of one number, as the members of two instances of one master are.
        for _ in 0..40 {
            w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &plain(), None, of(7)).unwrap();
        }
        w.finish(NOW).unwrap().file(Rgba::WHITE).unwrap()
    };
    let text = page();
    assert_eq!(text, page());
    let all: Value = serde_json::from_slice(&text).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for e in all["elements"].as_array().unwrap() {
        let id = e["id"].as_str().unwrap();
        assert!(id.len() == 21 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'), "{id}");
        assert!(ids.insert(id.to_owned()), "{id} twice");
        assert!((1..=2_147_483_647).contains(&e["seed"].as_u64().unwrap()));
        assert!(e["versionNonce"].as_u64().unwrap() <= 2_147_483_647);
    }
}

/// What a drawing kept is checked before it is given back.
#[test]
fn kept_ids_and_seeds_are_checked() {
    let limits = Limits::default();
    let kept = |id: Option<&str>, seed: Option<f64>| Kept { id: id.map(str::to_owned), seed };
    let long = "x".repeat(300);
    let all_of = |kept: Vec<Kept>| {
        let mut w = Writer::new(&limits);
        for (n, kept) in kept.into_iter().enumerate() {
            w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &plain(), None, Of { kept, ..of(n as u32) }).unwrap();
        }
        elements(w)
    };
    let all = all_of(vec![
        kept(Some(&long), Some(0.)),
        kept(Some("dup"), Some(2_147_483_648.)),
        kept(Some("dup"), Some(1.)),
        kept(Some(""), Some(2_147_483_647.)),
        kept(None, Some(1.5)),
        kept(None, Some(f64::NAN)),
    ]);
    let id = |n: usize| all[n]["id"].as_str().unwrap();
    assert_eq!(id(1), "dup");
    assert_eq!(all.iter().filter(|e| e["id"] == "dup").count(), 1);
    for n in [0, 2, 3, 4, 5] {
        assert_eq!(id(n).len(), 21, "{n}");
    }
    let seeds: Vec<u64> = all.iter().map(|e| e["seed"].as_u64().unwrap()).collect();
    assert_eq!((seeds[2], seeds[3]), (1, 2_147_483_647));
    assert!(seeds.iter().all(|seed| (1..=2_147_483_647).contains(seed)));
    // A new shape whose series gives first the very id a shape in front of it has kept.
    let first = all_of(vec![kept(None, None)])[0]["id"].as_str().unwrap().to_owned();
    let all = all_of(vec![kept(None, None), kept(Some(&first), None)]);
    assert_eq!(all[1]["id"], first);
    assert_ne!(all[0]["id"], first);
    assert_eq!(all[0]["id"].as_str().unwrap().len(), 21);
}

/// A PNG whose first text chunk is the scene's, whatever text it had.
#[test]
fn a_png_carries_its_scene_in_its_first_text_chunk() {
    let mut picture = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut picture, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.add_text_chunk("Software".to_owned(), "a drawing program".to_owned()).unwrap();
        encoder.write_header().unwrap().write_image_data(&[1, 2, 3, 4]).unwrap();
    }
    // Every byte there is, so that the packed text holds them too.
    let scene: Vec<u8> = (0..20_000u32).map(|n| diacraft_doc::splitmix64(u64::from(n)) as u8).collect();
    let made = carrier::png(&picture, &scene).unwrap();
    assert_eq!(&made[12..16], b"IHDR");
    assert_eq!(&made[33 + 4..33 + 8], b"tEXt");
    let length = u32::from_be_bytes(made[33..37].try_into().unwrap()) as usize;
    let data = &made[41..41 + length];
    let zero = data.iter().position(|b| *b == 0).unwrap();
    assert_eq!(&data[..zero], b"application/vnd.excalidraw+json");
    assert!(!data[zero + 1..].contains(&0));
    assert_eq!(unpacked(&data[zero + 1..]), scene);
    // The picture is whole: every chunk has its sum.
    let mut reader = png::Decoder::new(std::io::Cursor::new(&made)).read_info().unwrap();
    let mut pixels = vec![0; 4];
    reader.next_frame(&mut pixels).unwrap();
    assert_eq!(pixels, [1, 2, 3, 4]);
    assert_eq!(carrier::png(b"no picture", &scene).unwrap_err().class, "scenejson_malformed");
}

/// The scene in an envelope's bytes, read as the source editor reads it: each byte a character, JSON, each character a byte, a zlib stream.
fn unpacked(envelope: &[u8]) -> Vec<u8> {
    let text: String = envelope.iter().map(|b| char::from(*b)).collect();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((&value["version"], &value["encoding"], &value["compressed"]), (&json!("1"), &json!("bstring"), &json!(true)));
    let packed: Vec<u8> = value["encoded"].as_str().unwrap().chars().map(|c| u8::try_from(u32::from(c)).unwrap()).collect();
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&packed[..]), &mut out).unwrap();
    out
}

/// The scene is in the root's first children, past whatever stands before the root, and the first markers of the file are the writer's.
#[test]
fn an_svg_carries_its_scene_first_in_its_root() {
    let scene = br#"{"type":"excalidraw"}"#;
    for before in ["", "<?xml version=\"1.0\"?>\n", "<!-- <svg> -->", "\u{feff}<!DOCTYPE svg>\n"] {
        let picture = format!("{before}<svg width=\"1\" title='a > b'><title>x</title></svg>");
        let made = String::from_utf8(carrier::svg(picture.as_bytes(), scene).unwrap()).unwrap();
        let root = format!("{before}<svg width=\"1\" title='a > b'>");
        let rest = made.strip_prefix(&root).unwrap();
        assert!(rest.starts_with("<!-- svg-source:excalidraw --><metadata><!-- payload-type:application/vnd.excalidraw+json --><!-- payload-version:2 --><!-- payload-start -->"));
        assert!(rest.ends_with("<!-- payload-end --></metadata><title>x</title></svg>"));
        let payload = rest.split_once("<!-- payload-start -->").unwrap().1.split_once("<!-- payload-end -->").unwrap().0;
        let envelope = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload).unwrap();
        assert_eq!(unpacked(&envelope), scene);
    }
    for none in ["", "<g/>", "<svg/>", "<svg width=\"1", "<!-- <svg>", "<svgz></svgz>"] {
        assert_eq!(carrier::svg(none.as_bytes(), scene).unwrap_err().class, "scenejson_malformed", "{none}");
    }
}

/// The form: one line, and the three keys of a copy.
#[test]
fn a_copy_is_one_line_with_its_own_envelope() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    w.shape(BoxKind::Ellipse, at(0., 0., 10., 10.), &plain(), None, of(1)).unwrap();
    let text = String::from_utf8(w.finish(NOW).unwrap().clipboard().unwrap()).unwrap();
    assert!(
        !text.contains('\n') && text.starts_with(r#"{"type":"excalidraw/clipboard","elements":[{"#) && text.ends_with(r#"],"files":{}}"#),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap().as_object().unwrap().len(), 3);
    assert_eq!(crate::sniff(text.as_bytes()), Some(crate::Form::Clipboard));
}

/// And the other budgets: a scene past what the reader takes is refused in words with the reader's class.
#[test]
fn a_scene_past_a_budget_is_refused() {
    let limits = Limits { max_elements: 10, max_points_each: 4, max_points_total: 6, max_label_bytes: 8, max_coord: 1_000., ..Limits::default() };
    let mut w = Writer::new(&limits);
    for n in 0..10 {
        w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &plain(), None, of(n)).unwrap();
    }
    let refused = |error: WriteError, class: &str, words: &str| {
        assert_eq!(error.class, class);
        assert!(error.words.contains(words), "{error}");
    };
    refused(w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &plain(), None, of(11)).unwrap_err(), "scenejson_too_complex", "more than 10 elements");
    let mut w = Writer::new(&limits);
    refused(w.line(&[[0., 0.]; 5], &plain(), of(1)).unwrap_err(), "scenejson_too_complex", "more than 4 points");
    w.line(&[[0., 0.], [1., 1.], [2., 2.], [3., 3.]], &plain(), of(1)).unwrap();
    refused(w.line(&[[0., 0.], [1., 1.], [2., 2.]], &plain(), of(1)).unwrap_err(), "scenejson_too_complex", "more than 6 points together");
    refused(w.free_text(&words("too many letters", "Nunito", 20.), [0., 0.], 0., of(1)).unwrap_err(), "scenejson_too_complex", "longer than 8 bytes");
    refused(w.shape(BoxKind::Diamond, at(1_001., 0., 1., 1.), &plain(), None, of(1)).unwrap_err(), "scenejson_too_complex", "more than 1,000 pixels");
    refused(w.shape(BoxKind::Diamond, at(f64::NAN, 0., 1., 1.), &plain(), None, of(1)).unwrap_err(), "scenejson_bad_number", "cannot say");
    let limits = Limits { max_file_bytes: 400, ..Limits::default() };
    let mut w = Writer::new(&limits);
    w.shape(BoxKind::Rectangle, at(0., 0., 10., 10.), &plain(), None, of(1)).unwrap();
    let scene = w.finish(NOW).unwrap();
    refused(scene.file(Rgba::WHITE).unwrap_err(), "scenejson_too_large", "longer than 400 bytes");
    refused(scene.clipboard().unwrap_err(), "scenejson_too_large", "longer than 400 bytes");
    // The texts of all elements are counted as they are added: a drawing can say the same long text for each of its shapes at no cost of its own.
    let mut w = Writer::new(&limits);
    let mut link = |n| w.shape(BoxKind::Rectangle, at(0., 0., 1., 1.), &plain(), None, Of { link: Some("https://example.org/".repeat(5)), ..of(n) });
    assert!((1..=4).all(|n| link(n).is_ok()));
    refused(link(5).unwrap_err(), "scenejson_too_large", "longer than 400 bytes");
    let mut w = Writer::new(&limits);
    w.free_text(&words(&"a".repeat(200), "Nunito", 20.), [0., 0.], 0., of(1)).unwrap();
    refused(w.free_text(&words("b", "Nunito", 20.), [0., 0.], 0., of(2)).unwrap_err(), "scenejson_too_large", "longer than 400 bytes");
    assert_eq!((grouped(0), grouped(999), grouped(1_000), grouped(1_234_567)), ("0".into(), "999".into(), "1,000".into(), "1,234,567".into()));
}

/// The measure, and the dot an arrow is not written as.
#[test]
fn a_line_the_editor_would_delete_is_known() {
    assert!(is_too_long(&[[0., 0.], [76_800., 0.]]) && is_too_long(&[[0., -40_000.], [0., 40_000.]]));
    assert!(!is_too_long(&[[0., 0.], [75_000., 75_000.]]) && !is_too_long(&[]));
    assert!(is_a_dot(&[[5., 5.], [5.1, 5.05]]) && !is_a_dot(&[[0., 0.], [0.2, 0.]]));
}

/// A picture once in the files however often it shows, its flips and its crop.
#[test]
fn a_picture_is_among_the_files_once() {
    let limits = Limits { max_image_bytes: 8, max_media_bytes: 20, ..Limits::default() };
    let mut w = Writer::new(&limits);
    let mut png = |bytes: &'static [u8]| w.file(&Picture { mime: "image/png", bytes }).unwrap();
    let (first, again, second) = (png(b"\x89PNG1").unwrap(), png(b"\x89PNG1").unwrap(), png(b"\x89PNG2").unwrap());
    assert_eq!(png(b"\x89PNG is too long"), None);
    assert!(png(b"\x89PNG3456").is_some());
    assert_eq!(png(b"\x89PNG4567"), None, "past what all pictures together may hold");
    let crop = Some(Crop { x: 25., y: 0., width: 50., height: 100., natural: (100., 100.) });
    w.image(at(0., 0., 50., 100.), first, (true, false), crop, of(1)).unwrap();
    w.image(at(0., 0., 50., 100.), again, (false, true), None, of(2)).unwrap();
    w.image(at(0., 0., 50., 100.), second, (false, false), None, of(3)).unwrap();
    let file = file_of(w);
    let all = file["elements"].as_array().unwrap();
    assert_eq!(all[0]["scale"], json!([-1, 1]));
    assert_eq!(all[1]["scale"], json!([1, -1]));
    assert_eq!(all[0]["crop"], json!({"x": 25, "y": 0, "width": 50, "height": 100, "naturalWidth": 100, "naturalHeight": 100}));
    assert_eq!(all[1]["crop"], json!(null));
    assert_eq!((&all[0]["status"], &all[0]["strokeColor"], &all[0]["opacity"]), (&json!("saved"), &json!("transparent"), &json!(100)));
    let id = all[0]["fileId"].as_str().unwrap();
    assert!(id.len() == 40 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{id}");
    assert_eq!(all[0]["fileId"], all[1]["fileId"]);
    assert_ne!(all[0]["fileId"], all[2]["fileId"]);
    let entry = &file["files"][id];
    assert_eq!((&entry["id"], &entry["mimeType"], &entry["created"]), (&json!(id), &json!("image/png"), &json!(NOW)));
    assert_eq!(entry["dataURL"], "data:image/png;base64,iVBORzE=");
}

/// The groups of an element, the deepest first, and a text in its container's.
#[test]
fn groups_are_listed_from_the_deepest() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let (outer, inner) = (w.group(Stream::of(1, 9)), w.group(Stream::of(1, 8)));
    let shape = w.shape(BoxKind::Rectangle, at(0., 0., 200., 100.), &plain(), None, Of { groups: vec![inner, outer], ..of(1) }).unwrap();
    w.text_in(shape, &words("Hi", "Nunito", 20.), of(1)).unwrap();
    w.shape(BoxKind::Rectangle, at(0., 0., 1., 1.), &plain(), None, Of { groups: vec![outer], ..of(2) }).unwrap();
    let all = elements(w);
    let ids = all[0]["groupIds"].as_array().unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(all[1]["groupIds"], all[0]["groupIds"]);
    assert_eq!(all[2]["groupIds"], json!([ids[1]]));
}

/// A closed path has a fill and is a polygon; one of three points is closed and no polygon.
#[test]
fn a_closed_line_is_filled() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    w.line(&[[10., 10.], [20., 10.], [15., 0.], [10., 10.]], &plain(), of(1)).unwrap();
    w.line(&[[10., 10.], [20., 10.], [10., 10.]], &plain(), of(2)).unwrap();
    let all = elements(w);
    assert_eq!(all[0]["points"], json!([[0, 0], [10, 0], [5, -10], [0, 0]]));
    assert_eq!((&all[0]["x"], &all[0]["y"], &all[0]["width"], &all[0]["height"]), (&json!(10), &json!(10), &json!(10), &json!(10)));
    assert_eq!((&all[0]["backgroundColor"], &all[0]["polygon"]), (&json!("#a5d8ff"), &json!(true)));
    assert_eq!((&all[1]["backgroundColor"], &all[1]["polygon"]), (&json!("#a5d8ff"), &json!(false)));
}

/// The text of an arrow, its middle on the line.
#[test]
fn a_text_on_an_arrow_says_how_far_along_it_is() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let arrow = w.arrow(&[[0., 0.], [200., 0.]], &plain(), [None, arrowhead(1.).0], of(1)).unwrap();
    w.text_on(arrow, &words("go", "Excalifont", 20.), [50., 0.], 0.25, of(1)).unwrap();
    let all = elements(w);
    assert_eq!((&all[1]["labelPosition"], &all[1]["x"], &all[1]["y"], &all[1]["angle"]), (&json!(0.25), &json!(40), &json!(-12.5), &json!(0)));
    assert_eq!(all[1]["containerId"], all[0]["id"]);
}

/// A free text stands in the middle of its place, turned, and takes the size of its words.
#[test]
fn a_free_text_is_as_large_as_its_words() {
    let limits = Limits::default();
    let mut w = Writer::new(&limits);
    let two = Words { line_height: Some(1.5), ..words("one\ntwo", "Nunito", 40.) };
    w.free_text(&two, [100., 100.], 1., of(1)).unwrap();
    let all = elements(w);
    let text = &all[0];
    assert_eq!(
        (&text["width"], &text["height"], &text["x"], &text["y"], &text["angle"]),
        (&json!(40), &json!(60), &json!(80), &json!(70), &json!(1))
    );
    assert_eq!((&text["autoResize"], &text["containerId"], &text["lineHeight"]), (&json!(true), &json!(null), &json!(1.5)));
}

/// The bytes of a packed scene as JSON holds them: none of them is zero, and each reads back as itself.
#[test]
fn every_byte_is_a_character_of_the_envelope() {
    for byte in 0..=255u8 {
        let (letters, count) = carrier::letters(byte);
        let written = &letters[..count];
        assert!(!written.contains(&0));
        let quoted: String = std::iter::once('"').chain(written.iter().map(|b| char::from(*b))).chain(std::iter::once('"')).collect();
        assert_eq!(serde_json::from_str::<String>(&quoted).unwrap(), char::from(byte).to_string());
    }
}
