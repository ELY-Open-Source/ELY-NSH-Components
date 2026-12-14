//! 0785 DeliveryAttemptForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{DeliveryAttemptFormEvent, delivery_attempt_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_attempt_form().on_record(move |e: &DeliveryAttemptFormEvent| { let DeliveryAttemptFormEvent::Record(r, n, _) = e; said.set(format!("record {r} {n}").into()) })))
}

#[test]
fn delivery_attempt_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETURN TO SENDER").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG ATTEMPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DA_NEXT".into(), "QV0S0".into()), ("DA_NEXTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("DA_NOTE".into(), "QV2S0".into()), ("DA_NOTE_HINT".into(), "QV3S0".into()), ("DA_REASON".into(), "QV4S0".into()), ("DA_REASONS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("DA_RECORD".into(), "QV6S0".into()), ("DA_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_attempt_form().on_record(move |e: &DeliveryAttemptFormEvent| { let DeliveryAttemptFormEvent::Record(r, n, _) = e; said.set(format!("record {r} {n}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_attempt_form().on_record(move |e: &DeliveryAttemptFormEvent| { let DeliveryAttemptFormEvent::Record(r, n, _) = e; said.set(format!("record {r} {n}").into()) })))
}

#[test]
fn delivery_attempt_form_overrides_copy() {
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
