//! 1004 OfficeHours: generated from compose; renders and answers its checks.

use ely_nsh_education::{office_hours};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(office_hours().link("meet.example.org/lund").on_bookings(move |b: &bool| said.set(format!("open {b}").into()))))
}

#[test]
fn office_hours_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:meet.example.org/lund").unwrap(), "missing {}; on screen: {:?}", "text:meet.example.org/lund", app.screen().texts());
    app.press("label:Accept bookings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open true").unwrap(), "missing {}; on screen: {:?}", "text:said:open true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OH_COPY".into(), "QV0S0".into()), ("OH_LABEL".into(), "QV1S0".into()), ("OH_NOW".into(), "QV2S0".into()), ("OH_OFF".into(), "QV3S0".into()), ("OH_ON".into(), "QV4S0".into()), ("OH_TAKING".into(), "QV5S0".into()), ("OH_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(office_hours().link("meet.example.org/lund").on_bookings(move |b: &bool| said.set(format!("open {b}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(office_hours().link("meet.example.org/lund").on_bookings(move |b: &bool| said.set(format!("open {b}").into()))))
}

#[test]
fn office_hours_overrides_copy() {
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
