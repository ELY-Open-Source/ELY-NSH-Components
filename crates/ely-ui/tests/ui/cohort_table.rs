//! 1079 CohortTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{cohort_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cohort_table().cohorts(vec!["Jan".into()]).periods(vec!["M0".into(), "M1".into()]).users(vec![vec![100.0, 42.0]]).revenue(vec![vec![100.0, 61.0]]).on_metric(move |i: &u32| said.set(format!("metric {i}").into()))))
}

#[test]
fn cohort_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42.0%").unwrap(), "missing {}; on screen: {:?}", "text:42.0%", app.screen().texts());
    app.press("text:REVENUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:metric 1").unwrap(), "missing {}; on screen: {:?}", "text:said:metric 1", app.screen().texts());
    assert!(app.screen().matches("text:61.0%").unwrap(), "missing {}; on screen: {:?}", "text:61.0%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_ITEMS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CT_LABEL".into(), "QV1S0".into()), ("CT_LEGEND".into(), "QV2S0 | QV2S1".into()), ("CT_METRIC".into(), "QV3S0".into()), ("CT_METRICS".into(), "QV4S0 | QV4S1".into()), ("CT_SUMMARY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cohort_table().cohorts(vec!["Jan".into()]).periods(vec!["M0".into(), "M1".into()]).users(vec![vec![100.0, 42.0]]).revenue(vec![vec![100.0, 61.0]]).on_metric(move |i: &u32| said.set(format!("metric {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cohort_table().cohorts(vec!["Jan".into()]).periods(vec!["M0".into(), "M1".into()]).users(vec![vec![100.0, 42.0]]).revenue(vec![vec![100.0, 61.0]]).on_metric(move |i: &u32| said.set(format!("metric {i}").into()))))
}

#[test]
fn cohort_table_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
