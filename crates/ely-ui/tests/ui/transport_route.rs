//! 1024 TransportRoute: generated from compose; renders and answers its checks.

use ely_nsh_education::{transport_route};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transport_route().bus("12").stops(vec!["Depot".into(), "Elm St".into()]).times(vec!["07:10".into(), "07:22".into()]).current(0).on_alert(move |b: &bool| said.set(format!("alert {b}").into()))))
}

#[test]
fn transport_route_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ELM ST").unwrap(), "missing {}; on screen: {:?}", "text:ELM ST", app.screen().texts());
    app.press("label:Delay alerts").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert true").unwrap(), "missing {}; on screen: {:?}", "text:said:alert true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_ALERT".into(), "QV0S0".into()), ("TR_ALERT_HINT".into(), "QV1S0".into()), ("TR_ARRIVES".into(), "QV2S0".into()), ("TR_BUS".into(), "QV3S0".into()), ("TR_HERE".into(), "QV4S0".into()), ("TR_LABEL".into(), "QV5S0".into()), ("TR_NOW".into(), "QV6S0".into()), ("TR_OFF".into(), "QV7S0".into()), ("TR_ON".into(), "QV8S0".into()), ("TR_UNITS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transport_route().bus("12").stops(vec!["Depot".into(), "Elm St".into()]).times(vec!["07:10".into(), "07:22".into()]).current(0).on_alert(move |b: &bool| said.set(format!("alert {b}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transport_route().bus("12").stops(vec!["Depot".into(), "Elm St".into()]).times(vec!["07:10".into(), "07:22".into()]).current(0).on_alert(move |b: &bool| said.set(format!("alert {b}").into()))))
}

#[test]
fn transport_route_overrides_copy() {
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
