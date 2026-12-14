//! 0541 RefundRequestForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{refund_request_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_request_form().items(vec!["LAMP".into()])))
}

#[test]
fn refund_request_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP").unwrap(), "missing {}; on screen: {:?}", "text:LAMP", app.screen().texts());
    assert!(app.screen().matches("text:REFUND REASON").unwrap(), "missing {}; on screen: {:?}", "text:REFUND REASON", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RR_DESTINATIONS".into(), "QV0S0 | QV0S1".into()), ("RR_DESTINATION_HINTS".into(), "QV1S0 | QV1S1".into()), ("RR_ITEMS".into(), "QV2S0".into()), ("RR_NOTE".into(), "QV3S0".into()), ("RR_NOTE_HINT".into(), "QV4S0".into()), ("RR_PICK".into(), "QV5S0".into()), ("RR_REASON".into(), "QV6S0".into()), ("RR_REASONS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("RR_SEND".into(), "QV8S0".into()), ("RR_TITLE".into(), "QV9S0".into()), ("RR_TO".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_request_form().items(vec!["LAMP".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_request_form().items(vec!["LAMP".into()])))
}

#[test]
fn refund_request_form_overrides_copy() {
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
