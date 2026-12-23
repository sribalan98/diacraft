use super::*;

use crate::insert::links::Row;

#[test]
fn what_is_no_zoom_stays_until_a_zoom_is_chosen() {
    let pages = vec!["Page-1".to_owned()];
    let row = |extra: &str| Row { extra_info: extra.to_owned(), ..Row::made() };
    // Not touched: the cell is kept, whatever it holds.
    for extra in ["x=41&y=7", "zoom=5000", "zoom=80"] {
        let mut kept = row(extra);
        TargetPicker::open(&kept, &pages).write_into(&mut kept, &pages);
        assert_eq!(kept.extra_info, extra, "{extra}");
        assert!(!kept.extra_info_changed, "{extra}");
    }
    // Default Zoom chosen takes a zoom away and leaves what is no zoom.
    for (extra, after) in [("zoom=80", ""), ("zoom=5000", ""), ("x=41&y=7", "x=41&y=7")] {
        let mut chosen = row(extra);
        let mut picker = TargetPicker::open(&chosen, &pages);
        (picker.zoom, picker.zoom_chosen) = (Zoom::Default, true);
        picker.write_into(&mut chosen, &pages);
        assert_eq!(chosen.extra_info, after, "{extra}");
    }
}
