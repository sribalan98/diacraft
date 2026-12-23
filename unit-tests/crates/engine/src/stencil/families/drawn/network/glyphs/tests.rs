use super::*;

/// The cable of an Ethernet network: a long thin bar.
pub(in crate::stencil) const ETHERNET: Pane = Pane::new(6.0, 0.12);

#[test]
fn a_share_is_written_to_nine_places_and_a_number_that_is_no_length_is_none_of_the_box() {
    assert_eq!(share(0.06, 0.9), 0.066_666_667);
    assert_eq!(share(0.9, 0.9), 1.0);
    assert_eq!(share(0.0, 0.9), 0.0);
    assert_eq!(share(1.0, 0.0), 0.0, "a box of no width has no shares");
    assert_eq!(share(1.0, -2.0), 0.0);
    assert_eq!(share(f64::NAN, 1.0), 0.0);
    assert_eq!(share(f64::INFINITY, 1.0), 0.0);
    // The share, taken at the box's width, gives the length back to a billionth of the box.
    for whole in [0.12, 0.9, 1.4, 6.0] {
        for k in 0..=50 {
            let inches = whole * f64::from(k) / 50.0;
            assert!((share(inches, whole) * whole - inches).abs() <= 5.0e-10 * whole + 1e-15, "{inches} of {whole}");
        }
    }
}

#[test]
fn an_arrowhead_of_no_length_is_no_run_and_one_of_a_length_is_three_points() {
    let p = Pane::new(1.0, 1.0);
    assert!(head(p, (0.5, 0.5), (0.5, 0.5), 0.1).is_empty(), "a tip on its tail points nowhere");
    assert!(head(p, (f64::NAN, 0.5), (0.0, 0.5), 0.1).is_empty());
    assert_eq!(head(p, (0.5, 0.5), (0.0, 0.5), 0.1).len(), 3, "a barb, the tip, a barb");
}

#[test]
fn a_row_of_boxes_is_one_run_of_five_segments_each_and_a_polygon_returns_to_its_first_point() {
    let p = Pane::new(2.0, 1.0);
    let boxes = row_of(p, (0.1, 0.1), 8, 0.2, (0.1, 0.1));
    assert_eq!(boxes.len(), 8);
    assert!(boxes.iter().all(|run| run.len() == 5 && matches!(run.first(), Some(Seg::Move(..)))));
    assert!(row_of(p, (0.1, 0.1), 0, 0.2, (0.1, 0.1)).is_empty());
    assert!(polygon(p, &[]).is_empty());
    let triangle = polygon(p, &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]);
    assert_eq!(triangle.len(), 4);
    assert!(matches!(triangle.last(), Some(Seg::Line(..))));
}

#[test]
fn every_glyph_is_within_the_caps_of_a_master_and_its_filled_sections_are_one_closed_run() {
    /// A glyph by name.
    type Glyph = (&'static str, fn() -> Vec<OwnedPath>);
    let glyphs: [Glyph; 20] = [
        ("router", router),
        ("switch", switch),
        ("firewall", firewall),
        ("cloud", cloud),
        ("access_point", access_point),
        ("load_balancer", load_balancer),
        ("modem", modem),
        ("internet", internet),
        ("server", server),
        ("desktop", desktop),
        ("laptop", laptop),
        ("rack_server", rack_server),
        ("tablet", tablet),
        ("mobile_phone", mobile_phone),
        ("telephone", telephone),
        ("printer", printer),
        ("storage", storage),
        ("user", user),
        ("ethernet_is_a_bar", || vec![filled(whole(ETHERNET))]),
        ("ring_is_an_ellipse", || vec![stroke(vec![vec![Seg::Ellipse]])]),
    ];
    for (name, build) in glyphs {
        let paths = build();
        assert!(!paths.is_empty() && paths.len() <= crate::stencil::MAX_SECTIONS, "{name}: {} sections", paths.len());
        let rows: usize = paths.iter().map(|p| p.segs.len()).sum();
        assert!(rows <= crate::stencil::MAX_ROWS, "{name}: {rows} rows");
        for path in paths.iter().filter(|p| p.fill) {
            let runs = path.segs.iter().filter(|s| matches!(s, Seg::Move(..))).count();
            assert_eq!(runs, 1, "{name}: a filled section is one run");
            assert!(matches!(path.segs.first(), Some(Seg::Move(..))), "{name}: it starts with a MoveTo");
        }
    }
}
