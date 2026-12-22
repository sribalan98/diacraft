use super::seams::all;
use super::*;

/// All the pictures together are at most 600,000 bytes: the browser downloads them with the program.
#[test]
fn the_pictures_together_are_within_the_cap() {
    let total: usize = all().map(|(_, png)| png.len()).sum();
    assert!(total <= 600_000, "the pictures of the templates take {total} bytes, past the cap of 600,000");
    assert!(all().count() > 0, "the table holds pictures");
}

/// Every picture reads, in the generator's layout, on the frame's paper, and is no blank paper; each is a template the catalogue lists, once.
#[test]
fn every_picture_reads_as_two_sizes_of_a_drawing_on_the_frames_paper() {
    let listed: Vec<&str> = diacraft_engine::template::templates().iter().map(|t| t.id).collect();
    let mut seen = std::collections::HashSet::new();
    for (id, bytes) in all() {
        assert!(listed.contains(&id), "{id} is not a template the catalogue lists");
        assert!(seen.insert(id), "{id} has two pictures");
        let (once, twice) = decode(bytes).unwrap_or_else(|| panic!("{id}: the picture does not read"));
        assert_eq!((once.size, twice.size), (ONCE, TWICE), "{id}");
        let paper = crate::theme::folio::PAPER;
        for image in [&once, &twice] {
            assert_eq!(image.pixels[0], paper, "{id}: the corner is the frame's paper");
            // A diagram of thin lines draws few pixels (a schematic, a checklist): more than one in a hundred is no blank sheet.
            let drawn = image.pixels.iter().filter(|p| **p != paper).count();
            assert!(drawn * 100 > image.pixels.len(), "{id}: only {drawn} pixels are drawn");
        }
    }
}

/// Every template the catalogue lists has its picture, but the Blank drawing, which keeps its plain page.
#[test]
fn every_template_but_the_blank_drawing_has_a_picture() {
    let missing: Vec<&str> =
        diacraft_engine::template::templates().iter().map(|t| t.id).filter(|id| *id != "blank_drawing" && png(id).is_none()).collect();
    assert!(missing.is_empty(), "templates with no picture: {missing:?}");
    assert!(png("blank_drawing").is_none(), "the Blank drawing keeps its plain page");
}

#[test]
fn bytes_that_are_no_picture_of_the_layout_read_as_none() {
    assert!(decode(b"not a picture").is_none());
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 4, 4);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[200; 48]).unwrap();
    }
    assert!(decode(&bytes).is_none(), "a PNG of another size");
    assert!(png("no_such_template").is_none());
}

/// On a tile at 100% the small picture is shown at its own pixels, at 200% the large one at its own, and on the larger window of the detail, or at 125%,
/// the large one fitted to the window.
#[test]
fn the_size_that_fits_is_shown() {
    let tile = Rect::from_min_size(pos2(0.0, 0.0), vec2(114.56, 72.96));
    assert_eq!(shown_size(tile, 1.0), (vec2(112.0, 70.0), false));
    assert_eq!(shown_size(tile, 2.0), (vec2(112.0, 70.0), true));
    let (size, twice) = shown_size(tile, 1.25);
    assert!(twice && (size.x - 114.56).abs() < 0.01, "{size:?}");
    let detail = Rect::from_min_size(pos2(0.0, 0.0), vec2(179.0, 114.0));
    let (size, twice) = shown_size(detail, 1.0);
    assert!(twice && (size.x - 179.0).abs() < 0.01 && (size.y - 179.0 / 1.6).abs() < 0.01, "{size:?}");
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 25.0));
    assert_eq!(shown_size(small, 1.0), (vec2(40.0, 25.0), false), "a window smaller than the small picture shows it fitted");
}
