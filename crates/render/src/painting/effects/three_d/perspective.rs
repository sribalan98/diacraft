//! A turned solid seen in perspective (`RotationType` 2 with a `Perspective` above 0: `shape-effects.md`
//!). The looks are DiaCraft's own.
//!
//! The eye stands on the view axis through the pin (`Camera`). Each point of the solid is projected, and the front face, a plane, moves by a
//! [`Homography`] that the shape's paint and text follow. Nothing is drawn nearer the eye than a tenth of its distance (`NEAR`): a solid that
//! comes so close is drawn flat, and said.

mod camera;
mod homography;

use camera::Camera;
pub(crate) use homography::Homography;

use craft_effects::{Extrude, FillRule, MeshPart, View, extrude_mesh};
use kurbo::{Affine, BezPath, PathEl, Point, Rect};

use super::{End, Face, MAX_REACH_POINTS, MAX_THICKNESS_POINTS, NEAR, POINTS, Placement, Role, Site, Solid, SolidLook, cross, dot, signed_area};
use crate::painting::effects::Silhouette;
use crate::painting::effects::bevel::Light;

/// The most points of an outline a solid in perspective is made of.
const MAX_POINTS: usize = 60_000;

/// The farthest an outline reaches from the page's origin, in paper inches.
const FAR: f64 = 1.0e5;

/// One triangle of a bevelled solid in perspective, as it is seen: its corners from the pin, its depth toward the viewer and what it is.
struct Seen {
    corners: [Point; 3],
    depth: f64,
    role: Role,
}

/// What a triangle of a bevelled solid is, before it is lit.
#[derive(Clone, Copy)]
enum Of {
    Cap,
    Back,
    Wall,
    Band,
}

/// The flattened rings of an outline, each in inches from the pin.
type Rings = Vec<Vec<Point>>;

/// A seen wall: how near it is, the light on it and its corners.
type Wall = (f64, Light, [Point; 4]);

/// A count of the points that flattening `path` to `tolerance` makes, from the bend of each curve (what kurbo's subdivision comes to), made
/// before anything is flattened. `None` once it passes `limit`, or when a point is not a number: the work of the flattening is bounded by the
/// path, not by the callback that receives its points.
fn flat_points(path: &BezPath, tolerance: f64, limit: usize) -> Option<usize> {
    let mut total = 0usize;
    let mut last = Point::ZERO;
    for el in path.elements() {
        let (next, points) = match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => (p, 1.0),
            PathEl::QuadTo(c, p) => (p, 1.0 + (0.25 * (last.to_vec2() - c.to_vec2() * 2.0 + p.to_vec2()).hypot() / tolerance).sqrt()),
            PathEl::CurveTo(a, b, p) => {
                let bend = (last.to_vec2() - a.to_vec2() * 2.0 + b.to_vec2()).hypot().max((a.to_vec2() - b.to_vec2() * 2.0 + p.to_vec2()).hypot());
                (p, 1.0 + (0.75 * bend / tolerance).sqrt())
            }
            PathEl::ClosePath => (last, 1.0),
        };
        if !(points.is_finite() && next.x.is_finite() && next.y.is_finite()) {
            return None;
        }
        total = total.saturating_add(points.ceil() as usize);
        if total > limit {
            return None;
        }
        last = next;
    }
    Some(total)
}

/// Where the front face of the solid of `look`, seen with half a field of view of `half` radians, goes.
pub(super) fn place(look: &SolidLook, half: f64, site: &Site) -> Result<Placement, String> {
    Camera::new(look, half, site.reach)?.placement(look, site)
}

/// The pairs of neighbours round a ring, the last with the first.
fn pairs<T>(ring: &[T]) -> impl Iterator<Item = (&T, &T)> {
    ring.iter().zip(ring.iter().cycle().skip(1))
}

/// A closed polygon, added to `path`.
fn push_polygon(path: &mut BezPath, points: &[Point]) {
    let mut each = points.iter();
    if let Some(first) = each.next() {
        path.move_to(*first);
        for p in each {
            path.line_to(*p);
        }
        path.close_path();
    }
}

