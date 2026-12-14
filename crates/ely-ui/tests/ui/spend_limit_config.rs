//! 1117 SpendLimitConfig: generated from compose; renders and answers its checks.

use ely_nsh_saas::{spend_limit_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(spend_limit_config().spent(250.0).max(5000.0).currency("USD").on_save(move |e: &ely_nsh_saas::SpendLimitConfigEvent| { let ely_nsh_saas::SpendLimitConfigEvent::Save(_, _, a) = e; said.set(format!("save {a}").into()) }))))
}

#[test]
fn spend_limit_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAUSE USAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE LIMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("SL_AT_CAP".into(), "QV1S0".into()), ("SL_CAP".into(), "QV2S0".into()), ("SL_NO".into(), "QV3S0".into()), ("SL_ON".into(), "QV4S0".into()), ("SL_READOUT".into(), "QV5S0 {value}".into()), ("SL_SAVE".into(), "QV6S0".into()), ("SL_SPENT".into(), "QV7S0".into()), ("SL_YES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(spend_limit_config().spent(250.0).max(5000.0).currency("USD").on_save(move |e: &ely_nsh_saas::SpendLimitConfigEvent| { let ely_nsh_saas::SpendLimitConfigEvent::Save(_, _, a) = e; said.set(format!("save {a}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(spend_limit_config().spent(250.0).max(5000.0).currency("USD").on_save(move |e: &ely_nsh_saas::SpendLimitConfigEvent| { let ely_nsh_saas::SpendLimitConfigEvent::Save(_, _, a) = e; said.set(format!("save {a}").into()) }))))
}

#[test]
fn spend_limit_config_overrides_copy() {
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
