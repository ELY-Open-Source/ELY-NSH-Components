//! 2616 WebhookTrigger: generated from compose; renders and answers its checks.

use ely_nsh_ai::{webhook_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(webhook_trigger().url("hooks.example/wf/42").secret("s3cr3t").rows(vec![vec!["09:40".into(), "200".into(), "84".into()]]).on_test(move || said.set("test".into())))))
}

#[test]
fn webhook_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:84").unwrap(), "missing {}; on screen: {:?}", "text:84", app.screen().texts());
    app.press("text:SEND TEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WH_CALLS".into(), "QV0S0".into()), ("WH_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WH_COPY".into(), "QV2S0".into()), ("WH_EMPTY".into(), "QV3S0".into()), ("WH_METHOD".into(), "QV4S0".into()), ("WH_REVEAL".into(), "QV5S0".into()), ("WH_SECRET".into(), "QV6S0".into()), ("WH_SECRET_HINT".into(), "QV7S0".into()), ("WH_SORT".into(), "QV8S0 {column}".into()), ("WH_TEST".into(), "QV9S0".into()), ("WH_URL".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(webhook_trigger().url("hooks.example/wf/42").secret("s3cr3t").rows(vec![vec!["09:40".into(), "200".into(), "84".into()]]).on_test(move || said.set("test".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(webhook_trigger().url("hooks.example/wf/42").secret("s3cr3t").rows(vec![vec!["09:40".into(), "200".into(), "84".into()]]).on_test(move || said.set("test".into())))))
}

#[test]
fn webhook_trigger_overrides_copy() {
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
