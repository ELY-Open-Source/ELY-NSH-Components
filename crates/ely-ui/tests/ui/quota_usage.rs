//! 1253 QuotaUsage: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{quota_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(quota_usage().names(vec!["vCPUs".into(), "IPs".into()]).used(vec![10.0, 9.0]).limits(vec![100.0, 10.0]).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn quota_usage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST INCREASE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask 1").unwrap(), "missing {}; on screen: {:?}", "text:said:ask 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QU_FORMAT".into(), "QV0S0 {used} {limit}".into()), ("QU_OK".into(), "QV1S0".into()), ("QU_REQUEST".into(), "QV2S0".into()), ("QU_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(quota_usage().names(vec!["vCPUs".into(), "IPs".into()]).used(vec![10.0, 9.0]).limits(vec![100.0, 10.0]).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(quota_usage().names(vec!["vCPUs".into(), "IPs".into()]).used(vec![10.0, 9.0]).limits(vec![100.0, 10.0]).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn quota_usage_overrides_copy() {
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
