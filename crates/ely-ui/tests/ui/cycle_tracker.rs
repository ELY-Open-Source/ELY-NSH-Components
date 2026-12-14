//! 0922 CycleTracker: generated from compose; renders and answers its checks.

use ely_nsh_medical::{cycle_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_tracker().day(3).cycle(28).period(5).symptoms(vec!["CRAMPS".into()]).on_log(move |v: &Vec<String>| said.set(format!("log {}", v.len()).into()))))
}

#[test]
fn cycle_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CRAMPS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG TODAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log 1").unwrap(), "missing {}; on screen: {:?}", "text:said:log 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CY_DAY".into(), "QV0S0".into()), ("CY_DONE".into(), "QV1S0".into()), ("CY_LENGTH".into(), "QV2S0 {n}".into()), ("CY_LOG".into(), "QV3S0".into()), ("CY_NEXT".into(), "QV4S0".into()), ("CY_NOW".into(), "QV5S0".into()), ("CY_PHASES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("CY_STEP".into(), "QV7S0 {n} {total} {name} {state}".into()), ("CY_SYMPTOMS".into(), "QV8S0".into()), ("CY_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_tracker().day(3).cycle(28).period(5).symptoms(vec!["CRAMPS".into()]).on_log(move |v: &Vec<String>| said.set(format!("log {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_tracker().day(3).cycle(28).period(5).symptoms(vec!["CRAMPS".into()]).on_log(move |v: &Vec<String>| said.set(format!("log {}", v.len()).into()))))
}

#[test]
fn cycle_tracker_overrides_copy() {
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
