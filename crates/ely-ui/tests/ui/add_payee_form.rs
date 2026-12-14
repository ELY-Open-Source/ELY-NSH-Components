//! 0511 AddPayeeForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{add_payee_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(add_payee_form()))
}

#[test]
fn add_payee_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Enter recipient name, account, and routing number.").unwrap(), "missing {}; on screen: {:?}", "text:Enter recipient name, account, and routing number.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_ACCOUNT".into(), "QV0S0".into()), ("AP_ACCOUNT_HINT".into(), "QV1S0".into()), ("AP_ACCOUNT_MASK".into(), "QV2S0".into()), ("AP_FAVOURITE".into(), "QV3S0".into()), ("AP_FAVOURITE_HINT".into(), "QV4S0".into()), ("AP_MISSING".into(), "QV5S0".into()), ("AP_NAME".into(), "QV6S0".into()), ("AP_ROUTING".into(), "QV7S0".into()), ("AP_ROUTING_HINT".into(), "QV8S0".into()), ("AP_ROUTING_MASK".into(), "QV9S0".into()), ("AP_SAVE".into(), "QV10S0".into()), ("AP_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(add_payee_form()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(add_payee_form()))
}

#[test]
fn add_payee_form_overrides_copy() {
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
