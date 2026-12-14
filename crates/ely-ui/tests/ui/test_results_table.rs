//! 1184 TestResultsTable: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{test_results_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(test_results_table().tests(vec!["parses".into(), "renders".into()]).suites(vec!["core".into(), "ui".into()]).results(vec![0, 1]).millis(vec![12.0, 40.0]).on_open(move |i: &u32| said.set(format!("test {i}").into())))))
}

#[test]
fn test_results_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:parses").unwrap(), "still shows {}; on screen: {:?}", "text:parses", app.screen().texts());
    app.press("text:renders").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test 1").unwrap(), "missing {}; on screen: {:?}", "text:said:test 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_CHART".into(), "QV0S0".into()), ("TR_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("TR_EMPTY".into(), "QV2S0".into()), ("TR_LABEL".into(), "QV3S0".into()), ("TR_MILLIS".into(), "QV4S0 {n}".into()), ("TR_RESULTS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("TR_SHOW".into(), "QV6S0".into()), ("TR_SORT".into(), "QV7S0 {column}".into()), ("TR_TOTAL".into(), "QV8S0".into()), ("TR_UNIT".into(), "QV9S0".into()), ("TR_VIEWS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(test_results_table().tests(vec!["parses".into(), "renders".into()]).suites(vec!["core".into(), "ui".into()]).results(vec![0, 1]).millis(vec![12.0, 40.0]).on_open(move |i: &u32| said.set(format!("test {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(test_results_table().tests(vec!["parses".into(), "renders".into()]).suites(vec!["core".into(), "ui".into()]).results(vec![0, 1]).millis(vec![12.0, 40.0]).on_open(move |i: &u32| said.set(format!("test {i}").into())))))
}

#[test]
fn test_results_table_overrides_copy() {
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
