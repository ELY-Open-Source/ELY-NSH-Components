//! 0840 AppointmentConfirm: generated from compose; renders and answers its checks.

use ely_nsh_medical::{AppointmentConfirmEvent, appointment_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_confirm().details(vec!["Dr. Eva Lund".into()]).on_confirm(move |e: &AppointmentConfirmEvent| { if let AppointmentConfirmEvent::Confirm(_, r) = e { said.set(format!("confirm {r}").into()) } })))
}

#[test]
fn appointment_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dr. Eva Lund").unwrap(), "missing {}; on screen: {:?}", "text:Dr. Eva Lund", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm true").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AC_ACTIONS".into(), "QV0S0".into()), ("AC_DETAILS".into(), "QV1S0".into()), ("AC_KEYS".into(), "QV2S0 | QV2S1".into()), ("AC_OFF".into(), "QV3S0".into()), ("AC_ON".into(), "QV4S0".into()), ("AC_REASON".into(), "QV5S0".into()), ("AC_REASON_HINT".into(), "QV6S0".into()), ("AC_REMIND".into(), "QV7S0".into()), ("AC_REMIND_HINT".into(), "QV8S0".into()), ("AC_TERMS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into()), ("AC_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_confirm().details(vec!["Dr. Eva Lund".into()]).on_confirm(move |e: &AppointmentConfirmEvent| { if let AppointmentConfirmEvent::Confirm(_, r) = e { said.set(format!("confirm {r}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_confirm().details(vec!["Dr. Eva Lund".into()]).on_confirm(move |e: &AppointmentConfirmEvent| { if let AppointmentConfirmEvent::Confirm(_, r) = e { said.set(format!("confirm {r}").into()) } })))
}

#[test]
fn appointment_confirm_overrides_copy() {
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
