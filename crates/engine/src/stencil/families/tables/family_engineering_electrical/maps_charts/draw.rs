//! Our own figures of the Maps and Charts masters, written from the words of each look (M18) and the points
//! it records (`facts.rs`): radio masts, the stations of a network map (a square with its mark inside) and the telegraph and telephone marks. Every one of them is DiaCraft's
//! own composition.

use super::super::kit::{Cv, P, polar};
use super::super::parts;

/// A mast from the foot of the box up to its top, the points at its top led to its tip; gives the foot and the tip.
fn mast(c: &mut Cv) -> (P, P) {
    let (w, h) = (c.w, c.h);
    let foot = (w / 2.0, h * 0.12);
    let tip = (w / 2.0, h * 0.88);
    c.line(&[foot, tip]);
    c.line(&[(w * 0.2, h), (w / 2.0, tip.1), (w * 0.8, h)]);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        if (p.0 - w / 2.0).abs() > 1e-6 {
            c.line(&[p, (p.0, h * 0.97)]);
        }
    }
    (foot, tip)
}

pub(in crate::stencil) fn radio_station_1(c: &mut Cv) {
    let (foot, _) = mast(c);
    let r = c.w * 0.15;
    c.circle(foot.0, foot.1, r);
    let (w, h) = (c.w, c.h);
    let out = c.not_is("SubType", "Transmission");
    c.hidden_when(&out, |c| c.chevron((w * 0.85, h * 0.55), (w * 0.55, h * 0.55), w * 0.15, h * 0.03));
    let inward = c.not_is("SubType", "Reception");
    c.hidden_when(&inward, |c| c.chevron((w * 0.55, h * 0.55), (w * 0.85, h * 0.55), w * 0.15, h * 0.03));
}

pub(in crate::stencil) fn radio_station_2(c: &mut Cv) {
    let (foot, _) = mast(c);
    let r = c.w * 0.18;
    c.rect(foot.0 - r, foot.1 - r * 0.6, foot.0 + r, foot.1 + r * 0.6);
}

pub(in crate::stencil) fn portable_station(c: &mut Cv) {
    let (foot, _) = mast(c);
    let r = c.w * 0.18;
    c.rect(foot.0 - r, foot.1 - r * 0.6, foot.0 + r, foot.1 + r * 0.6);
    c.arc((foot.0 - r * 0.5, foot.1 + r * 0.6), (foot.0, foot.1 + r * 1.2), (foot.0 + r * 0.5, foot.1 + r * 0.6));
}

pub(in crate::stencil) fn mobile_station(c: &mut Cv) {
    let (foot, _) = mast(c);
    let r = c.w * 0.14;
    c.circle(foot.0 - r * 1.2, foot.1 - r * 0.2, r * 0.6);
    c.circle(foot.0 + r * 1.2, foot.1 - r * 0.2, r * 0.6);
    c.line(&[(foot.0 - r * 2.0, foot.1 + r * 0.6), (foot.0 + r * 2.0, foot.1 + r * 0.6)]);
}

pub(in crate::stencil) fn controlling_station(c: &mut Cv) {
    let (foot, _) = mast(c);
    let r = c.w * 0.15;
    c.solid(&[(foot.0 - r, foot.1 - r * 0.6), (foot.0 + r, foot.1 - r * 0.6), (foot.0 + r, foot.1 + r * 0.6), (foot.0 - r, foot.1 + r * 0.6)]);
}

pub(in crate::stencil) fn direction_finding(c: &mut Cv) {
    let (_, tip) = mast(c);
    let r = c.w * 0.18;
    let df = c.not_is("SubType", "Direction Finding");
    c.hidden_when(&df, |c| c.circle(tip.0, tip.1 - r * 2.0, r));
    let beacon = c.is("SubType", "Direction Finding");
    c.hidden_when(&beacon, |c| {
        for deg in [30.0, 150.0, 210.0, 330.0] {
            c.line(&[polar((tip.0, tip.1 - r * 2.0), r * 0.5, deg), polar((tip.0, tip.1 - r * 2.0), r * 1.3, deg)]);
        }
    });
}

pub(in crate::stencil) fn end_station(c: &mut Cv) {
    let (o, r) = (c.mid(), c.w.min(c.h) * 0.4);
    c.circle(o.0, o.1, r);
    c.line(&[(o.0 - r * 0.5, o.1), (o.0 + r * 0.5, o.1)]);
}

