//! 0915 BloodPressureLog: generated from compose; renders and answers its checks.

use ely_nsh_medical::{BloodPressureLogEvent, blood_pressure_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(blood_pressure_log().times(vec!["08:00".into()]).systolic(vec![118.0]).diastolic(vec![76.0]).on_add(move |e: &BloodPressureLogEvent| { let BloodPressureLogEvent::Add(s, d) = e; said.set(format!("add {s} {d}").into()) })))
}

#[test]
fn blood_pressure_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:118/76").unwrap(), "missing {}; on screen: {:?}", "text:118/76", app.screen().texts());
    app.press("text:ADD READING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 120 80").unwrap(), "missing {}; on screen: {:?}", "text:said:add 120 80", app.screen().texts());
    assert!(app.screen().matches("text:120/80").unwrap(), "missing {}; on screen: {:?}", "text:120/80", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BP_ADD".into(), "QV0S0".into()), ("BP_CHART".into(), "QV1S0".into()), ("BP_CLASSES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("BP_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("BP_DIA".into(), "QV4S0".into()), ("BP_EMPTY".into(), "QV5S0".into()), ("BP_MMHG".into(), "QV6S0".into()), ("BP_NOW".into(), "QV7S0".into()), ("BP_SERIES".into(), "QV8S0 | QV8S1".into()), ("BP_SYS".into(), "QV9S0".into()), ("BP_TABLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(blood_pressure_log().times(vec!["08:00".into()]).systolic(vec![118.0]).diastolic(vec![76.0]).on_add(move |e: &BloodPressureLogEvent| { let BloodPressureLogEvent::Add(s, d) = e; said.set(format!("add {s} {d}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(blood_pressure_log().times(vec!["08:00".into()]).systolic(vec![118.0]).diastolic(vec![76.0]).on_add(move |e: &BloodPressureLogEvent| { let BloodPressureLogEvent::Add(s, d) = e; said.set(format!("add {s} {d}").into()) })))
}

#[test]
fn blood_pressure_log_overrides_copy() {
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
