//! 0831 SymptomChecker: generated from compose; renders and answers its checks.

use ely_nsh_medical::{symptom_checker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(symptom_checker().symptoms(vec!["Fever".into(), "Cough".into()])))
}

#[test]
fn symptom_checker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:UNDER A DAY").unwrap(), "missing {}; on screen: {:?}", "text:UNDER A DAY", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_ADVICE".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SC_ADVICE_BODY".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SC_BACK".into(), "QV2S0".into()), ("SC_DURATIONS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SC_FINISH".into(), "QV4S0".into()), ("SC_HOW_BAD".into(), "QV5S0".into()), ("SC_HOW_LONG".into(), "QV6S0".into()), ("SC_NEXT".into(), "QV7S0".into()), ("SC_PICK".into(), "QV8S0".into()), ("SC_SCALE".into(), "QV9S0 {n} {total}".into()), ("SC_STEP".into(), "QV10S0 {n} {total}".into()), ("SC_STEPS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into()), ("SC_STEP_LABEL".into(), "QV12S0 {n} {total} {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(symptom_checker().symptoms(vec!["Fever".into(), "Cough".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(symptom_checker().symptoms(vec!["Fever".into(), "Cough".into()])))
}

#[test]
fn symptom_checker_overrides_copy() {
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