/// The rings of the outline `path`, flattened to `tolerance`, in inches from `pin`, the material to the left of each: the outer rings turn one way
/// and the holes the other, as the outline's fill rule has them. Each ring has at least three points.
fn rings_of(path: &BezPath, pin: Point, tolerance: f64) -> Result<Vec<Vec<Point>>, String> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    let mut points = 0usize;
    let mut over = false;
    kurbo::flatten(path.iter(), tolerance, |el| {
        if over {
            return;
        }
        points += 1;
        if points > MAX_POINTS {
            over = true;
            return;
        }
        match el {
            PathEl::MoveTo(p) => rings.push(vec![Point::new(p.x - pin.x, p.y - pin.y)]),
            PathEl::LineTo(p) => {
                if let Some(ring) = rings.last_mut() {
                    ring.push(Point::new(p.x - pin.x, p.y - pin.y));
                }
            }
            _ => {}
        }
    });
    if over {
        return Err(format!("its outline has more than {MAX_POINTS} points"));
    }
    for ring in &mut rings {
        ring.dedup_by(|a, b| (a.x - b.x).abs() + (a.y - b.y).abs() < 1.0e-12);
        if let (Some(first), Some(last)) = (ring.first().copied(), ring.last().copied())
            && ring.len() > 1
            && (first.x - last.x).abs() + (first.y - last.y).abs() < 1.0e-12
        {
            ring.pop();
        }
    }
    rings.retain(|ring| ring.len() >= 3);
    let total: f64 = rings.iter().map(|ring| signed_area(ring)).sum();
    if !(total.abs() > 1.0e-12 && total.is_finite()) {
        return Err("its outline has no area".to_owned());
    }
    if total < 0.0 {
        rings.iter_mut().for_each(|ring| ring.reverse());
    }
    Ok(rings)
}

/// The rings as one path, the outer ones turning the positive way so that together they fill what they cover by the winding rule.
fn cap_of(rings: &[Vec<Point>]) -> BezPath {
    let total: f64 = rings.iter().map(|ring| signed_area(ring)).sum();
    let mut path = BezPath::new();
    for ring in rings {
        if total < 0.0 {
            let reversed: Vec<Point> = ring.iter().rev().copied().collect();
            push_polygon(&mut path, &reversed);
        } else {
            push_polygon(&mut path, ring);
        }
    }
    path
}

/// The solid of `look`, which is seen in perspective with half a field of view of `half` radians, made of the outline `silhouette` (paper inches,
/// filled by the winding rule). `place` is where its front face goes. A straight edge stays straight in perspective, so the outline is
/// flattened and each point projected. DiaCraft makes the faces: `craft-effects` projects about the middle of the solid's thickness.
pub(super) fn build(look: &SolidLook, half: f64, silhouette: &BezPath, site: &Site, place: &Placement) -> Result<Solid, String> {
    let (camera, rings) = checked_rings(look, half, silhouette, site)?;
    let (near, far) = project_rings(&camera, look, site, &rings)?;
    let (mut walls, back) = seen_walls(&camera, look, &rings, &near, &far);
    // The farthest first: a wall can hide another of a shape that is not convex. The back is the nearest end, and goes after them.
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    let front = cap_of(&near);
    let mut outline = BezPath::new();
    let mut faces = Vec::new();
    for (_, light, quad) in walls {
        let mut path = BezPath::new();
        push_polygon(&mut path, &quad);
        outline.extend(path.elements().iter().copied());
        faces.push(Face { path, role: Role::Wall(light) });
    }
    if let Some((path, light)) = back {
        outline.extend(path.elements().iter().copied());
        faces.push(Face { path, role: Role::Back(light) });
    }
    if place.shown {
        outline.extend(front.elements().iter().copied());
        // A plane with no depth seen from behind is lit on the side that is seen.
        let mut normal = camera.view(0.0, 0.0, 1.0);
        if normal[2] < 0.0 {
            normal = normal.map(|v| -v);
        }
        faces.push(Face { path: front, role: Role::Cap(look.lit_face.then(|| light_on(look, normal, 1.0))) });
    }
    Ok(Solid {
        faces,
        outline,
        front: place.affine,
        warp: place.warp.clone(),
        foot: place.affine,
        foot_warp: place.warp.clone(),
        color: look.color,
        flat: Silhouette::default(),
        top_bevel: false,
        shading: look.shading,
        contour: None,
        contour_look: look.contour,
    })
}

