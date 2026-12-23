use super::*;

use egui::{Context, Pos2, Rect, pos2, vec2};

#[test]
fn editor_crop_respects_the_adapter_before_rendering() {
    let ctx = Context::default();
    let rect = Rect::from_min_max(pos2(-1.5, 1.5), pos2(12.0, 12.0));
    let within = Rect::from_min_max(pos2(-4.0, 0.0), pos2(10.0, 6.0));
    let crop = |limit| {
        ctx.input_mut(|i| i.max_texture_side = limit);
        texture_pixels(&ctx, rect, within)
    };
    assert_eq!(crop(4), Some((Rect::from_min_max(pos2(-2.0, 1.0), pos2(2.0, 5.0)), [(-2i32) as u32, 1, 4, 4])));
    assert_eq!(crop(8), Some((Rect::from_min_max(pos2(-2.0, 1.0), pos2(6.0, 6.0)), [(-2i32) as u32, 1, 8, 5])));
    assert_eq!(crop(512), pixels(rect, within, 1.0));
    assert_eq!(crop(0), None);
}

#[test]
fn pixels_at_the_largest_density_rounds_the_logical_extent() {
    // 4096 / ((2 - 2^-23) * 2^127) rounds to the f32 just above 2^-116.
    let rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    let end = f32::from_bits(0x0580_0001);
    assert_eq!(pixels(rect, rect, f32::MAX), Some((Rect::from_min_max(Pos2::ZERO, pos2(end, end)), [0, 0, 4096, 4096])));
}

#[test]
fn pixels_rejects_overflow_in_device_coordinates() {
    // Both horizontal endpoints overflow. The vertical span is an ordinary two pixels.
    let rect = Rect::from_min_max(pos2(f32::MAX / 2.0, 0.0), pos2(f32::MAX, 0.5));
    assert_eq!(pixels(rect, rect, 4.0), None);
}

#[test]
fn pixels_rejects_overflow_converting_one_pixel_back_to_points() {
    let rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    assert_eq!(pixels(rect, rect, f32::MIN_POSITIVE / 4.0), None);
}

#[test]
fn pixels_rejects_overflow_adding_a_finite_logical_size() {
    // At this scale the bottom rounds up to four pixels. The logical top and
    // one-pixel height are finite separately, but their sum exceeds f32::MAX.
    let ppp = f32::MIN_POSITIVE;
    let rect = Rect::from_min_max(pos2(0.0, 3.0 / ppp), pos2(1.0, f32::MAX));
    assert_eq!(pixels(rect, rect, ppp), None);
}

#[test]
fn pixels_clips_rounds_outward_and_caps_the_texture() {
    let rect = Rect::from_min_max(pos2(-20.0, -0.5), pos2(20.0, 9000.0));
    let within = Rect::from_min_max(pos2(-3.5, -1.0), pos2(3.5, 8000.0));
    let screen = Rect::from_min_max(pos2(-4.0, -0.8), pos2(4.0, 3276.0));
    assert_eq!(pixels(rect, within, 1.25), Some((screen, [(-5i32) as u32, (-1i32) as u32, 10, 4096])));
    assert_eq!(pixels(rect, within.translate(vec2(100.0, 0.0)), 1.25), None);
}

#[test]
fn pixels_clips_large_projected_bounds_to_the_canvas_before_scaling() {
    let rect = Rect::from_min_max(pos2(-f32::MAX, -f32::MAX), pos2(f32::MAX, f32::MAX));
    let canvas = Rect::from_min_max(pos2(280.0, 120.0), pos2(1440.0, 1000.0));
    assert_eq!(pixels(rect, canvas, 1.25), Some((canvas, [350, 150, 1450, 1100])));
}
