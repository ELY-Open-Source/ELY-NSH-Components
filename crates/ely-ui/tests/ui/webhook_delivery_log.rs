//! 1129 WebhookDeliveryLog: generated from compose; renders and answers its checks.

use ely_nsh_saas::{webhook_delivery_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(webhook_delivery_log().times(vec!["10:02".into(), "10:05".into()]).events(vec!["invoice.paid".into(), "seat.added".into()]).codes(vec![200, 500]).durations(vec![120.0, 3000.0]).payloads(vec!["{}".into(), "{}".into()]).on_redeliver(move |i: &u32| said.set(format!("again {i}").into())))))
}

#[test]
fn webhook_delivery_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:seat.added").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REDELIVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again 1").unwrap(), "missing {}; on screen: {:?}", "text:said:again 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WD_COLLAPSE".into(), "QV0S0".into()), ("WD_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("WD_COPIED".into(), "QV2S0".into()), ("WD_COPY".into(), "QV3S0".into()), ("WD_EMPTY".into(), "QV4S0".into()), ("WD_EXPAND".into(), "QV5S0".into()), ("WD_FILTER".into(), "QV6S0".into()), ("WD_LABEL".into(), "QV7S0".into()), ("WD_OUTCOMES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("WD_PAYLOAD".into(), "QV9S0".into()), ("WD_RESEND".into(), "QV10S0".into()), ("WD_SORT".into(), "QV11S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(webhook_delivery_log().times(vec!["10:02".into(), "10:05".into()]).events(vec!["invoice.paid".into(), "seat.added".into()]).codes(vec![200, 500]).durations(vec![120.0, 3000.0]).payloads(vec!["{}".into(), "{}".into()]).on_redeliver(move |i: &u32| said.set(format!("again {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(webhook_delivery_log().times(vec!["10:02".into(), "10:05".into()]).events(vec!["invoice.paid".into(), "seat.added".into()]).codes(vec![200, 500]).durations(vec![120.0, 3000.0]).payloads(vec!["{}".into(), "{}".into()]).on_redeliver(move |i: &u32| said.set(format!("again {i}").into())))))
}

#[test]
fn webhook_delivery_log_overrides_copy() {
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
