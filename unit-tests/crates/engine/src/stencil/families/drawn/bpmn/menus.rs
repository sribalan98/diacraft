//! The menus of the BPMN masters whose rows hold a sort key, submenu by submenu (M11).

use super::*;

const LOOP: (&str, &[&str]) = ("Loop", &["None", "Standard", "Parallel Multi-Instance", "Sequential Multi-Instance"]);
const ACTIVITY_TYPE: (&str, &[&str]) = ("Activity Type", &["Task", "Collapsed Sub-Process"]);
const BOUNDARY: (&str, &[&str]) = ("Boundary", &["Default", "Call", "Event", "Transaction"]);

const EVENT_TYPE: (&str, &[&str]) =
    ("Event Type", &["Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)", "Intermediate (Throwing)", "End"]);

/// M11, the menu of an activity while it is a task.
pub(super) const TASK: &Menu = &[
    LOOP,
    ("Task Type", &["None", "Service", "Receive", "Send", "Instantiating Receive", "Manual", "Business Rule", "User", "Script"]),
    ("Compensation", &[]),
    ("Call", &[]),
    ACTIVITY_TYPE,
];

/// M11, the menu of an activity while it is a collapsed sub-process.
pub(super) const SUB_PROCESS: &Menu = &[LOOP, ("Ad-Hoc", &[]), ("Compensation", &[]), BOUNDARY, ACTIVITY_TYPE];

/// The menu of each master as M11 gives it. The Call Activity, which is DiaCraft's own, has a Sub-Process's rows and so its menu.
const MENUS: [(&str, &Menu); 9] = [
    ("bpmn.task", TASK),
    (
        "bpmn.gateway",
        &[(
            "Gateway Type",
            &[
                "Exclusive Data",
                "Exclusive Data (with Marker)",
                "Exclusive Event",
                "Exclusive Event (Instantiate)",
                "Parallel Event (Instantiate)",
                "Inclusive",
                "Parallel",
                "Complex",
            ],
        )],
    ),
    (
        "bpmn.start-event",
        &[
            EVENT_TYPE,
            (
                "Trigger/Result",
                &["None", "Message", "Timer", "Error", "Compensation", "Conditional", "Signal", "Multiple", "Escalation", "Parallel Multiple"],
            ),
        ],
    ),
    (
        "bpmn.end-event",
        &[EVENT_TYPE, ("Trigger/Result", &["None", "Message", "Error", "Cancel", "Compensation", "Signal", "Terminate", "Multiple", "Escalation"])],
    ),
    (
        "bpmn.intermediate-event",
        &[
            EVENT_TYPE,
            (
                "Trigger/Result",
                &[
                    "None",
                    "Message",
                    "Timer",
                    "Error",
                    "Cancel",
                    "Compensation",
                    "Conditional",
                    "Link",
                    "Signal",
                    "Multiple",
                    "Escalation",
                    "Parallel Multiple",
                ],
            ),
        ],
    ),
    ("bpmn.sub-process", SUB_PROCESS),
    ("bpmn.expanded-sub-process", &[LOOP, ("Ad-Hoc", &[]), ("Compensation", &[]), BOUNDARY]),
    ("bpmn.call-activity", SUB_PROCESS),
    ("bpmn.text-annotation", &[("Orientation", &["Top", "Bottom", "Left", "Right", "Automatic"]), ("Resize with Text", &[])]),
];

/// A shape's own menu: each item with the labels of its submenu.
pub(super) type Menu = [(&'static str, &'static [&'static str])];

/// The menu of the shape `id` on the first page.
pub(super) fn menu(s: &Session, id: u32) -> Vec<(String, Vec<String>)> {
    let items = draw::actions::menu(s.document().unwrap(), first_page(s), id).unwrap();
    items.into_iter().map(|item| (item.label, item.submenu.into_iter().map(|child| child.label).collect())).collect()
}

/// `menu` as [`menu`] answers it.
pub(super) fn listed(menu: &Menu) -> Vec<(String, Vec<String>)> {
    menu.iter().map(|(label, inside)| ((*label).to_owned(), inside.iter().map(|child| (*child).to_owned()).collect())).collect()
}

#[test]
fn each_master_with_sort_keys_offers_the_menu_of_its_specification() {
    for (id, want) in MENUS {
        let (s, shape) = one(id);
        assert_eq!(menu(&s, shape), listed(want), "{id}");
    }
}

/// The keys are cells of the master, so a saved drawing has the same menus when it is opened.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's menu index is below the few short menus, exact in f64")]
fn the_menus_are_the_same_after_a_save() {
    let menus = |s: &Session| -> Vec<_> { s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| menu(s, shape.id)).collect() };
    let mut s = session();
    for (at, (id, _)) in MENUS.iter().enumerate() {
        drop_at(&mut s, id, (1.0 + at as f64, 4.0));
    }
    let before = menus(&s);
    assert_eq!(before.len(), MENUS.len());
    let dir = crate::stencil::flowchart_tests::Dir::new();
    for name in ["menus.diacraft", "menus.vsdx", "menus.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(menus(&again), before, "{name}");
    }
}
