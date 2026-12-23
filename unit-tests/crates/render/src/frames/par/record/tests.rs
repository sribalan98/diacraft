use diacraft_color::Rgba;
use kurbo::{Circle, Shape as _};

use super::*;
use crate::painting::canvas::Canvas;

/// Counts what is drawn, and says nothing is blurred away.
#[derive(Default)]
struct Count {
    fills: usize,
    clips: usize,
    blurs: usize,
    inner_fills_in_blurs: usize,
    in_blur: usize,
    pictures: usize,
    grey_pictures: usize,
}

impl Target for Count {
    fn to_px(&self) -> Affine {
        Affine::IDENTITY
    }
    fn size(&self) -> (f64, f64) {
        (1000.0, 1000.0)
    }
    fn fill(&mut self, _: &BezPath, _: &Paint, _: bool) {
        self.fills += 1;
        self.inner_fills_in_blurs += usize::from(self.in_blur > 0);
    }
    fn fill_with_paint_transform(&mut self, p: &BezPath, paint: &Paint, e: bool, _: Affine) {
        self.fill(p, paint, e);
    }
    fn stroke(&mut self, _: &BezPath, _: &Stroke, _: &Paint) {}
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        self.blurs += 1;
        self.in_blur += 1;
        draw(self);
        self.in_blur -= 1;
    }
    fn push_clip(&mut self, _: &BezPath) {
        self.clips += 1;
    }
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {
        self.pictures += 1;
    }
    fn gray_image(&mut self, _: &Arc<Pixmap>, _: Affine) {
        self.grey_pictures += 1;
    }
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
}

fn solid(r: u8, g: u8, b: u8) -> Paint {
    Paint::Solid(Rgba::rgb(r, g, b))
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    Rect::new(x0, y0, x1, y1).to_path(0.1)
}

/// A drawing of every kind of step, 10 by 10 inches at 20 pixels to the inch (200 pixels square): a fill, a stroke, a gradient, a clip with
/// a fill inside it, a blur across the middle of the frame inside the clip, and a picture.
fn drawing<T: Target>(t: &mut T) {
    t.fill(&rect(1.0, 1.0, 6.0, 5.0), &solid(255, 0, 0), true);
    let mut line = BezPath::new();
    line.move_to((0.5, 9.5));
    line.curve_to((3.0, 2.0), (6.0, 12.0), (9.5, 0.5));
    t.stroke(&line, &Stroke::new(0.3).with_join(kurbo::Join::Miter), &solid(0, 0, 255));
    let gradient = Paint::Gradient(crate::painting::target::Gradient {
        kind: crate::painting::target::GradientKind::Linear { start: kurbo::Point::new(0.0, 0.0), end: kurbo::Point::new(10.0, 0.0) },
        stops: vec![
            crate::painting::target::GradientStop { offset: 0.0, color: Rgba::rgb(255, 255, 0) },
            crate::painting::target::GradientStop { offset: 1.0, color: Rgba::rgb(0, 128, 128) },
        ],
    });
    t.fill_with_paint_transform(&rect(6.0, 6.0, 9.5, 9.5), &gradient, false, Affine::translate((0.5, 0.0)));
    t.push_clip(&Circle::new((5.0, 5.0), 4.0).to_path(0.1));
    t.fill(&rect(0.0, 4.0, 10.0, 6.0), &solid(0, 160, 0), false);
    t.blurred(0.3, |t| t.fill(&rect(2.0, 3.0, 8.0, 7.5), &solid(40, 40, 40), true));
    t.pop_clip();
    let mut picture = Pixmap::new(2, 2);
    picture.data_as_u8_slice_mut().copy_from_slice(&[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255]);
    t.image(&Arc::new(picture), Affine::translate((0.0, 0.0)) * Affine::scale(0.02));
}

fn to_px() -> Affine {
    Affine::new([20.0, 0.0, 0.0, -20.0, 0.0, 200.0])
}

#[test]
fn a_picture_asked_for_in_grey_is_written_down_and_asked_for_in_grey_again() {
    let picture = Arc::new(Pixmap::new(2, 2));
    let mut recorder = Recorder::new(100, 100, Affine::IDENTITY);
    recorder.gray_image(&picture, Affine::IDENTITY);
    recorder.image(&picture, Affine::IDENTITY);
    let mut replayed = Count::default();
    replay(&recorder.finish().nodes, &mut replayed);
    assert_eq!((replayed.pictures, replayed.grey_pictures), (1, 1));
}

#[test]
fn a_recording_replayed_makes_the_pixels_the_drawing_makes() {
    let mut direct = Canvas::new(200, 200, to_px());
    drawing(&mut direct);
    let mut recorder = Recorder::new(200, 200, to_px());
    drawing(&mut recorder);
    let recording = recorder.finish();
    let mut again = Canvas::new(200, 200, to_px());
    replay(&recording.nodes, &mut again);
    let (a, b) = (direct.finish(), again.finish());
    assert!(a.iter().any(|&v| v != 0) && a == b, "the replay is the drawing");
}

