//! 1157 TenantSwitcher: generated from compose; renders and answers its checks.

use ely_nsh_saas::{tenant_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tenant_switcher().tenants(vec!["Acme".into(), "Nord".into()]).roles(vec!["Owner".into(), "Member".into()]).current(0).on_switch(move |i: &u32| said.set(format!("to {i}").into()))))
}

#[test]
fn tenant_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACME").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^NORD/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:to 1").unwrap(), "missing {}; on screen: {:?}", "text:said:to 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TN_CLEAR".into(), "QV0S0".into()), ("TN_CLOSE".into(), "QV1S0".into()), ("TN_CREATE".into(), "QV2S0".into()), ("TN_FIND".into(), "QV3S0".into()), ("TN_FIND_HINT".into(), "QV4S0".into()), ("TN_LABEL".into(), "QV5S0".into()), ("TN_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tenant_switcher().tenants(vec!["Acme".into(), "Nord".into()]).roles(vec!["Owner".into(), "Member".into()]).current(0).on_switch(move |i: &u32| said.set(format!("to {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tenant_switcher().tenants(vec!["Acme".into(), "Nord".into()]).roles(vec!["Owner".into(), "Member".into()]).current(0).on_switch(move |i: &u32| said.set(format!("to {i}").into()))))
}

#[test]
fn tenant_switcher_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.press("text:ACME").unwrap();
    assert!(pre_app.settle(), "the app never settled");
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    live.press("text:ACME").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
