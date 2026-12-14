//! 0776 AppointmentWindow: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{AppointmentWindowEvent, appointment_window};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_window().opens("06:00").closes("18:00").on_confirm(move |e: &AppointmentWindowEvent| { let AppointmentWindowEvent::Confirm(_, f, t) = e; said.set(format!("confirm {f} {t}").into()) })))
}

#[test]
fn appointment_window_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM SLOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm 06:00 18:00").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm 06:00 18:00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AW_BAD".into(), "QV0S0".into()), ("AW_BAD_BODY".into(), "QV1S0".into()), ("AW_CONFIRM".into(), "QV2S0".into()), ("AW_CONTROLS".into(), "QV3S0 | QV3S1".into()), ("AW_DAY".into(), "QV4S0".into()), ("AW_FROM".into(), "QV5S0".into()), ("AW_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("AW_TO".into(), "QV7S0".into()), ("AW_WEEKDAYS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_window().opens("06:00").closes("18:00").on_confirm(move |e: &AppointmentWindowEvent| { let AppointmentWindowEvent::Confirm(_, f, t) = e; said.set(format!("confirm {f} {t}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_window().opens("06:00").closes("18:00").on_confirm(move |e: &AppointmentWindowEvent| { let AppointmentWindowEvent::Confirm(_, f, t) = e; said.set(format!("confirm {f} {t}").into()) })))
}

#[test]
fn appointment_window_overrides_copy() {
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