#[test]
fn bands_of_a_recording_are_the_frame_at_every_thread_count_with_a_blur_across_every_edge() {
    let mut direct = Canvas::new(200, 200, to_px());
    drawing(&mut direct);
    let whole = direct.finish();
    let mut recorder = Recorder::new(200, 200, to_px());
    drawing(&mut recorder);
    let recording = recorder.finish();
    for threads in [2usize, 3, 7, 31] {
        let par = crate::Parallel::eager(threads);
        let (pixels, used) = crate::frames::par::raster(&recording, par, threads).unwrap();
        assert!(used > 1, "{threads} threads: the frame is drawn in bands");
        assert!(pixels == whole, "{threads} threads: the bands are the frame");
    }
}

#[test]
fn a_band_leaves_out_the_steps_that_cannot_reach_it_and_draws_a_blur_that_does_whole() {
    let mut recorder = Recorder::new(1000, 2000, Affine::IDENTITY);
    recorder.fill(&rect(0.0, 0.0, 1000.0, 100.0), &solid(1, 1, 1), true); // rows 0 to 100
    recorder.fill(&rect(0.0, 500.0, 1000.0, 600.0), &solid(2, 2, 2), true); // rows 500 to 600
    recorder.push_clip(&rect(0.0, 700.0, 1000.0, 800.0));
    recorder.fill(&rect(0.0, 0.0, 1000.0, 2000.0), &solid(3, 3, 3), true); // as tall as the frame, cut to rows 700 to 800
    recorder.pop_clip();
    // Three deviations of 10 pixels reach 42 rows (the transform's norm is the square root of two) and the tile slack 8 past what is blurred.
    recorder.blurred(10.0, |t| {
        t.fill(&rect(0.0, 1100.0, 100.0, 1110.0), &solid(4, 4, 4), true);
        t.fill(&rect(0.0, 1500.0, 100.0, 1510.0), &solid(5, 5, 5), true);
    });
    let recording = recorder.finish();
    let band = |first: f64, end: f64| {
        let mut count = Count::default();
        replay_within(&recording.nodes, Some(Rect::new(f64::NEG_INFINITY, first, f64::INFINITY, end)), &mut count);
        (count.fills, count.clips, count.blurs, count.inner_fills_in_blurs)
    };
    assert_eq!(band(450.0, 650.0), (1, 0, 0, 0), "only the fill in the band");
    assert_eq!(band(690.0, 710.0), (1, 1, 0, 0), "the clip that the band meets, with the fill in it");
    assert_eq!(band(1000.0, 1040.0), (0, 0, 0, 0), "between: nothing reaches it");
    assert_eq!(band(1540.0, 1545.0), (2, 0, 1, 2), "in the blur's reach of its second fill: the whole blur, the first fill far from the band too");
    let mut count = Count::default();
    replay(&recording.nodes, &mut count);
    assert_eq!((count.fills, count.clips, count.blurs), (5, 1, 1), "everywhere: all of it");
}

#[test]
fn a_blurs_reach_is_what_its_box_has_over_what_it_blurs() {
    let mut recorder = Recorder::new(100, 100, Affine::scale(2.0));
    recorder.blurred(1.5, |t| t.fill(&rect(10.0, 10.0, 20.0, 20.0), &solid(0, 0, 0), true));
    let recording = recorder.finish();
    // Three deviations of 1.5 paper inches at a scale of 2 (the transform's norm is 2 * sqrt 2 over the two axes), and the tile slack.
    let reach = recording.blur_reach();
    assert!(reach >= 9.0 + 8.0 - 1.0e-9, "at least three deviations in pixels and the slack: {reach}");
    assert!(reach <= 3.0 * 1.5 * 2.0 * 2.0_f64.sqrt() + 8.0 + 1.0e-9, "and no more than the norm of the scale gives: {reach}");
    assert_eq!(recording.blur_boxes().len(), 1);
    assert_eq!(Recording { width: 1, height: 1, to_px: Affine::IDENTITY, nodes: Vec::new() }.blur_reach(), 0.0);
}

