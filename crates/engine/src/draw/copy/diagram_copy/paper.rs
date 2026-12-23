//! The paper of a written page. The file holds a place, a size and a page to a hundredth of a px each, and draw.io shows one page more for a shape that ends a
//! hundredth past the edge, so `pageWidth` and `pageHeight` are written no smaller than the far end of any shape that lies on the page.

use std::collections::HashMap;

use diacraft_mxfile::write::{Shape, number, share};
use diacraft_mxfile::write_file::{File, FileCell};

/// How far past the page's edge a shape may end and still lie on the page, in px of the drawing.
const EDGE: f64 = 0.02;

/// Writes each page's paper no smaller than the shapes that lie on it, and gives a page that shows another behind it that page's size.
pub(super) fn hold_shapes(file: &mut File) {
    for page in &mut file.pages {
        let scale = written(page.scale, share);
        let (edge_x, edge_y) = (page.width * page.scale + EDGE, page.height * page.scale + EDGE);
        let drawn = far_ends(&page.cells, |value| value);
        let rounded = far_ends(&page.cells, |value| written(value, number));
        let (mut width, mut height) = (written(page.width, number), written(page.height, number));
        for (drawn, rounded) in drawn.iter().zip(&rounded) {
            if drawn.0 <= edge_x {
                width = width.max(hundredths_up(rounded.0 / scale));
            }
            if drawn.1 <= edge_y {
                height = height.max(hundredths_up(rounded.1 / scale));
            }
        }
        (page.width, page.height) = (width, height);
    }
    let sizes: HashMap<String, (f64, f64)> = file.pages.iter().map(|page| (page.id.clone(), (page.width, page.height))).collect();
    for back in file.pages.iter_mut().filter_map(|page| page.background_page.as_mut()) {
        if let Some(&(width, height)) = sizes.get(&back.id) {
            (back.width, back.height) = (width, height);
        }
    }
}

/// A number as the file holds it.
fn written(value: f64, as_written: fn(f64) -> String) -> f64 {
    as_written(value).parse().unwrap_or(value)
}

/// The least number of hundredths that is not below `value`, which a float's last digit may be above.
fn hundredths_up(value: f64) -> f64 {
    (value * 100.0 - 1e-6).ceil() / 100.0
}

/// The right and bottom end of each shape and connector of `cells` in px of the drawing, a shape's as its turned box ends, with every place and size as `of` gives it.
fn far_ends(cells: &[FileCell], of: fn(f64) -> f64) -> Vec<(f64, f64)> {
    let mut origins: HashMap<&str, (f64, f64)> = HashMap::new();
    let mut routes: HashMap<&str, Vec<(f64, f64)>> = HashMap::new();
    let mut ends = Vec::new();
    for cell in cells.iter().map(|cell| &cell.cell) {
        // A cell comes after its parent; a layer's has no origin of its own.
        let (ox, oy) = origins.get(cell.parent.as_str()).copied().unwrap_or_default();
        match &cell.shape {
            Shape::Vertex { x, y, width, height } => {
                let (x, y) = (ox + of(*x), oy + of(*y));
                origins.insert(&cell.id, (x, y));
                ends.push(box_end(&cell.style, (x, y), (of(*width), of(*height))));
            }
            Shape::Edge { source_point, target_point, points, .. } => {
                let way = [source_point].into_iter().chain(points).chain([target_point]);
                let route: Vec<(f64, f64)> = way.map(|point| (ox + of(point.0), oy + of(point.1))).collect();
                ends.extend(route.iter().copied().reduce(|most, point| (most.0.max(point.0), most.1.max(point.1))));
                routes.insert(&cell.id, route);
            }
            // A figure on a connector is a shape of the page too: it is where the route and its offset put it.
            Shape::Figure { x, y, offset, size } => {
                if let Some(route) = routes.get(cell.parent.as_str()) {
                    let (at_x, at_y) = beside(route, *x, of(*y));
                    ends.push(box_end(&cell.style, (at_x + of(offset.0), at_y + of(offset.1)), (of(size.0), of(size.1))));
                }
            }
            // A label on a connector is placed along its route, whose points are counted above; a group's front cell is its box.
            Shape::Label { .. } | Shape::Front { .. } => {}
        }
    }
    ends
}

/// The right and bottom end of the box at `(x, y)` as the `rotation` of its style turns it.
fn box_end(style: &[(&'static str, String)], (x, y): (f64, f64), (width, height): (f64, f64)) -> (f64, f64) {
    let turn = style.iter().find(|(key, _)| *key == "rotation").and_then(|(_, value)| value.parse::<f64>().ok());
    let (half_width, half_height) = turned_halves(width, height, turn.unwrap_or(0.0));
    (x + width / 2.0 + half_width, y + height / 2.0 + half_height)
}

/// The point that the relative geometry of a child of an edge is taken from: at `x`, -1 to 1, of the length of `route`, and `left` px to the left of the way there.
fn beside(route: &[(f64, f64)], x: f64, left: f64) -> (f64, f64) {
    let lengths: Vec<f64> = route.windows(2).map(|leg| (leg[1].0 - leg[0].0).hypot(leg[1].1 - leg[0].1)).collect();
    let mut along = (x + 1.0) / 2.0 * lengths.iter().sum::<f64>();
    for (leg, &length) in route.windows(2).zip(&lengths) {
        if length > 0.0 && along <= length + 1e-6 {
            let (dx, dy) = ((leg[1].0 - leg[0].0) / length, (leg[1].1 - leg[0].1) / length);
            return (leg[0].0 + along * dx + left * dy, leg[0].1 + along * dy - left * dx);
        }
        along -= length;
    }
    route.last().copied().unwrap_or_default()
}

/// Half the width and height of the box that holds a box turned by `degrees` about its centre. A quarter swaps the sides exactly.
fn turned_halves(width: f64, height: f64, degrees: f64) -> (f64, f64) {
    match degrees.rem_euclid(180.0) {
        0.0 => (width / 2.0, height / 2.0),
        90.0 => (height / 2.0, width / 2.0),
        other => {
            let (sin, cos) = other.to_radians().sin_cos();
            ((width * cos.abs() + height * sin.abs()) / 2.0, (width * sin.abs() + height * cos.abs()) / 2.0)
        }
    }
}
