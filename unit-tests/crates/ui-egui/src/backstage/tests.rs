use super::*;

#[test]
fn each_entry_of_the_rail_names_the_command_a_press_runs() {
    let named: Vec<(&str, Option<&str>)> = TOP.iter().chain(BOTTOM.iter()).map(|entry| (entry.label, command_of(*entry))).collect();
    assert_eq!(
        named,
        [
            ("Home", None),
            ("New", Some("file.new")),
            ("Open", Some("window.openView")),
            ("Info", Some("document.properties")),
            ("Save", Some("file.save")),
            ("Save As", Some("file.save_as")),
            ("Print", Some("print.start")),
            ("Export", Some("file.export")),
            ("Recover", Some("window.recover")),
            ("Account", None),
            ("About", Some("app.about")),
            ("Feedback", None),
            ("Options", Some("window.options")),
        ]
    );
}
