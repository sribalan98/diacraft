use super::*;
use diacraft_render::GradientStop;
use kurbo::Point;

fn gradient() -> Paint {
    Paint::Gradient(Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.0), end: Point::new(1.0, 0.0) },
        stops: vec![
            GradientStop { offset: 0.0, color: Rgba { r: 255, g: 0, b: 0, a: 255 } },
            GradientStop { offset: 1.0, color: Rgba { r: 0, g: 0, b: 255, a: 255 } },
        ],
    })
}

#[test]
fn an_empty_path_leaves_no_gradient_in_the_file() {
    let mut target = SvgTarget::new(Affine::IDENTITY, (10.0, 10.0), TextMode::AsText, 1_000_000);
    target.fill(&BezPath::new(), &gradient(), false);
    target.stroke(&BezPath::new(), &Stroke::new(1.0), &gradient());
    let svg = target.finish(None, None).expect("a file");
    assert!(!svg.contains("linearGradient"), "{svg}");
}
