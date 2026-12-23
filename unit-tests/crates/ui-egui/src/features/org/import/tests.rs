use diacraft_engine::Session;
use serde_json::json;

use super::DiacraftApp;

#[test]
fn a_completion_whose_input_is_not_an_object_is_refused_and_not_a_panic() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    let revision = app.session.revision();
    for input in [json!("x"), json!(3), json!(null)] {
        let result = app.finish_employee_import(1, revision, json!({"input": input}));
        assert!(result.is_err(), "{input:?}");
    }
}
