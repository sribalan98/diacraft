use super::*;
use serde_json::json;

#[test]
fn wizard_host_dispatch_uses_four_exact_catalogue_entries() {
    let routes: Vec<_> =
        crate::template::registered().iter().filter_map(|spec| StartupWizard::for_template(spec).map(|kind| (spec.id, kind.command()))).collect();
    assert_eq!(routes.len(), 4);
    for pair in [
        ("organization_chart_wizard", "orgchart.import"),
        ("drill_down_diagram", "drilldown.create"),
        ("space_plan", "spaceplan.setup"),
        ("web_site_map", "sitemap.create"),
    ] {
        assert!(routes.contains(&pair));
    }
    for input in [
        Value::Null,
        json!({}),
        json!({"empty":false}),
        json!({"empty":true,"input":{}}),
        json!({"input":[]}),
        json!({"input":{"records":"x".repeat(4*1024*1024)}}),
    ] {
        assert!(StartupWizard::SpacePlan.completion(&input).is_err());
    }
}

#[test]
fn wizard_host_refuses_unavailable_or_unrelated_builders_before_replacement() {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.rename", &json!({"id":1,"name":"Original"})).unwrap();
    let original = s.document().unwrap().clone();
    for params in [
        json!({"wizard":{"empty":true}}),
        json!({"template":"organization_chart","wizard":{"empty":true}}),
        json!({"template":"absent.diacraft-template","wizard":{"empty":true}}),
        json!({"template":"organization_chart_wizard","wizard":{"command":"page.add","input":{"name":"Other"}}}),
    ] {
        assert!(s.execute("file.new", &params).is_err());
        assert_eq!(s.document(), Some(&original));
    }
    if crate::find_command("orgchart.import").is_none() {
        let params = json!({"template":"organization_chart_wizard","wizard":{"input":{"records":[{"name":"Mina"}]}}});
        assert!(s.execute("file.new", &params).unwrap_err().to_string().contains("orgchart.import"));
        assert_eq!(s.document(), Some(&original));
    }
    assert_eq!(s.history().unwrap().undo_len(), 1);
}

#[test]
fn a_wizard_given_as_null_is_no_completed_wizard() {
    let progress = std::sync::Arc::new(Progress::default());
    let error = match Prepared::create(json!({"template":"organization_chart_wizard","wizard":null}), progress) {
        Ok(_) => panic!("a null wizard is no completed wizard"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("expected completed wizard parameters"), "{error}");
}

#[test]
fn wizard_host_stop_allows_the_site_builder_to_return_its_partial_drawing() {
    // The background completion is real. The site body's seed and HTTP counts have their
    // own fixture; the host must be able to accept a stopped, completed drawing.
    let progress = std::sync::Arc::new(Progress::default());
    progress.request_stop();
    assert!(!progress.stop_requested());
    let ready = Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress.clone()).unwrap();
    ready.session.report_wizard_progress("Scanning documents", true);
    assert_eq!(progress.status(), ("Scanning documents".to_owned(), true));
    progress.request_stop();
    assert!(ready.session.wizard_stop_requested());
    assert!(!ready.session.wizard_cancelled());
    let mut target = crate::Session::new();
    target.accept_wizard(ready).unwrap();
    assert_eq!(target.stencils().open_builtins(), ["orgchart"]);
    progress.cancel();
    assert!(Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress).is_err());
}

#[test]
fn wizard_host_cancelled_result_keeps_the_active_session_and_its_history() {
    use std::sync::Arc;
    let params = json!({"template":"organization_chart_wizard","wizard":{"empty":true}});
    let stop = Arc::new(Progress::default());
    let prepared = Prepared::create(params.clone(), Arc::clone(&stop)).unwrap();
    let mut active = crate::Session::new();
    active.execute("file.new", &json!({})).unwrap();
    active.execute("page.rename", &json!({"id":1,"name":"Keep"})).unwrap();
    let old = active.document().unwrap().clone();
    let journal = active.journal().to_vec();
    stop.cancel();
    assert!(active.accept_wizard(prepared).is_err());
    assert!(Prepared::create(params, stop).is_err());
    assert_eq!(active.journal(), journal);
    assert_eq!(active.document(), Some(&old));
    assert_eq!(active.history().unwrap().undo_len(), 1);
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]
    #[test]
    fn wizard_host_extra_envelope_fields_never_select_a_command(key in "[a-z._]{1,80}", value in proptest::prelude::any::<i64>()) {
        let mut object = json!({"empty":true});
        object[key] = json!(value);
        proptest::prop_assert!(StartupWizard::OrganizationChart.completion(&object).is_err());
    }
}