/// The camera and the outline's rings, after its bounds and the points they flatten to are checked.
fn checked_rings(look: &SolidLook, half: f64, silhouette: &BezPath, site: &Site) -> Result<(Camera, Rings), String> {
    let camera = Camera::new(look, half, site.reach)?;
    let bounds = silhouette.control_box();
    if !(silhouette.is_finite() && [bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|c| c.abs() <= FAR)) {
        return Err("its outline reaches too far".to_owned());
    }
    // The tolerance goes with the outline's own size, and the points it comes to are counted before anything is flattened.
    let tolerance = (bounds.width().hypot(bounds.height()) * 2.0e-4).max(1.0e-9);
    if flat_points(silhouette, tolerance, MAX_POINTS).is_none() {
        return Err(format!("its outline has more than {MAX_POINTS} points"));
    }
    let rings = rings_of(silhouette, site.pin, tolerance)?;
    Ok((camera, rings))
}

/// Each ring on the front face and on the back, as it is seen from the pin.
fn project_rings(camera: &Camera, look: &SolidLook, site: &Site, rings: &[Vec<Point>]) -> Result<(Rings, Rings), String> {
    let too_close = || "it comes too close to the eye".to_owned();
    let thick = look.front - look.back > 0.0;
    let mut near: Rings = Vec::new();
    let mut far: Rings = Vec::new();
    for ring in rings {
        let project = |z: f64| -> Option<Vec<Point>> {
            ring.iter().map(|p| camera.seen(camera.view(p.x, p.y, z)).map(|s| Point::new(site.pin.x + s.x, site.pin.y + s.y))).collect()
        };
        near.push(project(look.front).ok_or_else(too_close)?);
        if thick {
            far.push(project(look.back).ok_or_else(too_close)?);
        }
    }
    Ok((near, far))
}

