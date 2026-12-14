//! 1199 LogSearch: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{log_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(log_search().services(vec!["api".into()]).sources(vec![0, 0]).times(vec!["10:00".into(), "10:01".into()]).levels(vec![0, 2]).messages(vec!["started".into(), "timeout".into()]).on_open(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn log_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:timeout").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 1").unwrap(), "missing {}; on screen: {:?}", "text:said:line 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LS_ALL".into(), "QV0S0".into()), ("LS_CHART".into(), "QV1S0".into()), ("LS_CLEAR".into(), "QV2S0".into()), ("LS_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("LS_EMPTY".into(), "QV4S0".into()), ("LS_GO".into(), "QV5S0".into()), ("LS_HINT".into(), "QV6S0".into()), ("LS_LABEL".into(), "QV7S0".into()), ("LS_LEVELS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("LS_LINES".into(), "QV9S0".into()), ("LS_RECENT".into(), "QV10S0".into()), ("LS_SCOPE".into(), "QV11S0".into()), ("LS_SORT".into(), "QV12S0 {column}".into()), ("LS_UNIT".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(log_search().services(vec!["api".into()]).sources(vec![0, 0]).times(vec!["10:00".into(), "10:01".into()]).levels(vec![0, 2]).messages(vec!["started".into(), "timeout".into()]).on_open(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(log_search().services(vec!["api".into()]).sources(vec![0, 0]).times(vec!["10:00".into(), "10:01".into()]).levels(vec![0, 2]).messages(vec!["started".into(), "timeout".into()]).on_open(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn log_search_overrides_copy() {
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
