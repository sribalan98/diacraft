//! The camera's axes: `n` towards the viewer, `u` across the picture and `v` up it, and the eye (`dr3d:vrp` read in those axes).

use super::Map;
use crate::write::splice::shapes::scene_turn::Camera;
use crate::write::splice::shapes::scene_turn::V3;
use crate::write::splice::shapes::scene_turn::along;
use crate::write::splice::shapes::scene_turn::dot;
use crate::write::splice::shapes::scene_turn::minus;
use crate::write::splice::shapes::scene_turn::plus;

/// Two unit vectors that differ by less than this are the same.
const SAME: f64 = 1e-9;

/// The camera's axes: `n` towards the viewer, `u` across the picture and `v` up it, and the eye (`dr3d:vrp` read in those axes).
#[derive(Clone, Copy, Debug)]
pub(super) struct Axes {
    n: V3,
    u: V3,
    v: V3,
    eye: V3,
    parallel: bool,
}

impl Axes {
    /// The axes of a camera. A parallel scene is projected along the z axis, whatever `dr3d:vpn` and `dr3d:vup` say. `None` for vectors that give no axis.
    pub(super) fn of(camera: &Camera) -> Option<Axes> {
        if !camera.perspective {
            return Some(Axes { n: [0.0, 0.0, 1.0], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], eye: [0.0; 3], parallel: true });
        }
        let n = unit(camera.vpn)?;
        let u = unit(cross(camera.vup, n))?;
        let v = cross(n, u);
        let vrp = camera.vrp.unwrap_or([0.0; 3]);
        let eye = plus(plus(along(u, vrp[0]), along(v, vrp[1])), along(n, vrp[2]));
        Some(Axes { n, u, v, eye, parallel: false })
    }

    /// Whether the line of sight is the z axis and the picture's axes are x and y: the camera LibreOffice gives a scene it makes, and any parallel one.
    fn on_z(&self) -> bool {
        self.parallel
            || (close(self.n, [0.0, 0.0, 1.0])
                && close(self.u, [1.0, 0.0, 0.0])
                && close(self.v, [0.0, 1.0, 0.0])
                && self.eye[0].abs() <= 1e-6
                && self.eye[1].abs() <= 1e-6)
    }

    /// The picture of a point: its u and v over its depth along the line of sight (along z for a parallel scene). `None` for a point at or behind the eye.
    pub(super) fn project(&self, p: V3) -> Option<(f64, f64)> {
        if self.parallel {
            return Some((p[0], p[1]));
        }
        let rel = minus(p, self.eye);
        let depth = -dot(rel, self.n);
        (depth > 1e-9).then(|| (dot(rel, self.u) / depth, dot(rel, self.v) / depth))
    }

    /// The turn by `angle` (radians, counterclockwise as the viewer sees) about the line of sight through the eye (Rodrigues' formula).
    fn turn_map(&self, angle: f64) -> Map {
        let (s, c) = angle.sin_cos();
        let n = self.n;
        let cross_of = [[0.0, -n[2], n[1]], [n[2], 0.0, -n[0]], [-n[1], n[0], 0.0]];
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { c } else { 0.0 }) + s * cross_of[r][col] + (1.0 - c) * n[r] * n[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The scale by `k` along the picture's x axis about the line of sight.
    fn stretch_map(&self, k: f64) -> Map {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { 1.0 } else { 0.0 }) + (k - 1.0) * self.u[r] * self.u[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The reflection across the plane through the eye that is normal to `w`.
    fn mirror_map(&self, w: V3) -> Map {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { 1.0 } else { 0.0 }) - 2.0 * w[r] * w[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The term that turns a scene by `angle`: `rotatez (<degrees>)` for the camera on the z axis, else the `matrix` of the turn.
    pub(super) fn turn_term(&self, angle: f64) -> String {
        if self.on_z() {
            format!("rotatez ({})", fmt(super::super::super::super::elements::own::wrap_turn(angle).to_degrees()))
        } else {
            matrix_text(&self.turn_map(angle))
        }
    }

    /// The term that stretches a scene by `k` along the picture's x axis.
    pub(super) fn stretch_term(&self, k: f64) -> String {
        if self.on_z() { format!("scale ({} 1 1)", fmt(k)) } else { matrix_text(&self.stretch_map(k)) }
    }

    /// The term that mirrors a scene across the picture's x axis (`axis` 0) or its y axis (1).
    pub(super) fn mirror_term(&self, axis: usize) -> String {
        if self.on_z() {
            return if axis == 0 { "scale (-1 1 1)" } else { "scale (1 -1 1)" }.to_owned();
        }
        matrix_text(&self.mirror_map(if axis == 0 { self.u } else { self.v }))
    }
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    (l.is_finite() && l > 1e-12).then(|| along(a, 1.0 / l))
}

fn close(a: V3, b: V3) -> bool {
    a.iter().zip(b).all(|(p, q)| (p - q).abs() <= SAME)
}

/// A number as at most ten decimals, with no `-0`.
fn fmt(x: f64) -> String {
    let s = format!("{x:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" || s == "-" { "0".to_owned() } else { s.to_owned() }
}

fn length_text(units: f64) -> String {
    if units.abs() <= 1e-9 { "0".to_owned() } else { format!("{}cm", fmt(units / 1000.0)) }
}

/// The `matrix` term of a map: its twelve numbers, the linear part by columns and then the translation in cm.
fn matrix_text(map: &Map) -> String {
    let mut numbers: Vec<String> = Vec::with_capacity(12);
    for c in 0..3 {
        numbers.extend(map.m.iter().map(|row| fmt(row[c])));
    }
    numbers.extend(map.t.iter().map(|t| length_text(*t)));
    format!("matrix ({})", numbers.join(" "))
}
