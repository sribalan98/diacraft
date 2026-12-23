use diacraft_doc::Value;

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{all_masters, catalogue, find_master, master_shape};

#[test]
fn the_table_is_in_the_order_of_the_ids_and_every_row_names_a_one_dimensional_master_of_its_kind() {
    assert!(LINKS.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    for &(id, link) in LINKS {
        assert_eq!(of(id), Some(link), "{id}");
        let master = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        assert!(master.is_connector(), "{id}: one-dimensional");
        match link.frame {
            // A drop gives these to a routed line.
            Frame::Thick(_) | Frame::Level(_) => assert!(!master.is_fixed_1d(), "{id}: routed"),
            // A figure draws these itself.
            Frame::Raised(_) | Frame::Aimed | Frame::Drawn => assert!(master.is_fixed_1d(), "{id}: a figure"),
            Frame::Run | Frame::Rise(_) => {}
        }
    }
    assert_eq!(of("rectangle"), None);
}

/// A master whose shape says it is routable (`ObjType` 2) is a line that is routed, and so no figure that keeps the place it is given.
#[test]
fn no_master_that_says_it_is_routable_is_a_figure_that_is_not_routed() {
    catalogue::with_tables(|| {
        let mut routable = 0_usize;
        let mut fixed = Vec::new();
        for spec in all_masters() {
            let shape = master_shape(spec, Units::Metric);
            if shape.sheet.cell("ObjType").and_then(|c| c.value.as_ref()).and_then(Value::number) == Some(2.0) {
                routable += 1;
                if spec.is_fixed_1d() {
                    fixed.push(spec.id);
                }
            }
        }
        assert!(routable > 40, "{routable}");
        assert_eq!(fixed, Vec::<&str>::new());
    });
}
