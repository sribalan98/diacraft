use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::canvas::render_worker::Drawer;

/// A drawer that meets a bug on every sheet.
struct Fails;

impl Drawer for Fails {
    fn draw(&mut self, _: &Job) -> diacraft_render::Rendered {
        panic!("a sheet that cannot be drawn")
    }
}

/// A sheet whose drawing fails is said to have no picture, and is not asked for again in each frame after it: nothing about it has changed, and the answer wakes the window, so the window
/// would draw the sheet that fails for as long as the Print page is open.
#[test]
fn a_sheet_that_cannot_be_drawn_is_not_asked_for_again_until_something_changes() {
    let ctx = Context::default();
    let doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5")).build();
    let plan = diacraft_engine::print::plan(&doc, diacraft_engine::print::Pages::One(1)).unwrap();
    let (_, sheet) = plan.sheet(0).unwrap();
    let mut preview =
        Preview { make: None, worker: Some(RenderWorker::inline(Box::new(|| Box::new(Fails)))), ..Preview::with_drawer(bundled_drawer()) };
    for _ in 0..5 {
        preview.want(&ctx, &doc, (1, 1, 1, 1), 0, sheet, (24.0, PrintColor::Color));
        preview.poll(&ctx);
    }
    assert!(preview.lost().is_some(), "the page says why there is no picture");
    assert_eq!(preview.requested, 1, "five frames asked for the same sheet that cannot be drawn");
    preview.want(&ctx, &doc, (1, 2, 1, 1), 0, sheet, (24.0, PrintColor::Color));
    assert_eq!(preview.requested, 2, "a drawing that changed is asked for");
}

/// A newer request stops the sheet being drawn. One for the same sheet at a later moment does not: a sheet that takes longer to draw than its clock takes to move would
/// never be shown. It is drawn to its end and shown, and stays on view while the one that tells the new moment is drawn.
#[test]
fn a_sheet_being_drawn_is_finished_and_shown_when_only_its_clock_has_moved() {
    let ctx = Context::default();
    let doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5")).build();
    let plan = diacraft_engine::print::plan(&doc, diacraft_engine::print::Pages::One(1)).unwrap();
    let (_, sheet) = plan.sheet(0).unwrap();
    let mut preview = Preview::inline_bundled();
    let want = |preview: &mut Preview, revision: u64, clock: u64| {
        preview.want(&ctx, &doc, (1, revision, 1, clock), 0, sheet, (24.0, PrintColor::Color));
    };
    let on_view = |preview: &Preview| preview.shown_for(1, 1, 0).map(|shown| (shown.key.revision, shown.key.clock));
    want(&mut preview, 1, 1);
    want(&mut preview, 1, 2);
    assert_eq!((preview.requested, on_view(&preview)), (1, None), "the one on its way is let finish");
    preview.poll(&ctx);
    assert_eq!((preview.received, on_view(&preview)), (1, Some((1, 1))), "and is shown");
    want(&mut preview, 1, 2);
    assert_eq!((preview.requested, on_view(&preview)), (2, Some((1, 1))), "then the new moment is asked for, the old one still on view");
    preview.poll(&ctx);
    assert_eq!((preview.received, on_view(&preview)), (2, Some((1, 2))));
    // An edit stops the sheet being drawn, as before.
    want(&mut preview, 1, 3);
    want(&mut preview, 2, 3);
    assert_eq!(preview.requested, 4, "an edit is asked for at once");
    preview.poll(&ctx);
    assert_eq!((preview.received, on_view(&preview)), (3, Some((2, 3))));
}

#[test]
fn a_sheet_is_drawn_at_the_least_resolution_that_serves_its_size_on_the_screen() {
    // Letter sideways, 11 inches across: 528 points at 1 pixel to the point is 48 to the inch; 600 points needs 72.
    assert_eq!(resolution(528.0, 1.0, (11.0, 8.5), 8192.0), 48.0);
    assert_eq!(resolution(600.0, 1.0, (11.0, 8.5), 8192.0), 72.0);
    assert_eq!(resolution(600.0, 2.0, (11.0, 8.5), 8192.0), 144.0, "a screen of twice the pixels");
    assert_eq!(resolution(1.0, 1.0, (11.0, 8.5), 8192.0), 24.0, "never below the least");
}

#[test]
fn a_resolution_is_held_to_the_longest_side_a_picture_may_have() {
    // A 44 inch sheet at 4096 pixels is 93 to the inch: 72 is the most of the list that does it.
    assert_eq!(resolution(100_000.0, 2.0, (34.0, 44.0), 8192.0), 72.0);
    // A graphics back end that takes 2048 pixels a side: 46 to the inch for a 44 inch sheet, and 36 is the most of the list that does it.
    assert_eq!(resolution(100_000.0, 2.0, (34.0, 44.0), 2048.0), 36.0);
    assert_eq!(resolution(f64::NAN, 1.0, (11.0, 8.5), 8192.0), 24.0, "numbers that are not numbers ask for the least");
    assert_eq!(resolution(500.0, 1.0, (0.0, 0.0), f64::NAN), 384.0, "a sheet with no size is drawn at what the screen asks");
}
