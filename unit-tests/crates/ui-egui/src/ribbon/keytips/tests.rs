use super::*;
use crate::ribbon::spec::{Group, TabContext, all_tabs, visible_tabs};

/// The first level's keys that DiaCraft has no control for, so that no key of its own takes them (the first level's table).
const RESERVED_FIRST: [&str; 1] = ["JP"];
/// The keys another release channel of the reference gives to a Home group DiaCraft has not.
const RESERVED_HOME: [&str; 2] = ["AZ", "AQ"];
/// The File view's boxes of the reference with no DiaCraft entry.
const RESERVED_FILE: [&str; 2] = ["C", "Z"];
/// The reference's keys on the two tabs whose solutions DiaCraft does not have all the controls of.
const RESERVED_ORG_CHART: [&str; 6] = ["SP", "J", "K", "F", "G", "SH"];
const RESERVED_CROSS_FUNCTIONAL: [&str; 2] = ["B", "Y2"];

/// The keys that break: two equal ones, or one that is the start of another.
fn collisions(keys: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, a) in keys.iter().enumerate() {
        for b in keys.iter().skip(i + 1) {
            if a.starts_with(b) || b.starts_with(a) {
                out.push(((*a).to_owned(), (*b).to_owned()));
            }
        }
    }
    out
}

fn assert_well_formed(keys: &[&str], level: &str) {
    for key in keys {
        let ok = (1..=2).contains(&key.len()) && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        assert!(ok, "{level}: {key:?} is one or two upper-case letters or digits");
    }
    assert_eq!(collisions(keys), Vec::new(), "{level}: no two keys equal and none the start of another");
}

#[test]
fn a_collision_is_an_equal_key_or_a_key_that_starts_another() {
    assert_eq!(collisions(&["A", "AB", "C", "C", "DE", "DF"]).len(), 2);
}

/// The first level in every combination of the tabs that show only sometimes.
#[test]
fn no_first_level_holds_two_keys_that_collide() {
    for bits in 0..32u8 {
        let flag = |n: u8| bits & (1 << n) != 0;
        let cx = TabContext { developer: flag(0), org_chart: flag(1), container: flag(2), swimlane: flag(3), sheet: flag(4) };
        let mut keys: Vec<&str> = vec![FILE_KEY];
        keys.extend(visible_tabs(cx).iter().map(|t| t.key).filter(|k| !k.is_empty()));
        keys.extend(CHROME.iter().map(|c| c.key));
        keys.extend(RESERVED_FIRST);
        assert_well_formed(&keys, &format!("first level {cx:?}"));
    }
}

/// The tabs' keys: the contextual JC and JS start with J; the Org Chart and Cross-Functional Flowchart tabs take the single letters O and S.
#[test]
fn the_first_level_keys_of_the_contextual_tabs_are_the_specs() {
    let all = TabContext { developer: true, org_chart: true, container: true, swimlane: true, sheet: true };
    let keys: Vec<(&str, &str)> = visible_tabs(all).iter().map(|t| (t.label, t.key)).collect();
    assert_eq!(
        keys,
        [
            ("Home", "H"),
            ("Insert", "N"),
            ("Draw", "JI"),
            ("Design", "G"),
            ("Data", "A"),
            ("Process", "P"),
            ("Review", "R"),
            ("View", "W"),
            ("Developer", "L"),
            ("Org Chart", "O"),
            ("Help", "E"),
            ("Cross-Functional Flowchart", "S"),
            ("Container Format", "JC"),
            ("ShapeSheet Design", "JS"),
        ]
    );
}

/// The three controls at the right end of the first level, none of which does anything yet, so each box is greyed.
#[test]
fn the_right_end_of_the_first_level_is_the_specs() {
    let end: Vec<(&str, &str, bool)> = CHROME.iter().filter(|c| c.key.starts_with('Z')).map(|c| (c.key, c.element, c.ready)).collect();
    assert_eq!(end, [("ZP", "titlebar.account", false), ("ZR", "ribbon.collapse", false), ("ZS", "tab_end.Share", false)]);
}

