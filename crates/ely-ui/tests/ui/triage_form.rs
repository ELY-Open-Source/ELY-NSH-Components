//! 0870 TriageForm: generated from compose; renders and answers its checks.

use ely_nsh_medical::{TriageFormEvent, triage_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(triage_form().on_triage(move |e: &TriageFormEvent| { let TriageFormEvent::Triage(l, _, _) = e; said.set(format!("triage {l}").into()) })))
}

#[test]
fn triage_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEVEL 1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT TRIAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:triage 0").unwrap(), "missing {}; on screen: {:?}", "text:said:triage 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_BPM".into(), "QV0S0".into()), ("TF_CELSIUS".into(), "QV1S0".into()), ("TF_COMPLAINT".into(), "QV2S0".into()), ("TF_COMPLAINT_HINT".into(), "QV3S0".into()), ("TF_LEVEL".into(), "QV4S0".into()), ("TF_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("TF_LEVEL_HINTS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into()), ("TF_MMHG".into(), "QV7S0".into()), ("TF_PULSE".into(), "QV8S0".into()), ("TF_SEND".into(), "QV9S0".into()), ("TF_SYSTOLIC".into(), "QV10S0".into()), ("TF_TEMP".into(), "QV11S0".into()), ("TF_TITLE".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(triage_form().on_triage(move |e: &TriageFormEvent| { let TriageFormEvent::Triage(l, _, _) = e; said.set(format!("triage {l}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(triage_form().on_triage(move |e: &TriageFormEvent| { let TriageFormEvent::Triage(l, _, _) = e; said.set(format!("triage {l}").into()) })))
}

#[test]
fn triage_form_overrides_copy() {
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