/// The walls that are seen, each with how near it is and the light on it, and the back face when the eye is on its outer side.
fn seen_walls(
    camera: &Camera,
    look: &SolidLook,
    rings: &[Vec<Point>],
    near: &[Vec<Point>],
    far: &[Vec<Point>],
) -> (Vec<Wall>, Option<(BezPath, Light)>) {
    let thick = look.front - look.back > 0.0;
    let mut walls: Vec<Wall> = Vec::new();
    let mut back = None;
    if thick {
        // A wall is seen when the eye is on its outer side: to the right of its edge, the material being to the left.
        let middle = (look.front + look.back) / 2.0;
        for ((ring, near), far) in rings.iter().zip(near).zip(far) {
            for (((a, b), (near_a, near_b)), (far_a, far_b)) in pairs(ring).zip(pairs(near)).zip(pairs(far)) {
                let outward = camera.view(b.y - a.y, -(b.x - a.x), 0.0);
                let at = camera.view((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, middle);
                let facing = outward[0] * -at[0] + outward[1] * -at[1] + outward[2] * (camera.eye - at[2]);
                if !(facing > 0.0 && facing.is_finite()) {
                    continue;
                }
                let mut quad = [*near_a, *near_b, *far_b, *far_a];
                let area = signed_area(&quad);
                if !(area.abs() > 1.0e-12 && area.is_finite()) {
                    continue;
                }
                if area < 0.0 {
                    quad.reverse();
                }
                walls.push((at[2], light_on(look, outward, 0.0), quad));
            }
        }
        // The back face is seen when the eye is on its outer side, the other side of the shape's plane from the front's.
        if look.back - camera.eye * camera.turn[2][2] > 1.0e-9 * camera.eye {
            back = Some((cap_of(far), light_on(look, camera.view(0.0, 0.0, -1.0), 1.0)));
        }
    }
    (walls, back)
}

/// The light on a face whose normal in the camera's view, y up, is `normal`, of any length; `along` is how much of it lies along the solid's depth.
fn light_on(look: &SolidLook, normal: [f64; 3], along: f64) -> Light {
    let size = dot(normal, normal).sqrt();
    // The light is in axes with y down. A normal of no length is no face, and is lit as one that is struck by nothing.
    let unit = if size > 0.0 { [normal[0] / size, -normal[1] / size, normal[2] / size] } else { [0.0, 0.0, -1.0] };
    look.shading.light(unit, along)
}

/// The solid of `look`, which has a bevel and is seen in perspective with half a field of view of `half` radians, made of the outline `silhouette`
/// (paper inches, filled by the winding rule). `place` is where its front face goes. `craft-effects` builds it as triangles, unturned, one
/// part for each bevel as `build_straight` does; each corner is turned and projected here, the triangles turned away are left out, the
/// rest are painted from the farthest, and each part's ends last.
pub(super) fn build_bevelled(look: &SolidLook, half: f64, silhouette: &BezPath, site: &Site, place: &Placement) -> Result<Solid, String> {
    let camera = Camera::new(look, half, site.reach)?;
    let pin = site.pin;
    // In points about the pin, y down: what `craft-effects` builds in.
    let to_points = Affine::new([POINTS, 0.0, 0.0, -POINTS, -POINTS * pin.x, POINTS * pin.y]);
    let path = to_points * silhouette.clone();
    let bounds = path.control_box();
    let extent = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].into_iter().map(f64::abs).fold(1.0, f64::max);
    if !(path.is_finite() && extent <= MAX_REACH_POINTS) {
        return Err("its outline reaches too far".to_owned());
    }
    let mirrored = Affine::scale_non_uniform(-1.0, 1.0) * path.clone();
    let about = Rect::new(-extent, -extent, extent, extent);
    let unturned = View { rotation_x: 0.0, rotation_y: 0.0, rotation_z: 0.0, perspective: 0.0, shade: false, ..View::default() };
    let mut parts = look.parts();
    // The part nearer the viewer is drawn last.
    if look.turn[2][2] > 0.0 {
        parts.reverse();
    }
    let mut faces = Vec::new();
    let mut outline = BezPath::new();
    for part in &parts {
        let thickness = ((part.from - part.to) * POINTS).clamp(0.0, MAX_THICKNESS_POINTS);
        let options = Extrude { depth: thickness, bevel: part.bevel, ..Extrude::default() };
        let mesh = extrude_mesh(if part.flipped { &mirrored } else { &path }, FillRule::NonZero, about, options, unturned)?;
        let middle = (part.from + part.to) / 2.0;
        // A part built upside down is turned back: half a turn about the vertical axis.
        let sign = if part.flipped { -1.0 } else { 1.0 };
        // The mesh is in points, x right, y up and z toward the viewer, about the middle of the part: in inches from the pin, on the part's place.
        let placed = |p: [f64; 3]| [sign * p[0] / POINTS, p[1] / POINTS, middle + sign * p[2] / POINTS];
        let mut seen: Vec<Seen> = Vec::new();
        let mut ends: Vec<(Role, BezPath)> = Vec::new();
        for (triangle, kind) in mesh.triangles.iter().zip(&mesh.parts) {
            let corners = triangle.map(|i| mesh.positions.get(i as usize).copied().map(placed));
            let [Some(a), Some(b), Some(c)] = corners else { continue };
            let Some(one) = triangle_of(&camera, look, part, (a, b, c), *kind)? else { continue };
            match one.role {
                Role::Cap(_) | Role::Back(_) => {
                    let at = |p: Point| Point::new(pin.x + p.x, pin.y + p.y);
                    let mut poly = BezPath::new();
                    push_polygon(&mut poly, &one.corners.map(at));
                    match ends.iter_mut().find(|(role, _)| std::mem::discriminant(role) == std::mem::discriminant(&one.role)) {
                        Some((_, path)) => path.extend(poly.elements().iter().copied()),
                        None => ends.push((one.role, poly)),
                    }
                }
                _ => seen.push(one),
            }
        }
        seen.sort_by(|x, y| x.depth.total_cmp(&y.depth));
        for Seen { corners, role, .. } in seen {
            let mut poly = BezPath::new();
            push_polygon(&mut poly, &corners.map(|p| Point::new(pin.x + p.x, pin.y + p.y)));
            outline.extend(poly.elements().iter().copied());
            faces.push(Face { path: poly, role });
        }
        for (role, path) in ends {
            outline.extend(path.elements().iter().copied());
            faces.push(Face { path, role });
        }
    }
    Ok(Solid {
        faces,
        outline,
        front: place.affine,
        warp: place.warp.clone(),
        foot: place.affine,
        foot_warp: Some(camera.homography(pin, look.lift)),
        color: look.color,
        flat: Silhouette::default(),
        top_bevel: look.top.is_some(),
        shading: look.shading,
        contour: None,
        contour_look: look.contour,
    })
}

