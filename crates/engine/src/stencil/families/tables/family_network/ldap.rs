//! **LDAP Objects**: a directory entry is a 5 mm badge with its class's name below it, five connection points (four on some), a
//! Reposition Text handle and the hidden `User` rows that name its class and lay the tree out (M12). DiaCraft lays an entry out with its own tree layout, not by those rows.
//!
//! * Our rule: besides the rows the spec records, an entry holds `User.ObjectClass`, the name of the object
//!   class of the LDAP standards it stands for (RFC 4519, RFC 2256, RFC 2798): `country` for Country / Region, `inetOrgPerson` for inetOrg Person. Unknown and Generic object stand for
//!   no class and hold it empty. `ClassGUID` is the master's own identity; the model, document and parent GUIDs a drawing of the reference app fills in are left empty.

use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, Value};

use super::kit::{Fr, arc, oval, poly, rect, run, strokes};
use super::pictures::{Mark, badge};
use super::put;
use crate::stencil::MasterSpec;
use crate::stencil::family_general::figure::Pen;

/// The object class of the LDAP standards that the master `local` stands for, or `""`.
pub(in crate::stencil) fn object_class(local: &str) -> &'static str {
    match local {
        "country-region" => "country",
        "locality" => "locality",
        "organization" => "organization",
        "organizational-unit" => "organizationalUnit",
        "person" => "person",
        "organizational-person" => "organizationalPerson",
        "residential-person" => "residentialPerson",
        "inetorg-person" => "inetOrgPerson",
        "organizational-role" => "organizationalRole",
        "group-of-names" => "groupOfNames",
        "group-of-unique-names" => "groupOfUniqueNames",
        "device" => "device",
        "application-process" => "applicationProcess",
        "application-entity" => "applicationEntity",
        "crl-distribution-point" => "cRLDistributionPoint",
        "dsa" => "dSA",
        "dmd" => "dmd",
        "alias" => "alias",
        _ => "",
    }
}

/// The class rows of an entry.
pub(super) fn finish(spec: &MasterSpec, sheet: &mut Sheet) {
    let local = spec.id.split_once('.').map_or(spec.id, |(_, l)| l);
    if local == "directory-connector" {
        return;
    }
    let text = |t: &str| Cell::constant(Value::from_text(t)).with_unit("STR");
    for name in ["ModelGUID", "DocumentGUID", "ParentGUID"] {
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), text(""));
    }
    put(sheet, &CellAddr::in_row("User", None, RowKey::name("ObjectClass"), "Value"), text(object_class(local)));
}

/// A head and shoulders in the frame.
fn person(p: &mut Pen, f: Fr) {
    p.path(oval(f, 0.5, 0.72, 0.18, 0.18));
    p.path(poly(f, &[(0.15, 0.0), (0.15, 0.25), (0.3, 0.45), (0.7, 0.45), (0.85, 0.25), (0.85, 0.0)]));
}

