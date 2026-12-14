//! 1069 UsageQuotaBar: generated from compose; renders and answers its checks.

use ely_nsh_saas::{usage_quota_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_quota_bar().resources(vec!["Seats".into()]).used(vec![9.0]).limits(vec![10.0]).units(vec!["seats".into()]).on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn usage_quota_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:One or more quotas are above 80%.").unwrap(), "missing {}; on screen: {:?}", "text:One or more quotas are above 80%.", app.screen().texts());
    app.press("text:UPGRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UQ_FINE".into(), "QV0S0".into()), ("UQ_FORMAT".into(), "QV1S0 {value}".into()), ("UQ_NEAR".into(), "QV2S0".into()), ("UQ_OF".into(), "QV3S0 {used} {limit} {unit}".into()), ("UQ_UPGRADE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_quota_bar().resources(vec!["Seats".into()]).used(vec![9.0]).limits(vec![10.0]).units(vec!["seats".into()]).on_upgrade(move || said.set("upgrade".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_quota_bar().resources(vec!["Seats".into()]).used(vec![9.0]).limits(vec![10.0]).units(vec!["seats".into()]).on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn usage_quota_bar_overrides_copy() {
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
