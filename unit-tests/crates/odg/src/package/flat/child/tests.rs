use super::Child;

impl Child {
    /// All eight, in the order.
    const ALL: [Child; 8] =
        [Child::Meta, Child::Settings, Child::Scripts, Child::FontFaceDecls, Child::Styles, Child::AutomaticStyles, Child::MasterStyles, Child::Body];

    /// The local name.
    fn local(self) -> &'static str {
        match self {
            Child::Meta => "meta",
            Child::Settings => "settings",
            Child::Scripts => "scripts",
            Child::FontFaceDecls => "font-face-decls",
            Child::Styles => "styles",
            Child::AutomaticStyles => "automatic-styles",
            Child::MasterStyles => "master-styles",
            Child::Body => "body",
        }
    }
}

#[test]
fn the_eight_children_are_told_by_local_name_in_order() {
    for (rank, child) in Child::ALL.into_iter().enumerate() {
        assert_eq!(child.rank(), rank);
        assert_eq!(Child::of(child.local()), Some(child));
    }
    assert_eq!(Child::of("document"), None);
}
