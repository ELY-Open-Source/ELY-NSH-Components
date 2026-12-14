//! 1003 BehaviorTracker: generated from compose; renders and answers its checks.

use ely_nsh_education::{BehaviorTrackerEvent, behavior_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(behavior_tracker().students(vec!["Omar".into(), "Lina".into()]).on_log(move |e: &BehaviorTrackerEvent| { if let BehaviorTrackerEvent::Log(s, b) = e { said.set(format!("log {s} {b}").into()) } })))
}

#[test]
fn behavior_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STRONG FOCUS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:log 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BT_FLAGS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("BT_FLAG_LABEL".into(), "QV1S0".into()), ("BT_KINDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("BT_LOG".into(), "QV3S0".into()), ("BT_LOG_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("BT_PRAISE".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("BT_PRAISE_LABEL".into(), "QV6S0".into()), ("BT_STUDENT".into(), "QV7S0".into()), ("BT_UNIT".into(), "QV8S0".into()), ("BT_WEEK".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(behavior_tracker().students(vec!["Omar".into(), "Lina".into()]).on_log(move |e: &BehaviorTrackerEvent| { if let BehaviorTrackerEvent::Log(s, b) = e { said.set(format!("log {s} {b}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(behavior_tracker().students(vec!["Omar".into(), "Lina".into()]).on_log(move |e: &BehaviorTrackerEvent| { if let BehaviorTrackerEvent::Log(s, b) = e { said.set(format!("log {s} {b}").into()) } })))
}

#[test]
fn behavior_tracker_overrides_copy() {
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
