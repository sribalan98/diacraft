//! Kani harnesses for what a connector read from a file lacks of the two cells that make it routable ([`lack`]).

use super::*;
use crate::draw::obstacle::{MEMBERS, NEITHER, PLACEABLE};

/// [`lack`], for **every** two numbers and two formula flags: nothing is lacked exactly when `ObjType` holds a formula of its own or its byte holds flag 1, 2 or 4 (a
/// placement said already is kept); otherwise the `ObjType` given is the byte read with flag 2, so it always holds 2, never 1 or 4, and keeps a group's 8 and every other bit
/// it held; and `GlueType` 2 is given exactly where `GlueType` holds no formula of its own and reads no flags.
#[kani::proof]
fn a_connector_lacks_the_routable_flag_only_where_no_placement_is_said_and_then_keeps_every_flag_it_held() {
    let (obj_type, glue_type): (f64, f64) = (kani::any(), kani::any());
    let (obj_formula, glue_formula): (bool, bool) = (kani::any(), kani::any());
    let flags = flags_of(obj_type);
    let said = flags & (PLACEABLE | ROUTABLE | NEITHER) != 0;
    match lack(obj_type, obj_formula, glue_type, glue_formula) {
        None => {
            assert!(obj_formula || said);
        }
        Some(lacked) => {
            assert!(!obj_formula && !said);
            assert!(lacked.obj_type & ROUTABLE != 0);
            assert!(lacked.obj_type & (PLACEABLE | NEITHER) == 0);
            assert!(lacked.obj_type == flags | ROUTABLE);
            assert!(lacked.glue_type == (!glue_formula && flags_of(glue_type) == 0));
            kani::cover!(lacked.obj_type == ROUTABLE | MEMBERS, "a group's 8 is kept beside the 2 given");
            kani::cover!(lacked.glue_type, "dynamic glue given");
            kani::cover!(!lacked.glue_type & !glue_formula, "a GlueType that says something is kept");
            kani::cover!(!obj_type.is_finite(), "an ObjType that is no number reads no flags and is given 2");
        }
    }
    kani::cover!(!obj_formula & (flags == 4), "a shape that is neither keeps its 4");
}
