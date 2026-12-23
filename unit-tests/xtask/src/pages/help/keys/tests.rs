use super::Keys;

#[test]
fn a_control_declared_in_the_control_module_is_seen() {
    let keys = Keys::scan(&crate::root()).unwrap();
    let bring = keys.control("MiniBringToFront");
    assert_eq!((bring.label.as_deref(), bring.pc.as_deref(), bring.mac.as_deref()), (Some("Bring to Front"), Some("Ctrl+Shift+F"), Some("⇧⌘F")));
    let reroute = keys.control("ConnectorRerouteFreely");
    assert_eq!(reroute.label.as_deref(), Some("Reroute Freely"));
}
