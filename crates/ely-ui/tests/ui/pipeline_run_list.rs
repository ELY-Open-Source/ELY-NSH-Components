//! 1179 PipelineRunList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{pipeline_run_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_run_list().names(vec!["#41".into(), "#42".into()]).branches(vec!["main".into(), "dev".into()]).states(vec![0, 1]).minutes(vec![4.0, 6.5]).on_open(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn pipeline_run_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:#41").unwrap(), "still shows {}; on screen: {:?}", "text:#41", app.screen().texts());
    app.press("text:#42").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 1").unwrap(), "missing {}; on screen: {:?}", "text:said:run 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("PL_EMPTY".into(), "QV1S0".into()), ("PL_FILTER".into(), "QV2S0".into()), ("PL_FILTERS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PL_LABEL".into(), "QV4S0".into()), ("PL_MINUTES".into(), "QV5S0 {n}".into()), ("PL_SORT".into(), "QV6S0 {column}".into()), ("PL_STATES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("PL_TREND".into(), "QV8S0".into()), ("PL_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_run_list().names(vec!["#41".into(), "#42".into()]).branches(vec!["main".into(), "dev".into()]).states(vec![0, 1]).minutes(vec![4.0, 6.5]).on_open(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_run_list().names(vec!["#41".into(), "#42".into()]).branches(vec!["main".into(), "dev".into()]).states(vec![0, 1]).minutes(vec![4.0, 6.5]).on_open(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn pipeline_run_list_overrides_copy() {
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
