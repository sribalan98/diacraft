//! The read-back checks of the paragraphs, geometry elements and page edits a save wrote.

use super::*;

fn pages_plan(ops: Vec<styling::stylemap::Op>) -> crate::write::splice::styles::pages::PagesPlan {
    crate::write::splice::styles::pages::PagesPlan {
        plans: vec![crate::write::splice::styles::pages::PagePlan {
            scan_page: Some(0),
            made_page: 0,
            master: "M0".to_owned(),
            layout: "L0".to_owned(),
            split: None,
            ops,
        }],
        ..Default::default()
    }
}

fn page_op(local: &'static str, val: styling::stylemap::Val) -> styling::stylemap::Op {
    styling::stylemap::Op { prop: 3, ns: Ns::Fo, local, val }
}

fn added_plan(made: usize, master: &str) -> crate::write::splice::styles::pages::PagesPlan {
    crate::write::splice::styles::pages::PagesPlan { new_masters: HashMap::from([(0, (made, master.to_owned()))]), ..Default::default() }
}

/// The paragraphs: the one written reads back, and is counted; another text is refused.
pub(super) fn the_paragraphs_read_back(bytes: &[u8], limits: &Limits) {
    let texts = |paras: Vec<(usize, String)>| [(PartKind::Content, out_of(vec![(0, 1, paras)], Vec::new()))];
    let mut work = WriteWork::default();
    assert!(check_made_texts(bytes, false, &texts(vec![(0, "hello".to_owned())]), limits, &mut work).is_ok());
    assert_eq!(work.checked_paragraphs, 1, "the paragraph was read back");
    assert!(
        why(check_made_texts(bytes, false, &texts(vec![(0, "bye".to_owned())]), limits, &mut WriteWork::default()))
            .contains("as the text the model has")
    );
    assert!(why(check_made_texts(bytes, false, &texts(vec![(3, "x".to_owned())]), limits, &mut WriteWork::default())).contains("not in the part"));
}

/// The geometry element: the attributes written are on it; one that is not is refused.
pub(super) fn the_geometry_element_attributes_are_read_back(bytes: &[u8], limits: &Limits) {
    let kids = |attrs: Vec<(Ns, &'static str)>| [(PartKind::Content, out_of(Vec::new(), vec![(0, 1, attrs)]))];
    let mut work = WriteWork::default();
    assert!(check_made_kids(bytes, false, &kids(vec![(Ns::Svg, "viewBox"), (Ns::Draw, "enhanced-path")]), limits, &mut work).is_ok());
    assert_eq!(work.checked_outlines, 1, "the geometry element was read back");
    assert!(why(check_made_kids(bytes, false, &kids(vec![(Ns::Draw, "modifiers")]), limits, &mut WriteWork::default())).contains("not on its tag"));
}

/// The page edits: the attribute written into the layout is on it; one that is not is refused, and what was taken out is not asked for.
pub(super) fn the_page_edits_are_read_back(styles: &str, content: &str, limits: &Limits) -> crate::write::splice::styles::pages::PagesPlan {
    let width = pages_plan(vec![page_op("page-width", styling::stylemap::Val::Text("1cm".to_owned()))]);
    assert!(check_pages(&bytes_for_pages(styles, content), false, &width, limits, &mut WriteWork::default()).is_ok());
    let height = pages_plan(vec![page_op("page-height", styling::stylemap::Val::Text("2cm".to_owned()))]);
    assert!(why(check_pages(&bytes_for_pages(styles, content), false, &height, limits, &mut WriteWork::default())).contains("not on its tag"));
    let removed = pages_plan(vec![page_op("page-height", styling::stylemap::Val::Remove)]);
    assert!(check_pages(&bytes_for_pages(styles, content), false, &removed, limits, &mut WriteWork::default()).is_ok());
    width
}

/// A master page that should be gone and is not.
pub(super) fn a_master_page_that_should_be_gone_and_is_not_is_refused(
    styles: &str,
    content: &str,
    limits: &Limits,
    width: &crate::write::splice::styles::pages::PagesPlan,
) {
    let unnamed = crate::write::splice::styles::pages::PagesPlan { unnamed_masters: vec![(0, "M0".to_owned())], ..width.clone() };
    assert!(
        why(check_pages(&bytes_for_pages(styles, content), false, &unnamed, limits, &mut WriteWork::default()))
            .contains("no page names is still there")
    );
}

/// A page the save added (no test made these two refusals fire): it is in the part made, names the master page it was written with, and that master
/// page is in `styles.xml`.
pub(super) fn a_page_the_save_added_is_checked(styles: &str, content: &str, limits: &Limits) -> u64 {
    let mut work = WriteWork::default();
    assert!(check_pages(&bytes_for_pages(styles, content), false, &added_plan(0, "M0"), limits, &mut work).is_ok());
    assert_eq!(work.page_steps, 1, "each page added is one step");
    assert!(
        why(check_pages(&bytes_for_pages(styles, content), false, &added_plan(0, "M9"), limits, &mut WriteWork::default()))
            .contains("a page that was added does not name the master page it was written to")
    );
    assert!(
        why(check_pages(&bytes_for_pages(styles, content), false, &added_plan(7, "M0"), limits, &mut WriteWork::default()))
            .contains("a page that was added is not in the part made")
    );
    let ghost = content.replace("M0", "Ghost");
    assert!(
        why(check_pages(&bytes_for_pages(styles, &ghost), false, &added_plan(0, "Ghost"), limits, &mut WriteWork::default()))
            .contains("a master page a new page names is not there")
    );
    work.steps_used()
}

/// A cap one under the steps of that save (the scan's and the page's) refuses at the step the pages added are counted in.
pub(super) fn a_cap_one_under_the_steps_refuses(styles: &str, content: &str, limits: &Limits, steps: u64) {
    let mut tight = WriteWork { step_cap: steps - 1, ..WriteWork::default() };
    let refused = check_pages(&bytes_for_pages(styles, content), false, &added_plan(0, "M0"), limits, &mut tight);
    assert!(limit(refused.clone()).is_some_and(|(what, _)| what.contains("steps")), "the pages added are counted against the cap: {refused:?}");
}