/// The File view's keys, the account's G among them, with the reference's keys that DiaCraft has no entry for.
#[test]
fn the_file_views_keys_do_not_collide() {
    let rail = crate::backstage::rail_keys();
    let mut keys: Vec<&str> = rail.iter().map(|(_, k)| *k).filter(|k| !k.is_empty()).collect();
    assert_eq!(FILE_CHROME.iter().map(|c| (c.key, c.element, c.ready)).collect::<Vec<_>>(), [("G", "titlebar.account", false)]);
    keys.extend(FILE_CHROME.iter().map(|c| c.key));
    keys.extend(RESERVED_FILE);
    assert_well_formed(&keys, "File view");
    assert_eq!(
        rail,
        [
            ("Home", "H"),
            ("New", "N"),
            ("Open", "O"),
            ("Info", "I"),
            ("Save", "S"),
            ("Save As", "A"),
            ("Print", "P"),
            ("Export", "E"),
            // Recover Drawings, the desktop's own entry: no spec row gives it a key.
            #[cfg(not(target_arch = "wasm32"))]
            ("Recover", ""),
            ("Account", "D"),
            ("About", "B"),
            ("Feedback", ""),
            ("Options", "T"),
        ]
    );
}

/// Every control of a group, its launcher too, the items of its menus apart.
fn group_controls(group: &'static Group) -> Vec<&'static Ctl> {
    group.top_level().into_iter().chain(group.launcher.iter()).collect()
}

/// The controls of the File view's pages carry the keys of the spec's tables.
#[test]
fn the_file_pages_controls_carry_the_keys_of_their_rows() {
    assert_eq!(NEW_TILES, [("backstage.tile.blank", "D"), ("backstage.tile.template.basic_diagram", "L")]);
    assert_eq!(NEW_SEARCH, [("backstage.template.search", "S", true), ("backstage.template.search_button", "G", false)]);
    assert_eq!(MORE_TILE_KEYS, ["M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8"]);
    assert_eq!(OPEN_KEYS, [("open.place.Recent", "R"), ("open.place.ThisPC", "C"), ("open.place.Browse", "O"), ("open.tab.Drawings", "Y1")]);
    assert_eq!(RECENT_KEYS, ["Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9"]);
    assert_eq!(
        PRINT_KEYS.map(|(element, key, _)| (element, key)),
        [
            ("print.start", "P"),
            ("print.copies", "N"),
            ("print.printer", "I"),
            ("print.from", "H"),
            ("print.to", "J"),
            ("print.collate", "C"),
            ("print.page_setup", "G"),
            ("print.headerFooter", "E"),
            ("print.fit", "W"),
        ]
    );
}

/// No page of the File view holds two keys that collide, the reference's keys DiaCraft has no control for among them.
#[test]
fn no_file_page_holds_two_keys_that_collide() {
    const RESERVED_NEW: [&str; 3] = ["Y1", "Y2", "Y3"];
    const RESERVED_OPEN: [&str; 7] = ["A", "Y2", "K", "S1", "S2", "S3", "S4"];
    const RESERVED_PRINT: [&str; 9] = ["R", "A", "T", "O", "L", "Z", "V", "X", "Y1"];
    let new: Vec<&str> =
        NEW_SEARCH.iter().map(|(_, key, _)| *key).chain(NEW_TILES.iter().map(|(_, key)| *key)).chain(MORE_TILE_KEYS).chain(RESERVED_NEW).collect();
    assert_well_formed(&new, "the New page");
    let open: Vec<&str> = OPEN_KEYS.iter().map(|(_, key)| *key).chain(RECENT_KEYS).chain(RESERVED_OPEN).collect();
    assert_well_formed(&open, "the Open page");
    let print: Vec<&str> = PRINT_KEYS.iter().map(|(_, key, _)| *key).chain(RESERVED_PRINT).collect();
    assert_well_formed(&print, "the Print page");
}

/// Each tab's controls with its groups' keys, counting the keys of the reference's that DiaCraft has no control for.
#[test]
fn no_tab_holds_two_keys_that_collide_with_its_groups_keys() {
    for tab in all_tabs() {
        let mut keys: Vec<&str> = tab.groups.iter().flat_map(group_controls).map(|c| c.key).chain(tab.groups.iter().map(|g| g.key)).collect();
        keys.retain(|k| !k.is_empty());
        match tab.label {
            "Home" => keys.extend(RESERVED_HOME),
            "Org Chart" => keys.extend(RESERVED_ORG_CHART),
            "Cross-Functional Flowchart" => keys.extend(RESERVED_CROSS_FUNCTIONAL),
            _ => {}
        }
        assert_well_formed(&keys, tab.label);
    }
}

/// Every menu the ribbon has but Developer's, which shows no boxes: the control or row that opens it, a sub-menu's too.
fn all_menus() -> Vec<&'static Ctl> {
    fn add(ctl: &'static Ctl, out: &mut Vec<&'static Ctl>) {
        if !ctl.items.is_empty() || ctl.palette.is_some() {
            out.push(ctl);
        }
        for item in ctl.items {
            add(item, out);
        }
    }
    let mut out = Vec::new();
    for tab in all_tabs().into_iter().filter(|t| t.label != spec::DEVELOPER_TAB) {
        for group in tab.groups {
            for ctl in group_controls(group) {
                add(ctl, &mut out);
            }
        }
    }
    out
}

