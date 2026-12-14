//! 0817 PatientHomeHeader: generated from compose; renders and answers its checks.

use ely_nsh_medical::{patient_home_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_home_header().name("Ingrid").next("TUE 14:30 · DR. LUND").unread(2).on_action(move |i: &u32| { said.set(format!("action {i}").into()) })))
}

#[test]
fn patient_home_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TUE 14:30 · DR. LUND").unwrap(), "missing {}; on screen: {:?}", "text:TUE 14:30 · DR. LUND", app.screen().texts());
    app.press("label:Settings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 1").unwrap(), "missing {}; on screen: {:?}", "text:said:action 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_GREETING".into(), "QV0S0 {name}".into()), ("PH_KEYS".into(), "QV1S0 | QV1S1".into()), ("PH_UNREAD".into(), "QV2S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_home_header().name("Ingrid").next("TUE 14:30 · DR. LUND").unread(2).on_action(move |i: &u32| { said.set(format!("action {i}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_home_header().name("Ingrid").next("TUE 14:30 · DR. LUND").unread(2).on_action(move |i: &u32| { said.set(format!("action {i}").into()) })))
}

#[test]
fn patient_home_header_overrides_copy() {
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