#[test]
fn a_masked_layer_is_counted_with_its_mask_and_its_own_blur_as_the_rasteriser_makes_them_while_it_is_made() {
    // A layer of 400 by 300 pixels whose mask is blurred by 10 pixels (as soft edges' is) all over it and far past it. `vello_cpu` draws the
    // mask on a surface of the layer's size, makes the blur's layer that surface padded by three deviations rounded up to whole tiles (32
    // pixels) on every side, and blurs it with a scratch buffer as large. Beside it a layer of 100 pixels square with no blur of its own.
    let mut recorder = Recorder::new(1000, 1000, Affine::IDENTITY);
    recorder.push_mask(&Layer { area: Rect::new(100.0, 50.0, 500.0, 350.0), reach: 30.0, outside: false, opacity: 1.0 });
    recorder.blurred(10.0, |t| t.fill(&rect(-500.0, -500.0, 1500.0, 1500.0), &solid(255, 255, 255), false));
    recorder.mask_content();
    recorder.fill(&rect(100.0, 50.0, 500.0, 350.0), &solid(255, 0, 0), false);
    recorder.pop_mask();
    recorder.push_mask(&Layer { area: Rect::new(600.0, 600.0, 700.0, 700.0), reach: 0.0, outside: false, opacity: 1.0 });
    recorder.fill(&rect(600.0, 600.0, 700.0, 700.0), &solid(255, 255, 255), false);
    recorder.mask_content();
    recorder.fill(&rect(600.0, 600.0, 700.0, 700.0), &solid(0, 0, 255), false);
    recorder.pop_mask();
    let layers = recorder.finish().masked_layers();
    let [(_, kept, making), (_, plain_kept, plain_making)] = layers[..] else { panic!("two layers: {}", layers.len()) };
    assert_eq!(kept, 400 * 300, "what is kept is the layer's own size");
    let made = 400 * 300 + 2 * (400 + 2 * 32) * (300 + 2 * 32);
    assert!(making >= made, "the mask, the blur's layer and its scratch: {making} against {made}");
    // The blur's layer is cut to the surface and the recorder's reach past it (three deviations times the norm of the view, and 8 pixels of
    // slack), not to the fill that runs far past it.
    let reach = 3.0 * 10.0 * 2.0_f64.sqrt() + 8.0;
    let cut = ((400.0 + 2.0 * reach) * (300.0 + 2.0 * reach)) as u64;
    assert!(making <= 400 * 300 + 2 * cut + 2, "{making} past the surface and the reach, {cut} each");
    assert_eq!((plain_kept, plain_making), (100 * 100, 2 * 100 * 100), "a layer with no blur of its own: two buffers of its size");
}

#[test]
fn a_drawing_cut_short_inside_a_blur_leaves_what_follows_outside_it() {
    let mut recorder = Recorder::new(100, 100, Affine::IDENTITY);
    let mark = recorder.mark();
    recorder.push_clip(&rect(0.0, 0.0, 50.0, 50.0));
    let cut = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        recorder.blurred(1.0, |t| {
            t.fill(&rect(1.0, 1.0, 5.0, 5.0), &solid(9, 9, 9), true);
            panic!("cut short");
        });
    }));
    assert!(cut.is_err());
    assert_eq!(recorder.mark(), mark + 2, "the clip and the blur are open");
    recorder.rewind(mark);
    assert_eq!(recorder.mark(), mark);
    recorder.fill(&rect(60.0, 60.0, 70.0, 70.0), &solid(8, 8, 8), true);
    let recording = recorder.finish();
    // The clip holds the blur holding the first fill; the second fill is beside the clip at the top level.
    assert_eq!(recording.nodes.len(), 2);
    assert!(matches!(&recording.nodes[0].op, Op::Clip { inner, .. } if matches!(&inner[0].op, Op::Blur { inner, .. } if inner.len() == 1)));
    assert!(matches!(&recording.nodes[1].op, Op::Fill { .. }));
}

#[test]
fn a_recorder_counts_the_steps_it_is_given_nested_ones_too() {
    let mut recorder = Recorder::new(100, 100, Affine::IDENTITY);
    recorder.fill(&rect(0.0, 0.0, 1.0, 1.0), &solid(0, 0, 0), true);
    recorder.push_clip(&rect(0.0, 0.0, 50.0, 50.0));
    recorder.fill(&rect(1.0, 1.0, 2.0, 2.0), &solid(0, 0, 0), true);
    recorder.pop_clip();
    // Two fills and the clip that closed over one of them.
    assert_eq!(recorder.recorded(), 3);
}

/// A step that draws a page of letters holds the outlines of all of them: it is one step, and the memory of thousands.
#[test]
fn a_recorder_counts_a_long_path_for_the_memory_it_holds() {
    let long = |pieces: usize| {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        (1..pieces).for_each(|i| path.line_to((i as f64, 1.0)));
        path
    };
    let mut recorder = Recorder::new(100, 100, Affine::IDENTITY);
    recorder.fill(&long(1_600), &solid(0, 0, 0), true);
    assert_eq!(recorder.recorded(), 100);
    recorder.stroke(&long(800), &Stroke::new(1.0), &solid(0, 0, 0));
    recorder.push_clip(&long(1_600));
    recorder.fill_with_paint_transform(&long(3_200), &solid(0, 0, 0), true, Affine::IDENTITY);
    recorder.pop_clip();
    assert_eq!(recorder.recorded(), 450, "every path that a step or a clip holds");
}

#[test]
fn steps_written_down_elsewhere_are_added_inside_the_scope_that_is_open() {
    let mut elsewhere = Recorder::new(100, 100, Affine::IDENTITY);
    elsewhere.fill(&rect(0.0, 0.0, 10.0, 10.0), &solid(1, 1, 1), true);
    let nodes = elsewhere.into_nodes();
    let mut recorder = Recorder::new(100, 100, Affine::IDENTITY);
    recorder.push_clip(&rect(0.0, 0.0, 50.0, 50.0));
    recorder.append(nodes);
    let recording = recorder.finish();
    assert!(matches!(&recording.nodes[0].op, Op::Clip { inner, .. } if inner.len() == 1));
}
