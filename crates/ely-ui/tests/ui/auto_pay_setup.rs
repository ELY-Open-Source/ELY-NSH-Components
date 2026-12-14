//! 0565 AutoPaySetup: generated from compose; renders and answers its checks.

use ely_nsh_banking::{auto_pay_setup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_pay_setup().accounts(vec!["CHECKING".into()])))
}

#[test]
fn auto_pay_setup_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ENABLE AUTO-PAY").unwrap(), "missing {}; on screen: {:?}", "text:ENABLE AUTO-PAY", app.screen().texts());
    assert!(app.screen().matches("text:DRAFT AMOUNT").unwrap(), "missing {}; on screen: {:?}", "text:DRAFT AMOUNT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_ACCOUNT".into(), "QV0S0".into()), ("AU_ACCOUNT_PICK".into(), "QV1S0".into()), ("AU_AMOUNT".into(), "QV2S0".into()), ("AU_AMOUNTS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("AU_DAY".into(), "QV4S0".into()), ("AU_FIXED".into(), "QV5S0".into()), ("AU_NO".into(), "QV6S0".into()), ("AU_ON".into(), "QV7S0".into()), ("AU_ON_HINT".into(), "QV8S0".into()), ("AU_SAVE".into(), "QV9S0".into()), ("AU_TITLE".into(), "QV10S0".into()), ("AU_YES".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_pay_setup().accounts(vec!["CHECKING".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_pay_setup().accounts(vec!["CHECKING".into()])))
}

#[test]
fn auto_pay_setup_overrides_copy() {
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