pub(in crate::stencil) fn radio_relay_station(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[(w / 2.0, h * 0.05), (w / 2.0, a.1)]);
    c.arc((w * 0.12, a.1 + h * 0.25), (w * 0.3, a.1), (w * 0.12, a.1 - h * 0.25));
    c.arc((w * 0.88, a.1 + h * 0.25), (w * 0.7, a.1), (w * 0.88, a.1 - h * 0.25));
    c.line(&[(w * 0.3, a.1), (w * 0.7, a.1)]);
    c.line(&[a, (w * 0.12, a.1)]);
    c.line(&[(w * 0.88, b.1), b]);
}

pub(in crate::stencil) fn passive_relay(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.2, h * 0.1), (w * 0.8, h * 0.9)]);
    c.line(&[(w * 0.3, h * 0.08), (w * 0.88, h * 0.82)]);
}

pub(in crate::stencil) fn space_station(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (o, r) = (c.mid(), w.min(h) * 0.22);
    c.circle(o.0, o.1, r);
    c.rect(w * 0.0, o.1 - r * 0.5, o.0 - r * 1.2, o.1 + r * 0.5);
    c.rect(o.0 + r * 1.2, o.1 - r * 0.5, w, o.1 + r * 0.5);
    c.line(&[(o.0 - r, o.1), (o.0 - r * 1.2, o.1)]);
    c.line(&[(o.0 + r, o.1), (o.0 + r * 1.2, o.1)]);
}

pub(in crate::stencil) fn earth_tracking_station(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.2, 0.0, w * 0.8, h * 0.15);
    c.line(&[(w / 2.0, h * 0.15), (w / 2.0, h * 0.45)]);
    c.arc((w * 0.05, h * 0.85), (w / 2.0, h * 0.45), (w * 0.95, h * 0.85));
    c.line(&[(w / 2.0, h * 0.55), (w / 2.0, h)]);
}

pub(in crate::stencil) fn subscriber_equipment(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let p = c.pt(0);
    c.rect(w * 0.3, h * 0.1, w * 0.95, h * 0.9);
    c.line(&[p, (w * 0.3, p.1)]);
}

pub(in crate::stencil) fn telegraph_repeater(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(1), c.pt(0));
    c.rect(w * 0.15, h * 0.1, w * 0.85, h * 0.9);
    c.line(&[a, (w * 0.15, a.1)]);
    c.line(&[(w * 0.85, b.1), b]);
    c.arrow((w * 0.3, h * 0.5), (w * 0.7, h * 0.5));
}

pub(in crate::stencil) fn telegraph_repeater_qualifiers(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.2, h * 0.3), (w * 0.2, h * 0.7)]);
    c.line(&[(w * 0.8, h * 0.3), (w * 0.8, h * 0.7)]);
}

pub(in crate::stencil) fn telegraph_equipment(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.15, h * 0.15, w * 0.85, h * 0.85);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        c.line(&[p, (p.0.clamp(w * 0.15, w * 0.85), p.1)]);
    }
    c.arrow((w * 0.3, h * 0.6), (w * 0.7, h * 0.6));
    c.arrow((w * 0.7, h * 0.4), (w * 0.3, h * 0.4));
}

pub(in crate::stencil) fn telegraph_equipment_qualifiers(c: &mut Cv) {
    let (l, y) = (c.w, c.h / 2.0);
    c.line(&[(0.0, y), (l, y)]);
    c.line(&[(l * 0.45, y - l * 0.1), (l * 0.55, y + l * 0.1)]);
}

pub(in crate::stencil) fn telephone(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.2, 0.0, w * 0.8, h * 0.45);
    c.line(&[(w * 0.1, h * 0.7), (w * 0.9, h * 0.7)]);
    c.arc((w * 0.1, h * 0.7), (w * 0.15, h * 0.88), (w * 0.25, h * 0.95));
    c.line(&[(w * 0.25, h * 0.95), (w * 0.75, h * 0.95)]);
    c.arc((w * 0.75, h * 0.95), (w * 0.85, h * 0.88), (w * 0.9, h * 0.7));
    c.circle(w / 2.0, h * 0.22, h * 0.12);
}

