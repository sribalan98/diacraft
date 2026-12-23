use super::super::*;
use crate::write::styling::fx::tests::*;

#[test]
fn the_element_of_a_gradient_has_two_colours_and_the_stops_only_where_they_say_more() {
    let two = gradient(0, 0, &[(0xff0000, 0), (0x0000ff, 1000)]).element("draw", "svg", "");
    assert_eq!(
        two,
        "<draw:gradient draw:name=\"DiaCraft_20_gradient_20_0_20_0_20_ff0000p0_20_0000ffp1000\" draw:display-name=\"DiaCraft gradient 0 0 ff0000p0 0000ffp1000\" draw:style=\"linear\" draw:start-color=\"#ff0000\" draw:end-color=\"#0000ff\" draw:start-intensity=\"100%\" draw:end-intensity=\"100%\" draw:angle=\"0deg\" draw:border=\"0%\"/>"
    );
    let three = gradient(0, 905, &[(0xff0000, 0), (0x00ff00, 250), (0x0000ff, 1000)]).element("draw", "svg", "");
    assert!(three.contains("draw:angle=\"90.5deg\"") && three.contains("xmlns:loext=\""), "{three}");
    assert!(three.contains("<loext:gradient-stop svg:offset=\"0.25\" loext:color-type=\"rgb\" loext:color-value=\"#00ff00\"/>"), "{three}");
    // A radial gradient starts at the outer edge: the last stop is the start colour, and the offsets run from it.
    let radial = gradient(3, 0, &[(0xff0000, 0), (0x00ff00, 250), (0x0000ff, 1000)]).element("draw", "svg", "");
    assert!(
        radial.contains("draw:start-color=\"#0000ff\" draw:end-color=\"#ff0000\"") && radial.contains("draw:cx=\"50%\" draw:cy=\"50%\""),
        "{radial}"
    );
    let at = |s: &str| radial.find(s).unwrap_or(usize::MAX);
    assert!(at("svg:offset=\"0\"") < at("svg:offset=\"0.75\"") && at("svg:offset=\"0.75\"") < at("svg:offset=\"1\""), "{radial}");
    // Two stops that are not at 0 and 1 are stops too (the colour holds beyond them).
    assert!(gradient(0, 0, &[(0xff0000, 250), (0x0000ff, 750)]).element("draw", "svg", "").contains("loext:gradient-stop"));
    // A layout with no form writes nothing; the path gradient is written as the rectangular one from the centre.
    let none = GradientKey { dir: 14, ..gradient(0, 0, &[(0, 0), (1, 1000)]) };
    assert_eq!(none.element("draw", "svg", ""), "");
    assert!(gradient(13, 0, &[(0, 0), (1, 1000)]).element("draw", "svg", "").contains("draw:style=\"rectangular\" draw:cx=\"50%\" draw:cy=\"50%\""));
}

/// A layout with a centre that LibreOffice ends sooner (measured) has its stops put at that many times their places, with DiaCraft's colour where the file's ramp ends.
#[test]
fn a_gradient_from_a_corner_has_its_stops_at_twice_their_places_and_the_colour_where_the_file_ends() {
    let key = gradient(1, 0, &[(0xff0000, 0), (0x0000ff, 1000)]);
    // The colour at half the way is the blend of the two.
    assert_eq!(key.colour_at(500.0), 0x800080);
    assert_eq!(key.colour_at(0.0), 0xff0000);
    assert_eq!(key.colour_at(2000.0), 0x0000ff);
    assert_eq!(key.ramp(), vec![(0, 0xff0000), (1000, 0x800080)]);
    let el = key.element("draw", "svg", "");
    assert!(el.contains("draw:start-color=\"#800080\" draw:end-color=\"#ff0000\"") && !el.contains("loext"), "{el}");
    // Stops past the middle are left out, and one before it is where twice its place says.
    let three = gradient(1, 0, &[(0xff0000, 0), (0x00ff00, 200), (0x0000ff, 1000)]);
    let ramp = three.ramp();
    assert_eq!(ramp.len(), 3, "{ramp:?}");
    assert_eq!((ramp[0], ramp[1].0), ((0, 0xff0000), 400));
    assert_eq!(ramp[2].0, 1000);
    // From the middle of an edge the file ends a little sooner; from the centre not at all.
    assert_eq!(gradient(3, 0, &[(0xff0000, 0), (0x0000ff, 1000)]).ramp(), vec![(0, 0xff0000), (1000, 0x0000ff)]);
    assert_eq!(gradient(5, 0, &[(0xff0000, 0), (0x0000ff, 1000)]).ramp().last().map(|r| r.0), Some(1000));
    assert!(gradient(5, 0, &[(0xff0000, 0), (0x0000ff, 1000)]).ramp().last().is_some_and(|r| r.1 != 0x0000ff));
    // A linear gradient is not remapped.
    assert_eq!(gradient(0, 0, &[(0xff0000, 0), (0x0000ff, 1000)]).ramp(), vec![(0, 0xff0000), (1000, 0x0000ff)]);
}