/// Each row of each menu carries exactly the key of its row in the spec's table, a row the table does not name none, and each palette its rows' keys.
#[test]
fn each_menu_item_carries_the_key_of_its_row() {
    let menus = all_menus();
    let mut named = Vec::new();
    for menu in &menus {
        let rows = spec_rows::MENUS.iter().find(|(id, _)| *id == menu.id).map_or(&[][..], |(_, rows)| *rows);
        for item in menu.items {
            let want = rows.iter().find(|(id, _)| *id == item.id).map_or("", |(_, key)| *key);
            assert_eq!(item.key, want, "{} {}", menu.id, item.id);
            named.push((menu.id, item.id));
        }
        let keys: Vec<&str> = menu.palette.map_or_else(Vec::new, |p| palette_rows(p).into_iter().map(|(_, key)| key).collect());
        let want = spec_rows::PALETTES.iter().find(|(id, _)| *id == menu.id).map_or(&[][..], |(_, keys)| *keys);
        assert_eq!(keys, want, "{}'s palette", menu.id);
    }
    for (menu, rows) in spec_rows::MENUS {
        for (item, _) in *rows {
            assert!(named.contains(&(*menu, *item)), "the table's row {menu} {item} is no row of a menu");
        }
    }
    for (menu, _) in spec_rows::PALETTES {
        assert!(menus.iter().any(|m| m.id == *menu && m.palette.is_some()), "{menu} has no palette");
    }
}

/// No open menu or sub-menu holds two keys that collide, its palette's keys and the reference's keys it has no row for among them.
#[test]
fn no_open_menu_holds_two_keys_that_collide() {
    fn reserved(id: &str) -> Vec<&'static str> {
        spec_rows::RESERVED_MENUS.iter().filter(|(menu, _)| *menu == id).flat_map(|(_, keys)| keys.iter().copied()).collect()
    }
    for menu in all_menus() {
        let mut keys: Vec<&str> = menu.items.iter().map(|i| i.key).filter(|k| !k.is_empty()).collect();
        keys.extend(menu.palette.into_iter().flat_map(palette_rows).map(|(_, key)| key));
        keys.extend(reserved(menu.id));
        assert_well_formed(&keys, menu.id);
    }
    // A menu with no row yet keeps the reference's keys apart all the same.
    for (menu, keys) in spec_rows::RESERVED_MENUS {
        assert_well_formed(keys, menu);
    }
}

/// Each tab's controls carry exactly the keys of the spec's tables, a group its fold key, and an `unknown` row none.
#[test]
fn each_control_carries_the_key_of_its_row() {
    assert_eq!(all_tabs().len(), spec_rows::TABS.len(), "a table for every tab");
    for (label, groups) in spec_rows::TABS {
        let tab = spec::tab_by_label(label).unwrap_or_else(|| panic!("the {label} tab"));
        assert_eq!(tab.groups.iter().map(|g| g.label).collect::<Vec<_>>(), groups.iter().map(|(c, ..)| *c).collect::<Vec<_>>(), "{label}'s groups");
        for (group, (caption, key, rows)) in tab.groups.iter().zip(*groups) {
            assert_eq!(group.key, *key, "{label} {caption}: the key of the folded group");
            let mut got: Vec<String> = group_controls(group).iter().map(|c| format!("{} {}", c.id, c.key)).collect();
            let mut want: Vec<String> = rows.iter().map(|(id, key)| format!("{id} {key}")).collect();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want, "{label} {caption}");
        }
    }
}

