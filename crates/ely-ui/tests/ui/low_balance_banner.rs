//! 0488 LowBalanceBanner: generated from compose; renders and answers its checks.

use ely_nsh_banking::{low_balance_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(low_balance_banner().balance(40.0).threshold(100.0).currency("USD").on_transfer(move || said.set("transfer".into()))))
}

#[test]
fn low_balance_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD FUNDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:transfer").unwrap(), "missing {}; on screen: {:?}", "text:said:transfer", app.screen().texts());
    app.press("label:Dismiss").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:ADD FUNDS").unwrap(), "still shows {}; on screen: {:?}", "text:ADD FUNDS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_DISMISS".into(), "QV0S0".into()), ("LB_LEVEL".into(), "QV1S0".into()), ("LB_MESSAGE".into(), "QV2S0 {balance} {threshold}".into()), ("LB_TRANSFER".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(low_balance_banner().balance(40.0).threshold(100.0).currency("USD").on_transfer(move || said.set("transfer".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(low_balance_banner().balance(40.0).threshold(100.0).currency("USD").on_transfer(move || said.set("transfer".into()))))
}

#[test]
fn low_balance_banner_overrides_copy() {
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
