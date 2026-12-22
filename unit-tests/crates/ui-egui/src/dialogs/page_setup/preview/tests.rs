use super::*;

fn setup(scale_x: f64, fit: bool, pages: (u32, u32), centre: bool, margins: f64) -> PrintSetup {
    PrintSetup {
        paper_kind: 1,
        orientation_code: 0,
        left: margins,
        right: margins,
        top: margins,
        bottom: margins,
        centre_x: centre,
        centre_y: centre,
        fit,
        pages_x: pages.0,
        pages_y: pages.1,
        scale_x,
        scale_y: scale_x,
        print_grid: false,
    }
}

#[test]
fn a_page_is_laid_on_its_sheets_as_printing_lays_it() {
    // 25.5 by 11 inches on upright Letter with no margins: three sheets across, one down.
    let p = plan((25.5, 11.0), (8.5, 11.0), &setup(1.0, false, (1, 1), false, 0.0)).unwrap();
    assert_eq!((p.across, p.down), (3, 1));
    // Letter on Letter with the root's quarter-inch margins: the page is the paper, so it takes one sheet, at the paper's corner.
    let p = plan((11.0, 8.5), (11.0, 8.5), &setup(1.0, false, (1, 1), false, 0.25)).unwrap();
    assert_eq!((p.across, p.down, p.at), (1, 1, (0.0, 0.0)));
    // A page wider than the paper steps by the paper less both margins: 21.5 inches is two sheets.
    let p = plan((21.5, 8.5), (11.0, 8.5), &setup(1.0, false, (1, 1), false, 0.25)).unwrap();
    assert_eq!((p.across, p.down), (2, 1));
    // Fit to one sheet: the page shrinks to the inside of the margins, and takes one sheet.
    let p = plan((22.0, 17.0), (11.0, 8.5), &setup(1.0, true, (1, 1), true, 0.25)).unwrap();
    assert_eq!((p.across, p.down), (1, 1));
    assert!((p.scale - 8.0 / 17.0).abs() < 1e-12, "{p:?}");
    // Half size: a page twice the paper takes one sheet.
    let p = plan((21.0, 16.0), (11.0, 8.5), &setup(0.5, false, (1, 1), false, 0.25)).unwrap();
    assert_eq!((p.across, p.down), (1, 1));
    // Centred between the paper's edges, not between the margins.
    let mut uneven = setup(1.0, false, (1, 1), true, 0.25);
    (uneven.left, uneven.centre_y) = (1.0, false);
    let p = plan((6.0, 4.0), (8.5, 11.0), &uneven).unwrap();
    assert_eq!(p.at, (1.25, 0.0));
}

#[test]
fn a_page_printing_refuses_has_no_plan() {
    assert_eq!(plan((11.0, 8.5), (11.0, 8.5), &setup(1.0, false, (1, 1), false, 6.0)), None, "margins that leave no room");
    assert_eq!(plan((10_000.0, 10_000.0), (8.5, 11.0), &setup(1.0, false, (1, 1), false, 0.25)), None, "more sheets than a page may take");
    assert_eq!(plan((0.0, 0.0), (8.5, 11.0), &setup(1.0, true, (1, 1), false, 0.25)), None, "a page with no size cannot be fitted");
    assert_eq!(plan((f64::NAN, 1.0), (8.5, 11.0), &setup(1.0, false, (1, 1), false, 0.25)), None);
}

#[test]
fn a_scale_command_gives_its_ratio() {
    assert_eq!(scale_ratio(&json!({"preset": "arch_1_4"})), Some(48.0));
    assert!(scale_ratio(&json!({"preset": "metric_1_25"})).is_some_and(|r| (r - 25.0).abs() < 1e-9));
    assert_eq!(scale_ratio(&json!({"paper": 1.0, "paper_unit": "in", "drawing": 10.0, "drawing_unit": "ft"})), Some(120.0));
    assert_eq!(scale_ratio(&json!({"preset": "nonsense"})), None);
    assert_eq!(scale_ratio(&json!({"paper": 0.0, "drawing": 1.0})), None);
    assert_eq!(scale_ratio(&json!({"paper": 1.0, "paper_unit": "parsec", "drawing": 1.0})), None);
}

#[test]
fn the_zoom_line_says_none_the_zoom_or_the_fit() {
    assert_eq!(zoom_words(None), "None");
    assert_eq!(zoom_words(Some(&setup(1.0, false, (1, 1), false, 0.25))), "None");
    assert_eq!(zoom_words(Some(&setup(0.75, false, (1, 1), false, 0.25))), "75% of normal size");
    assert_eq!(zoom_words(Some(&setup(1.0, true, (1, 1), false, 0.25))), "Fit to 1 sheet across by 1 down");
    assert_eq!(zoom_words(Some(&setup(1.0, true, (2, 3), false, 0.25))), "Fit to 2 sheets across by 3 down");
}
