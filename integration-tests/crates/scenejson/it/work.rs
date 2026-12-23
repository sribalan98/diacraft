use super::support::*;
use diacraft_color::Rgba;
use diacraft_scenejson::write::{BoxKind, Ink, Look, Of, Place, Writer};
use diacraft_scenejson::{Limits, ReadWork, read, read_counted};
#[test]
fn counted_failures_reset_the_supplied_counters() {
    let mut w = ReadWork { total: 99999, ..Default::default() };
    assert!(read_counted(b"broken", &Limits::default(), &mut w).is_err());
    assert_ne!(w.total, 99999);
    assert_eq!(w.bytes, 6);
}
#[test]
fn counters_cover_lexing_and_relationship_maps() {
    let mut w = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut w).unwrap();
    assert!(w.tokens > 0);
    assert!(w.lookups > 0);
    assert!(w.comparisons > 0);
}
#[test]
fn work_and_memory_stop_before_an_unfunded_allocation() {
    let bytes = encoded(&[rect("a", 0., 0., 96., 96.)]);
    let mut w = ReadWork::default();
    read_counted(&bytes, &Limits::default(), &mut w).unwrap();
    let (total, peak) = (w.total, w.peak_live_bytes);
    for l in [Limits { max_work: total - 1, ..Default::default() }, Limits { max_live_bytes: peak - 1, ..Default::default() }] {
        let mut w = ReadWork::default();
        let e = read_counted(&bytes, &l, &mut w).err().unwrap();
        assert!(e.words.contains("limit"));
        assert!(w.total <= l.max_work);
        assert!(w.peak_live_bytes <= l.max_live_bytes);
    }
}
#[test]
fn ignored_file_keys_pay_for_reference_lookups() {
    let mut v: serde_json::Value = serde_json::from_slice(&encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    v["files"] = serde_json::json!({"unused":{"dataURL":"not decoded"}});
    let mut a = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut a).unwrap();
    let mut b = ReadWork::default();
    read_counted(&serde_json::to_vec(&v).unwrap(), &Limits::default(), &mut b).unwrap();
    assert!(b.lookups > a.lookups);
}

#[test]
fn a_late_duplicate_pays_for_id_tree_comparisons_when_it_is_renamed() {
    let prefix = "shared".repeat(35);
    let mut elements = (0..128).map(|i| rect(&format!("{prefix}{i:04}"), 0., 0., 1., 1.)).collect::<Vec<_>>();
    elements.push(elements.last().unwrap().clone());
    let bytes = encoded(&elements);
    let mut w = ReadWork::default();
    let r = read_counted(&bytes, &Limits::default(), &mut w).unwrap();
    assert_eq!(r.report.notes["scenejson_id_repaired"].count, 1);
    assert!(w.lookups > elements.len() as u64, "the new id is probed in the tree too");
    assert!(w.comparisons > 128 * prefix.len() as u64);
    let limits = Limits { max_work: w.total - 1, ..Default::default() };
    let mut tight = ReadWork::default();
    let e = read_counted(&bytes, &limits, &mut tight).unwrap_err();
    assert!(e.words.contains("limit"), "{e}");
    assert!(tight.total <= limits.max_work);
    assert!(tight.lookups <= w.lookups);
}
#[test]
fn image_reference_indexes_are_reserved_before_media_validation() {
    let mut image = rect("a", 0., 0., 1., 1.);
    image["type"] = serde_json::json!("image");
    image["fileId"] = serde_json::json!("f".repeat(200));
    let mut v: serde_json::Value = serde_json::from_slice(&encoded(&[image])).unwrap();
    v["files"] = serde_json::json!([]);
    let mut w = ReadWork::default();
    let e = read_counted(&serde_json::to_vec(&v).unwrap(), &Limits::default(), &mut w).unwrap_err();
    assert!(e.words.contains("damaged") || e.class == "scenejson_malformed", "{e}");
    assert!(w.lookups > 1 && w.comparisons >= 200);
}
#[test]
fn long_path_bounds_are_walked_once_regardless_of_group_depth() {
    let n = 1000;
    for depth in [0, 1, 8, 32] {
        let mut e = rect("path", 0., 0., 96., 96.);
        e["type"] = serde_json::json!("freedraw");
        e["points"] = serde_json::json!((0..n).map(|i| [i % 96, i % 48]).collect::<Vec<_>>());
        e["groupIds"] = serde_json::json!((0..depth).map(|i| format!("g{i}")).collect::<Vec<_>>());
        let mut w = ReadWork::default();
        read_counted(&encoded(&[e]), &Limits::default(), &mut w).unwrap();
        assert_eq!(w.bounds_points, n, "depth {depth}");
    }
}

