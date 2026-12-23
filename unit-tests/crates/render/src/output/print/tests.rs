use super::*;

#[test]
fn the_papers_are_upright_unique_and_letter_is_the_fallback() {
    let mut kinds: Vec<u32> = PAPERS.iter().map(|p| p.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(kinds.len(), PAPERS.len(), "a code is listed twice");
    for p in PAPERS {
        assert!(p.width > 0.0 && p.width <= p.height, "{} is not held upright", p.name);
    }
    assert_eq!(paper(DEFAULT_PAPER), Some(&LETTER), "the literal fallback is the table's Letter");
    assert!((paper(9).map(|p| p.width).unwrap_or(0.0) - 8.2677).abs() < 1.0e-3, "A4 is 210 mm");
}

#[test]
fn page_setup_lists_letter_to_note_and_the_three_engineering_sheets() {
    let listed: Vec<u32> = listed_papers().map(|p| p.kind).collect();
    assert_eq!(listed, (1..=18).chain(24..=26).collect::<Vec<u32>>());
}

#[test]
fn b4_jis_is_257_by_364_mm() {
    let b4 = paper(12);
    assert_eq!(b4.map(|p| p.name), Some("B4 (JIS)"));
    let (width, height) = b4.map(|p| (p.width, p.height)).unwrap_or((0.0, 0.0));
    assert!((width - 257.0 / 25.4).abs() < 1.0e-9, "B4 (JIS) is 257 mm across, not {width}");
    assert!((height - 364.0 / 25.4).abs() < 1.0e-9, "B4 (JIS) is 364 mm high, not {height}");
}

#[test]
fn a_page_takes_as_many_tiles_as_its_width_needs_and_float_noise_takes_none() {
    let way = Way { sheet: 8.0, near: 0.0, far: 0.0 };
    assert_eq!([8.0, 8.000_000_1, 8.01, 0.3, f64::INFINITY].map(|n| way.sheets(n)), [1, 1, 2, 1, u64::MAX], "a sliver of 8 is noise");
}

#[test]
fn neighbouring_sheets_share_a_band_as_wide_as_both_margins() {
    let way = Way { sheet: 11.0, near: 0.25, far: 0.25 };
    assert_eq!((way.step(), way.covered(2)), (10.5, 21.5));
    assert_eq!([11.0, 11.01, 21.5, 22.0].map(|n| way.sheets(n)), [1, 2, 2, 3]);
    let walled = Way { sheet: 8.5, near: 5.0, far: 5.0 };
    assert_eq!(walled.sheets(1.0), u64::MAX, "margins that leave no step");
    assert_eq!(walled.usable(), Way { near: 0.0, far: 0.0, ..walled });
}

#[test]
fn a_panic_while_drawing_a_sheet_puts_the_paper_and_print_flags_back() {
    use crate::fault::{At, Holding, arm, disarm};
    use diacraft_color::Rgba;
    use diacraft_testkit::build::{DocBuilder, PageBuilder};

    disarm();
    let doc = DocBuilder::new()
        .page(1, PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "10").cell("PageScale", "1").cell("DrawingScale", "1"))
        .build();
    let sheet = plan_page(&doc, 1).expect("the page plans").sheets.first().cloned().expect("one sheet");
    let mut renderer = Renderer::new();
    let paper = Some(Rgba::rgb(1, 2, 3));
    renderer.set_paper(paper);
    renderer.print = true;
    arm(0, At::Page, Holding::Nothing);
    let r = renderer.render_sheet(&doc, &sheet, 40.0);
    disarm();
    assert_eq!(r.count(SkipKind::Recovered), 1, "{:?}", r.skipped);
    assert_eq!(renderer.paper(), paper, "the paper stays as the caller set it");
    assert!(renderer.print, "the print flag stays as the caller set it");
}
