use super::*;

impl Selection {
    /// Keeps the selected masters that are among `listed`.
    fn retain_listed(&mut self, listed: &std::collections::HashSet<String>) {
        self.keys.retain(|k| listed.contains(k));
    }
}

/// Basic Shapes at three columns: the Quick Shapes (four) and, in their own rows, the other eight.
pub(super) fn grid() -> Grid {
    let mut grid = Grid::default();
    for row in [&["a", "b", "c"][..], &["d"], &["e", "f", "g"], &["h", "i", "j"], &["k", "l"]] {
        grid.row(row.iter().map(|s| (*s).to_owned()));
    }
    grid
}

#[test]
fn a_click_selects_one_ctrl_toggles_and_shift_adds_only_the_clicked() {
    let mut s = Selection::default();
    s.click("a", false, false);
    s.click("b", true, false);
    s.click("d", false, true);
    assert_eq!(s.keys(), ["a", "b", "d"], "Shift adds the clicked master and no range");
    s.click("d", false, true);
    assert_eq!(s.keys(), ["a", "b", "d"], "twice is once");
    s.click("b", true, false);
    assert_eq!(s.keys(), ["a", "d"]);
    s.click("c", false, false);
    assert_eq!(s.keys(), ["c"]);
    s.all(grid().keys().cloned());
    assert_eq!(s.keys().len(), 12);
    s.retain_listed(&["a".to_owned(), "l".to_owned(), "z".to_owned()].into_iter().collect());
    assert_eq!(s.keys(), ["a", "l"]);
    s.clear();
    assert!(s.keys().is_empty() && !s.contains("a"));
}
