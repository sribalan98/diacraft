use super::*;
use crate::app::DiacraftApp;

#[test]
fn a_report_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    use std::sync::Arc;

    let failing: crate::files::export::ExportPicker = Arc::new(|_| panic!("the dialog could not be started"));
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_csv_picker(failing);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.open_reports_dialog(None).expect("the dialog");
    app.open_run_step();
    app.browse_report_file(&ctx);
    for _ in 0..200 {
        let step = app.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()).expect("the step is open");
        step.take_pick(&ctx);
        if step.pick.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let said = app.reports_dialog_run();
    assert_eq!(said["message"], "The file chooser closed.", "{said}");
    assert!(app.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).is_some_and(|step| step.pick.is_none()), "no dialog is left waiting");
}
