use super::*;

#[test]
fn a_name_is_the_family_the_table_gives_it() {
    assert_eq!(Family::of(None), Family::Box);
    assert_eq!(Family::of(Some("label")), Family::Box);
    assert_eq!(Family::of(Some("hexagon")), Family::Hexagon);
    assert_eq!(Family::of(Some("datastore")), Family::Cylinder);
    assert_eq!(Family::of(Some("mxgraph.aws4.resourceIcon")), Family::Stand);
    assert_eq!(Family::of(Some("stencil(AAAA)")), Family::Stencil);
    assert_eq!(Family::of(Some("stencil(")), Family::Stand, "no payload and no bracket is no stencil");
    assert_eq!(Family::of(Some("Hexagon")), Family::Stand, "case counts");
}