/// The spot checks.
#[test]
fn the_spot_checks_of_the_spec_hold() {
    let key = |tab: &str, id: &str| {
        let tab = spec::tab_by_label(tab).expect("the tab");
        tab.groups.iter().flat_map(group_controls).find(|c| c.id == id).map(|c| c.key)
    };
    assert_eq!(key("Home", "FontSize"), Some("FS"));
    assert_eq!(key("Home", "FontDialog"), Some("FN"));
    assert_eq!(key("Design", "PageSetupPageDialog"), Some("SB"));
    assert_eq!(key("ShapeSheet Design", "ShapeSheetInsertRow"), Some("N"));
    assert_eq!(key("ShapeSheet Design", "ShapeSheetDeleteRow"), Some("C"));
    assert_eq!(key("Insert", "BlankPageInsertMenu"), Some("N1"));
    assert_eq!(key("Insert", "IconInsertFromFile"), Some("NS"));
    assert_eq!(key("Org Chart", "OrgChartFitToPage"), Some("B"));
    assert_eq!(key("Org Chart", "OrgChartArrangeSubordinates"), Some("LA"));
    assert_eq!(key("Org Chart", "OrgChartCardStyles"), Some("C"));
    assert_eq!(key("Cross-Functional Flowchart", "InsertSwimlane"), Some("Y1"));
    let workflow = spec::tab_by_label("Process").expect("Process").groups.iter().find(|g| g.label == "SharePoint Workflow");
    assert_eq!(workflow.map(|g| g.key), Some("ZW"));
    let row =
        |menu: &str, item: &str| all_menus().into_iter().find(|m| m.id == menu).and_then(|m| m.items.iter().find(|i| i.id == item)).map(|i| i.key);
    assert_eq!(row("PasteMenu", "PasteDuplicate"), Some("L"));
    assert_eq!(row("LineColorGallery", "LineWeightGallery"), Some("W"));
    assert_eq!(row("LineArrowsGallery", "DecorativeBeginMenu"), Some("DB"));
    assert_eq!(row("ObjectEffectSoftEdgesGallery", "SoftEdgesMoreOptions"), Some("S"));
}

fn screen() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))
}

fn apart_and_inside(boxes: &[Rect]) {
    for (i, a) in boxes.iter().enumerate() {
        assert!(screen().contains_rect(*a), "{a:?} is inside the window");
        for b in boxes.iter().skip(i + 1) {
            assert!(!covers(*a, *b), "{a:?} and {b:?} do not cover each other");
        }
    }
}

#[test]
fn a_box_that_wants_a_free_place_keeps_it() {
    let want = Rect::from_min_size(pos2(20.0, 20.0), vec2(15.0, 15.0));
    assert_eq!(arrange(&[want], screen()), [want]);
}

#[test]
fn boxes_that_want_one_place_do_not_cover_each_other() {
    let want = Rect::from_min_size(pos2(50.0, 40.0), vec2(20.0, 15.0));
    let placed = arrange(&[want; 12], screen());
    assert_eq!(placed.len(), 12);
    apart_and_inside(&placed);
}

#[test]
fn a_box_past_an_edge_moves_inward() {
    let outside = [
        Rect::from_min_size(pos2(-8.0, -8.0), vec2(15.0, 15.0)),
        Rect::from_min_size(pos2(195.0, 95.0), vec2(15.0, 15.0)),
        Rect::from_min_size(pos2(196.0, 96.0), vec2(15.0, 15.0)),
    ];
    apart_and_inside(&arrange(&outside, screen()));
}

#[test]
fn a_window_too_small_for_its_boxes_still_places_each_once() {
    let tiny = Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0));
    let want = Rect::from_min_size(pos2(0.0, 0.0), vec2(15.0, 15.0));
    assert_eq!(arrange(&[want; 4], tiny).len(), 4);
}

#[test]
fn each_spot_places_its_box_where_the_rule_says() {
    let size = vec2(15.0, 15.0);
    let large = Rect::from_min_size(pos2(10.0, 40.0), vec2(44.0, 70.0));
    let b = desired(large, size, Spot::Button);
    assert_eq!((b.center().x, b.max.y), (large.center().x, large.max.y + LARGE_DROP));
    let labelled = Rect::from_min_size(pos2(10.0, 40.0), vec2(80.0, 23.0));
    let b = desired(labelled, size, Spot::Button);
    assert_eq!((b.center().x, b.min.y), (labelled.min.x + ICON_MIDDLE, labelled.center().y));
    let square = Rect::from_min_size(pos2(10.0, 40.0), vec2(24.0, 23.0));
    assert_eq!(desired(square, size, Spot::Button).center().x, square.center().x);
    for spot in [Spot::Tab, Spot::Under] {
        assert_eq!(desired(labelled, size, spot).center(), pos2(labelled.center().x, labelled.max.y));
    }
}