/// The station's square outline; gives its middle and half side.
fn station(c: &mut Cv) -> (P, f64) {
    let (w, h) = (c.w, c.h);
    let s = w.min(h) * 0.45;
    let o = (w / 2.0, h / 2.0);
    c.rect(o.0 - s, o.1 - s, o.0 + s, o.1 + s);
    (o, s)
}

pub(in crate::stencil) fn generating_station(c: &mut Cv) {
    let (o, s) = station(c);
    let small = c.not_is("Scale", "Small Scale");
    let k = s * 0.3;
    c.solid_when(
        &small,
        &[(o.0 - k * 0.5, o.1 - k * 0.5), (o.0 + k * 0.5, o.1 - k * 0.5), (o.0 + k * 0.5, o.1 + k * 0.5), (o.0 - k * 0.5, o.1 + k * 0.5)],
    );
    let large = c.is("Scale", "Small Scale");
    c.solid_when(
        &large,
        &[(o.0 - k * 1.5, o.1 - k * 1.5), (o.0 + k * 1.5, o.1 - k * 1.5), (o.0 + k * 1.5, o.1 + k * 1.5), (o.0 - k * 1.5, o.1 + k * 1.5)],
    );
}

pub(in crate::stencil) fn elec_heat_station(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (o, s) = ((w / 2.0, h / 2.0), h * 0.45);
    c.rect(o.0 - s * 1.5, o.1 - s, o.0 + s * 1.5, o.1 + s);
    c.rect(o.0 - s * 0.6, o.1 - s * 0.6, o.0 + s * 0.6, o.1 + s * 0.6);
    c.wave((o.0 - s * 0.4, o.1), (o.0 + s * 0.4, o.1), 1, s * 0.2);
}

/// A water wave across the station at the share `y` of its half side.
fn water(c: &mut Cv, o: P, s: f64, y: f64) {
    c.wave((o.0 - s * 0.7, o.1 + s * y), (o.0 + s * 0.7, o.1 + s * y), 2, s * 0.12);
}

pub(in crate::stencil) fn hydroelectric_station_1(c: &mut Cv) {
    let (o, s) = station(c);
    water(c, o, s, 0.0);
}

pub(in crate::stencil) fn hydroelectric_station_2(c: &mut Cv) {
    let (o, s) = station(c);
    water(c, o, s, -0.3);
    c.arrow((o.0, o.1 + s * 0.7), (o.0, o.1 - s * 0.05));
}

pub(in crate::stencil) fn hydroelectric_station_3(c: &mut Cv) {
    let (o, s) = station(c);
    water(c, o, s, -0.2);
    c.line(&[(o.0 - s * 0.6, o.1 + s * 0.4), (o.0 + s * 0.6, o.1 + s * 0.4)]);
}

pub(in crate::stencil) fn hydroelectric_station_4(c: &mut Cv) {
    let (o, s) = station(c);
    water(c, o, s, 0.0);
    c.line(&[(o.0 - s * 0.6, o.1 + s * 0.5), (o.0 + s * 0.6, o.1 + s * 0.5)]);
    c.line(&[(o.0 - s * 0.6, o.1 - s * 0.5), (o.0 + s * 0.6, o.1 - s * 0.5)]);
}

pub(in crate::stencil) fn thermoelectric_station(c: &mut Cv) {
    let (o, s) = station(c);
    let b = (o.0, o.1 - s * 0.6);
    c.arc((o.0 - s * 0.35, o.1 - s * 0.2), (b.0, b.1), (o.0 + s * 0.35, o.1 - s * 0.2));
    c.line(&[(o.0 - s * 0.35, o.1 - s * 0.2), (o.0 - s * 0.1, o.1 + s * 0.6), (o.0 + s * 0.05, o.1 + s * 0.1), (o.0 + s * 0.35, o.1 - s * 0.2)]);
}

pub(in crate::stencil) fn coal_fueled_station(c: &mut Cv) {
    let (o, s) = station(c);
    let k = s * 0.45;
    c.solid(&[(o.0 - k, o.1 - k), (o.0 + k, o.1 - k), (o.0 + k, o.1 + k), (o.0 - k, o.1 + k)]);
}

pub(in crate::stencil) fn oil_gas_fueled_station(c: &mut Cv) {
    let (o, s) = station(c);
    let k = s * 0.4;
    c.arc((o.0 - k, o.1 - k * 0.2), (o.0, o.1 - k * 1.2), (o.0 + k, o.1 - k * 0.2));
    c.line(&[(o.0 - k, o.1 - k * 0.2), (o.0, o.1 + k * 1.2), (o.0 + k, o.1 - k * 0.2)]);
}

