use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A rule that runs out of work says how far down its targets it came, so that what was said of the targets after it can be kept: the test of the second target spends the last step.
#[test]
fn a_rule_that_runs_out_of_work_says_how_far_it_came() {
    let page = (1..=4).fold(PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20"), |page, id| page.shape(ShapeBuilder::new(id)));
    let doc = DocBuilder::new().page(1, page).build();
    let rule = Rule { id: 1, test: Arc::from("1+1>0"), ..Rule::default() };
    let targets = targets_of(&doc, 0);
    let all = expressions(&doc, &rule, &targets, 0, 1_000);
    assert_eq!((all.looked, all.full, all.stopped.is_none()), (4, false, true));
    let short = expressions(&doc, &rule, &targets, 0, all.used / 4 + 1);
    assert_eq!((short.looked, short.stopped.is_some()), (2, true));
}
