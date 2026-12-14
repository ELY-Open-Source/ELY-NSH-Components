//! 0897 RefillRequest: generated from compose; renders and answers its checks.

use ely_nsh_medical::{RefillRequestEvent, refill_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refill_request().medicines(vec!["Metformin".into()]).pharmacies(vec!["Apotek 1".into()]).on_send(move |e: &RefillRequestEvent| { let RefillRequestEvent::Send(m, _, _) = e; said.set(format!("send {}", m.len()).into()) })))
}

#[test]
fn refill_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:METFORMIN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RR_DELIVER".into(), "QV0S0".into()), ("RR_DELIVER_HINT".into(), "QV1S0".into()), ("RR_MEDICINES".into(), "QV2S0".into()), ("RR_OFF".into(), "QV3S0".into()), ("RR_ON".into(), "QV4S0".into()), ("RR_PHARMACY".into(), "QV5S0".into()), ("RR_SEND".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refill_request().medicines(vec!["Metformin".into()]).pharmacies(vec!["Apotek 1".into()]).on_send(move |e: &RefillRequestEvent| { let RefillRequestEvent::Send(m, _, _) = e; said.set(format!("send {}", m.len()).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refill_request().medicines(vec!["Metformin".into()]).pharmacies(vec!["Apotek 1".into()]).on_send(move |e: &RefillRequestEvent| { let RefillRequestEvent::Send(m, _, _) = e; said.set(format!("send {}", m.len()).into()) })))
}

#[test]
fn refill_request_overrides_copy() {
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