/// The triangle `(a, b, c)` (inches from the pin) of a part of kind `kind`, as it is seen from `camera`: `None` when it is turned away or is where
/// another part joins, `Err` when it comes too near the eye. Its corners turn positively on paper.
fn triangle_of(
    camera: &Camera,
    look: &SolidLook,
    part: &super::Part,
    (a, b, c): ([f64; 3], [f64; 3], [f64; 3]),
    kind: MeshPart,
) -> Result<Option<Seen>, String> {
    let sub = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let normal = cross(sub(b, a), sub(c, a));
    let size = dot(normal, normal).sqrt();
    if !(size > 1.0e-18 && size.is_finite()) {
        return Ok(None);
    }
    let mut normal = normal.map(|v| v / size);
    let sign = if part.flipped { -1.0 } else { 1.0 };
    let of = match kind {
        MeshPart::Front | MeshPart::Back => {
            // A part built upside down has its crate's front at its far end.
            let near = (kind == MeshPart::Front) != part.flipped;
            match if near { part.near } else { part.far } {
                End::Joined => return Ok(None),
                End::Cap => Of::Cap,
                End::Back => Of::Back,
            }
        }
        MeshPart::FrontBevel | MeshPart::BackBevel => {
            // A bevel's faces rise toward the part's own front: `craft-effects` turns the normal of a steep descent the other way.
            if sign * normal[2] < 0.0 {
                normal = normal.map(|v| -v);
            }
            Of::Band
        }
        _ => Of::Wall,
    };
    let middle = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
    let at = camera.view(middle[0], middle[1], middle[2]);
    let turned = camera.view(normal[0], normal[1], normal[2]);
    // Seen when the eye is on its outer side.
    let facing = turned[0] * -at[0] + turned[1] * -at[1] + turned[2] * (camera.eye - at[2]);
    if !(facing > 0.0 && facing.is_finite()) {
        return Ok(None);
    }
    let too_close = || "it comes too close to the eye".to_owned();
    let seen = |p: [f64; 3]| camera.seen(camera.view(p[0], p[1], p[2])).ok_or_else(too_close);
    let mut corners = [seen(a)?, seen(b)?, seen(c)?];
    if signed_area(&corners) < 0.0 {
        corners.swap(1, 2);
    }
    let role = match of {
        Of::Cap => Role::Cap(look.lit_face.then(|| light_on(look, turned, 1.0))),
        Of::Back => Role::Back(light_on(look, turned, 1.0)),
        Of::Wall => Role::Wall(light_on(look, turned, 0.0)),
        Of::Band => Role::Band(light_on(look, turned, normal[2])),
    };
    Ok(Some(Seen { corners, depth: at[2], role }))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/three_d/perspective/tests.rs"]
mod tests;