pub(in crate::stencil) fn nuclear_station(c: &mut Cv) {
    let (o, s) = station(c);
    c.ellipse(o.0, o.1, s * 0.7, s * 0.3);
    c.dot(o.0, o.1, s * 0.12);
}

pub(in crate::stencil) fn geothermic_station(c: &mut Cv) {
    let (o, s) = station(c);
    c.line(&[(o.0 - s * 0.6, o.1 - s * 0.6), (o.0 + s * 0.6, o.1 - s * 0.6)]);
    c.wave((o.0, o.1 - s * 0.6), (o.0, o.1 + s * 0.7), 1, s * 0.15);
}

pub(in crate::stencil) fn solar_station(c: &mut Cv) {
    let (o, s) = station(c);
    let r = s * 0.3;
    c.circle(o.0, o.1, r);
    for k in 0..8 {
        let a = 45.0 * f64::from(k);
        c.line(&[polar(o, r * 1.3, a), polar(o, r * 2.0, a)]);
    }
}

pub(in crate::stencil) fn wind_station(c: &mut Cv) {
    let (o, s) = station(c);
    for a in [90.0, 210.0, 330.0] {
        c.line(&[o, polar(o, s * 0.7, a)]);
    }
    c.dot(o.0, o.1, s * 0.1);
    let p = c.pt(0);
    c.line(&[p, (o.0 - s, p.1)]);
}

pub(in crate::stencil) fn plasma_station_mhd(c: &mut Cv) {
    let (o, s) = station(c);
    c.line(&[(o.0 - s * 0.6, o.1 + s * 0.4), (o.0 + s * 0.6, o.1 + s * 0.4)]);
    c.line(&[(o.0 - s * 0.6, o.1 - s * 0.4), (o.0 + s * 0.6, o.1 - s * 0.4)]);
    c.arrow((o.0 - s * 0.6, o.1), (o.0 + s * 0.6, o.1));
}

pub(in crate::stencil) fn prime_mover(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let engine = c.not_is("SubType", "Reciprocating engine");
    c.hidden_when(&engine, |c| {
        c.rect(w * 0.15, h * 0.1, w * 0.85, h * 0.6);
        c.line(&[(w / 2.0, h * 0.6), (w / 2.0, h * 0.9)]);
    });
    let turbine = c.is("SubType", "Reciprocating engine");
    c.hidden_when(&turbine, |c| c.outline(&[(w * 0.2, h * 0.1), (w * 0.8, h * 0.3), (w * 0.8, h * 0.7), (w * 0.2, h * 0.9)]));
}

pub(in crate::stencil) fn substation(c: &mut Cv) {
    let (o, s) = station(c);
    c.line(&[(o.0 - s, o.1 - s), (o.0 + s, o.1 + s)]);
}

pub(in crate::stencil) fn converting_station(c: &mut Cv) {
    let (o, s) = station(c);
    c.line(&[(o.0 - s, o.1 - s), (o.0 + s, o.1 + s)]);
    c.wave((o.0 - s * 0.8, o.1 + s * 0.5), (o.0 - s * 0.1, o.1 + s * 0.5), 1, s * 0.12);
    c.line(&[(o.0 + s * 0.1, o.1 - s * 0.5), (o.0 + s * 0.8, o.1 - s * 0.5)]);
}

pub(in crate::stencil) fn switching_station(c: &mut Cv) {
    let (o, s) = station(c);
    c.line(&[(o.0 - s * 0.7, o.1 - s * 0.3), (o.0 - s * 0.3, o.1 - s * 0.3), (o.0 + s * 0.3, o.1 + s * 0.3)]);
    c.line(&[(o.0 + s * 0.35, o.1 - s * 0.3), (o.0 + s * 0.7, o.1 - s * 0.3)]);
}

pub(in crate::stencil) fn rectifier_substation(c: &mut Cv) {
    let (o, s) = station(c);
    let f = c.line_frame((o.0 - s, o.1), (o.0 + s, o.1));
    c.fl(&f, &[(-s, 0.0), (-s * 0.35, 0.0)]);
    c.fl(&f, &[(s * 0.35, 0.0), (s, 0.0)]);
    parts::diode(c, &f, -s * 0.35, s * 0.35, s * 0.35);
}
