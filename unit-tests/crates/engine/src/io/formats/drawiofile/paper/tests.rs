use super::*;

const TABLE: &str = include_str!("tests.tsv");

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

/// A millimetre size in px, kept to a hundredth, as the table gives it (100 / 25.4 px a millimetre).
fn px(mm: f64) -> f64 {
    (mm * 10_000.0 / 25.4).round() / 100.0
}

fn metric_entries() -> Vec<(f64, f64)> {
    let metric: Vec<(f64, f64)> = rows("metric", 24).iter().map(|row| (px(row.f64("w")), px(row.f64("h")))).collect();
    let drawio: Vec<(f64, f64)> = rows("drawio_metric_px", 5).iter().map(|row| (row.f64("w"), row.f64("h"))).collect();
    metric.into_iter().chain(drawio).collect()
}

fn us_entries() -> Vec<(f64, f64)> {
    rows("us", 15).iter().map(|row| (row.f64("w") * 100.0, row.f64("h") * 100.0)).chain([(700.0, 1000.0)]).collect()
}

#[test]
fn every_size_of_the_table_is_its_family_either_way_round_within_a_pixel() {
    for (entries, family) in [(metric_entries(), Units::Metric), (us_entries(), Units::Us)] {
        for (w, h) in entries {
            for (w, h) in [(w, h), (h, w), (w + 1.0, h + 1.0), (w - 1.0, h), (w, h - 0.5)] {
                assert_eq!(paper_family(w, h), Some(family), "{w} by {h}");
            }
        }
    }
}

#[test]
fn a_size_that_is_no_entry_has_no_family() {
    // The near misses: 1.73 px off A4 and 1.64 px off A10; and a square, a side past an entry by more than a pixel, and what is no size.
    for row in rows("no_family", 8) {
        let (w, h) = (row.f64("w"), row.f64("h"));
        assert_eq!(paper_family(w, h), None, "{w} by {h}");
    }
    for (w, h) in [(f64::NAN, 1100.0), (850.0, f64::INFINITY)] {
        assert_eq!(paper_family(w, h), None, "{w} by {h}");
    }
    assert_eq!(paper_family(103.0, 146.0), Some(Units::Metric), "A10 is within a pixel");
    assert_eq!(paper_family(825.77, 1169.29), Some(Units::Metric), "a pixel off is within it");
    assert_eq!(paper_family(825.74, 1169.29), None, "more than a pixel off is not");
}

#[test]
fn the_two_families_never_match_one_size() {
    for (mw, mh) in metric_entries() {
        for (uw, uh) in us_entries() {
            for (uw, uh) in [(uw, uh), (uh, uw)] {
                assert!((mw - uw).abs() > 2.0 || (mh - uh).abs() > 2.0, "{mw} by {mh} and {uw} by {uh}");
            }
        }
    }
}
