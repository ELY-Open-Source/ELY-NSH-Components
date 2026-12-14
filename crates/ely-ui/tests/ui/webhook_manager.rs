//! 1128 WebhookManager: generated from compose; renders and answers its checks.

use ely_nsh_saas::{webhook_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(webhook_manager().urls(vec!["https://a.io/hook".into()]).events(vec![vec!["invoice.paid".into()]]).states(vec![1]).kinds(vec!["invoice.paid".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn webhook_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:https://a.io/hook").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WH_ADD".into(), "QV0S0".into()), ("WH_COLLAPSE".into(), "QV1S0 {name}".into()), ("WH_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("WH_EMPTY".into(), "QV3S0".into()), ("WH_EVENTS".into(), "QV4S0".into()), ("WH_EXPAND".into(), "QV5S0 {name}".into()), ("WH_LABEL".into(), "QV6S0".into()), ("WH_NEW".into(), "QV7S0".into()), ("WH_NEW_HINT".into(), "QV8S0".into()), ("WH_SORT".into(), "QV9S0 {column}".into()), ("WH_STATES".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("WH_URL".into(), "QV11S0".into()), ("WH_URL_HINT".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(webhook_manager().urls(vec!["https://a.io/hook".into()]).events(vec![vec!["invoice.paid".into()]]).states(vec![1]).kinds(vec!["invoice.paid".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(webhook_manager().urls(vec!["https://a.io/hook".into()]).events(vec![vec!["invoice.paid".into()]]).states(vec![1]).kinds(vec!["invoice.paid".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn webhook_manager_overrides_copy() {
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
