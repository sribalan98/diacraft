//! Ends that name connectors round a ring are found in steps linear in the connectors, and the same ends are free whatever order the connectors come in.

use diacraft_odg::{Limits, read_partial};

use crate::support::drawing::{Drawing, page};

/// A connector from (0, 0) to (1 cm, 0), whose begin names `start` and whose end names `end`: the ends of every connector here lie where the line's begin and end are, so an end that names
/// another connector is at one of its standard points and adds no row.
fn connector(id: &str, start: Option<&str>, end: Option<&str>) -> String {
    let named = |attr: &str, name: Option<&str>| name.map(|n| format!(r#" draw:{attr}-shape="{n}""#)).unwrap_or_default();
    format!(r#"<draw:connector xml:id="{id}" svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="0cm"{}{}/>"#, named("start", start), named("end", end))
}

#[test]
fn a_chain_of_connectors_whose_other_ends_all_name_the_first_costs_steps_linear_in_the_chain() {
    let n = 20_000;
    let shapes: String =
        (1..=n).map(|k| connector(&format!("c{k}"), (k < n).then(|| format!("c{}", k + 1)).as_deref(), (k > 1).then_some("c1"))).collect();
    let (result, report) = read_partial(&Drawing::a4().page(&shapes).bytes(), &Limits::default());
    let doc = result.expect("reads");
    let steps = report.work.ring_steps;
    assert!(steps >= n as u64 && steps <= 4 * n as u64, "{steps} steps for {n} connectors");
    // All of them reach one another, so every end that names one of them is free.
    assert!(page(&doc, 0).connects.is_empty());
    assert!(report.warned("glue_ring") > 0);
}

#[test]
fn ends_that_reach_one_another_by_two_routes_are_all_free_and_a_connector_that_only_hangs_on_them_is_glued() {
    // A names B and C, B names A, C names B: the three are one ring; D names A and hangs on it, and is on no ring.
    let shapes =
        [connector("a", Some("b"), Some("c")), connector("b", None, Some("a")), connector("c", None, Some("b")), connector("d", None, Some("a"))]
            .concat();
    let (result, report) = read_partial(&Drawing::a4().page(&shapes).bytes(), &Limits::default());
    let doc = result.expect("reads");
    assert_eq!(page(&doc, 0).connects.len(), 1, "only D's end is glued: {:?}", page(&doc, 0).connects);
    assert!(report.warned("glue_ring") > 0);
}