/// Draws the badge of the entry `local`, round or square as its look says (M18), over the whole box.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(local: &str, p: &mut Pen) {
    let f = Fr::new(0.0, 0.0, 1.0, 1.0);
    let inner = Fr::new(0.15, 0.15, 0.85, 0.85);
    match local {
        "country-region" => {
            p.path(oval(f, 0.5, 0.5, 0.5, 0.5));
            badge(p, inner, Mark::Globe);
        }
        "locality" => {
            p.path(poly(f, &[(0.5, 0.0), (0.15, 0.55), (0.2, 0.85), (0.5, 1.0), (0.8, 0.85), (0.85, 0.55)]));
            p.path(oval(f, 0.5, 0.65, 0.15, 0.15).open());
        }
        "organization" => {
            p.path(rect(f, 0.1, 0.0, 0.7, 0.75));
            p.path(run(f, &[(0.7, 0.75), (0.7, 1.0)]));
            p.path(poly(f, &[(0.7, 1.0), (0.95, 0.92), (0.7, 0.84)]));
        }
        "organizational-unit" => {
            p.path(poly(f, &[(0.0, 0.05), (1.0, 0.05), (1.0, 0.8), (0.55, 0.8), (0.45, 0.95), (0.0, 0.95)]));
            badge(p, Fr::new(0.25, 0.15, 0.75, 0.65), Mark::Tree);
        }
        "person" => person(p, f),
        "organizational-person" | "residential-person" | "inetorg-person" => {
            person(p, Fr::new(0.0, 0.0, 0.7, 1.0));
            let m = Fr::new(0.6, 0.0, 1.0, 0.4);
            match local {
                "organizational-person" => p.path(rect(m, 0.1, 0.0, 0.9, 1.0)),
                "residential-person" => p.path(poly(m, &[(0.1, 0.0), (0.9, 0.0), (0.9, 0.6), (0.5, 1.0), (0.1, 0.6)])),
                _ => {
                    p.path(oval(m, 0.5, 0.5, 0.45, 0.45).open());
                    p.path(oval(m, 0.5, 0.5, 0.18, 0.18).open());
                }
            }
        }
        "organizational-role" => {
            p.path(rect(f, 0.0, 0.2, 1.0, 0.8));
            p.path(strokes(f, &[((0.15, 0.6), (0.85, 0.6)), ((0.15, 0.4), (0.6, 0.4))]));
        }
        "group-of-names" | "group-of-unique-names" => {
            person(p, Fr::new(0.0, 0.0, 0.6, 0.9));
            person(p, Fr::new(0.4, 0.1, 1.0, 1.0));
            if local == "group-of-unique-names" {
                badge(p, Fr::new(0.55, 0.0, 1.0, 0.35), Mark::Key);
            }
        }
        "device" => {
            p.path(rect(f, 0.05, 0.3, 0.95, 0.95));
            p.path(rect(f, 0.25, 0.0, 0.75, 0.15));
            p.path(run(f, &[(0.5, 0.15), (0.5, 0.3)]));
        }
        "application-process" | "application-entity" => {
            p.path(oval(f, 0.5, 0.5, 0.5, 0.5));
            badge(p, inner, Mark::Gear);
            if local == "application-entity" {
                p.path(rect(f, 0.75, 0.0, 1.0, 0.2));
            }
        }
        "crl-distribution-point" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
            badge(p, inner, Mark::Certificate);
            p.path(strokes(f, &[((0.6, 0.6), (0.95, 0.95)), ((0.6, 0.95), (0.95, 0.6))]));
        }
        "dsa" => {
            p.path(rect(f, 0.25, 0.0, 0.75, 1.0));
            p.path(strokes(f, &[((0.32, 0.85), (0.68, 0.85)), ((0.32, 0.72), (0.68, 0.72))]));
        }
        "dmd" => {
            p.path(oval(f, 0.5, 0.5, 0.5, 0.5).open());
            for (u, v) in [(0.5, 0.7), (0.32, 0.38), (0.68, 0.38)] {
                p.path(oval(f, u, v, 0.08, 0.08));
            }
        }
        "alias" => {
            p.path(rect(f, 0.0, 0.0, 0.5, 0.5));
            p.path(arc(f, (0.25, 0.5), (0.45, 0.85), (0.85, 0.85)));
            p.path(poly(f, &[(0.85, 1.0), (1.0, 0.85), (0.85, 0.7)]));
        }
        "unknown" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
            p.path(arc(f, (0.3, 0.65), (0.5, 0.9), (0.7, 0.65)));
            p.path(run(f, &[(0.7, 0.65), (0.5, 0.45), (0.5, 0.32)]));
            p.path(oval(f, 0.5, 0.15, 0.05, 0.05));
        }
        _ => p.path(rect(f, 0.0, 0.0, 1.0, 1.0)),
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_network/ldap/tests.rs"]
mod tests;
