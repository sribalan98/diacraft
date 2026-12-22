//! What the ribbon tests ask that needs nothing private to a ribbon file: the controls whose captions are ours.

use crate::ribbon::spec::all_tabs;

/// The ids of controls whose caption is ours and not confirmed by the map, with the group each is in.
pub fn unconfirmed_captions() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut out = Vec::new();
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if !c.confirmed {
                    out.push((tab.label, group.id, c.id));
                }
            });
        }
    }
    out
}
