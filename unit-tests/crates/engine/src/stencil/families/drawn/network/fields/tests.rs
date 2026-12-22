use super::*;

/// The names of the rows a device of `groups` holds.
fn names<const N: usize>(groups: Groups) -> Vec<&'static str> {
    data::<N>("Kind", groups).iter().map(|r| r.row).collect()
}

#[test]
fn each_groups_count_is_the_rows_it_holds_each_row_once_and_only_the_network_name_starts_filled() {
    for (groups, rows) in [
        (Groups::Equipment, names::<9>(Groups::Equipment)),
        (Groups::Networked, names::<17>(Groups::Networked)),
        (Groups::Backbone, names::<18>(Groups::Backbone)),
        (Groups::Computer, names::<22>(Groups::Computer)),
    ] {
        assert_eq!(rows.len(), groups.count(), "{groups:?}");
        let held: Vec<&str> = (0..ROWS.len()).filter(|&at| groups.holds(at)).map(|at| ROWS[at].row).collect();
        assert_eq!(rows, held, "{groups:?}: the rows it holds, in the table's order");
        let mut once = rows.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), rows.len(), "{groups:?}: no row twice");
    }
    // Every row starts empty but `NetworkName`, which starts as the kind the master gives.
    let filled: Vec<(&str, &str)> = data::<22>("Kind", Groups::Computer).iter().filter(|r| !r.value.is_empty()).map(|r| (r.row, r.value)).collect();
    assert_eq!(filled, [("NetworkName", "Kind")]);
    // A group that holds no network rows has no label of fields: the firewall's text is plain.
    assert!(!Groups::Equipment.labelled() && Groups::Networked.labelled() && Groups::Backbone.labelled() && Groups::Computer.labelled());
    assert_eq!(names::<18>(Groups::Backbone).last().copied(), Some("Department"));
    assert!(!names::<17>(Groups::Networked).contains(&"Department") && !names::<9>(Groups::Equipment).contains(&"NetworkName"));
}