/// The file of a page that `draw` puts elements on, as the writer gives it: within the reader's default budgets, as far as the writer holds to them.
fn written(draw: impl FnOnce(&mut Writer<'_>)) -> Vec<u8> {
    let limits = Limits::default();
    let mut writer = Writer::new(&limits);
    draw(&mut writer);
    writer.finish(0).unwrap().file(Rgba::WHITE).unwrap()
}

/// How an element of the page is drawn: a black line, 1 px wide.
fn thin() -> Look {
    Look { line: Some(Ink { colour: Rgba::BLACK, transparency: 0. }), width: 1., ..Look::default() }
}

/// The box of the `i`th rectangle of a page of them.
fn placed(i: u32) -> Place {
    Place { x: f64::from(i % 100) * 10., y: f64::from(i / 100) * 10., width: 8., height: 8., angle: 0. }
}

/// A page past what the reader has memory for is refused as it is drawn, in the reader's words.
#[test]
fn a_page_past_the_memory_of_the_reader_is_refused_as_it_is_drawn() {
    let limits = Limits { max_live_bytes: 1 << 20, ..Limits::default() };
    let mut writer = Writer::new(&limits);
    let refusal = (0..1_000).find_map(|i| writer.shape(BoxKind::Rectangle, placed(i), &thin(), None, Of::default()).err()).unwrap();
    assert_eq!((refusal.class, refusal.words.as_str()), ("scenejson_out_of_memory", "the scene exceeds the live memory limit"));
    assert!(writer.len() < 100, "{} elements were held", writer.len());
}

/// A page is given at the very budget the reader opens it in, and not at one byte under it.
#[test]
fn a_page_is_given_only_when_the_reader_opens_it() {
    let draw = |limits: &Limits| {
        let mut writer = Writer::new(limits);
        for i in 0..100 {
            writer.shape(BoxKind::Rectangle, placed(i), &thin(), None, Of::default()).unwrap();
        }
        writer.finish(0).unwrap().file(Rgba::WHITE)
    };
    let file = draw(&Limits::default()).unwrap();
    let mut work = ReadWork::default();
    read_counted(&file, &Limits::default(), &mut work).unwrap();
    let most = work.peak_live_bytes;
    println!("a hundred rectangles: {most} bytes of budget, a file of {}", file.len());
    assert_eq!(draw(&Limits { max_live_bytes: most, ..Limits::default() }).unwrap(), file);
    assert_eq!(draw(&Limits { max_live_bytes: most - 1, ..Limits::default() }).unwrap_err().class, "scenejson_out_of_memory");
}

/// DiaCraft opens every file it writes, here a page of ten thousand rectangles, a tenth of the elements a scene may have.
#[test]
fn a_written_page_of_ten_thousand_rectangles_opens() {
    let file = written(|writer| {
        for i in 0..10_000 {
            let place = Place { x: f64::from(i % 100) * 10., y: f64::from(i / 100) * 10., width: 8., height: 8., angle: 0. };
            writer.shape(BoxKind::Rectangle, place, &thin(), None, Of::default()).unwrap();
        }
    });
    let opened = read(&file, &Limits::default()).map(|r| r.doc.pages.get(0).unwrap().shapes.len()).map_err(|e| e.to_string());
    assert_eq!(opened, Ok(10_000), "a file of {} bytes", file.len());
}

/// Again, a page of a hundred outlines of a thousand points: a tenth of the points a scene may have.
#[test]
fn a_written_page_of_a_hundred_thousand_points_opens() {
    let file = written(|writer| {
        for i in 0..100 {
            let mut outline: Vec<[f64; 2]> = (0..999)
                .map(|at| f64::from(at) / 999. * std::f64::consts::TAU)
                .map(|turn| [f64::from(i) * 100. + 40. * turn.cos(), 40. * turn.sin()])
                .collect();
            outline.push(outline[0]);
            writer.line(&outline, &thin(), Of::default()).unwrap();
        }
    });
    let opened = read(&file, &Limits::default()).map(|r| r.doc.pages.get(0).unwrap().shapes.len()).map_err(|e| e.to_string());
    assert_eq!(opened, Ok(100), "a file of {} bytes", file.len());
}
