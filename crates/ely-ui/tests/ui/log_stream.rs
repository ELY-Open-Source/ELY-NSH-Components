//! 1200 LogStream: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{log_stream};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(log_stream().services(vec!["api".into(), "web".into()]).sources(vec![0, 1]).lines(vec!["INFO: up".into(), "WARN: slow".into()]).live(true))))
}

#[test]
fn log_stream_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WEB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/up$/").unwrap(), "still shows {}; on screen: {:?}", "text:/up$/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_ALL".into(), "QV0S0".into()), ("LT_COUNT".into(), "QV1S0 {n}".into()), ("LT_FILTER_HINT".into(), "QV2S0".into()), ("LT_FOLLOW".into(), "QV3S0".into()), ("LT_LABEL".into(), "QV4S0".into()), ("LT_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("LT_LIVE".into(), "QV6S0".into()), ("LT_OFF".into(), "QV7S0".into()), ("LT_ON".into(), "QV8S0".into()), ("LT_PAUSED".into(), "QV9S0".into()), ("LT_SOURCE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(log_stream().services(vec!["api".into(), "web".into()]).sources(vec![0, 1]).lines(vec!["INFO: up".into(), "WARN: slow".into()]).live(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(log_stream().services(vec!["api".into(), "web".into()]).sources(vec![0, 1]).lines(vec!["INFO: up".into(), "WARN: slow".into()]).live(true))))
}

#[test]
fn log_stream_overrides_copy() {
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
