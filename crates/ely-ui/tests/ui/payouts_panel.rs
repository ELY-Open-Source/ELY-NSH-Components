//! 0700 PayoutsPanel: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{payouts_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payouts_panel().balance(1200.0).next("APR 15").currency("USD").on_withdraw(move || said.set("withdraw".into()))))
}

#[test]
fn payouts_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Available balance 1200.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Available balance 1200.00 USD", app.screen().texts());
    app.press("text:WITHDRAW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:withdraw").unwrap(), "missing {}; on screen: {:?}", "text:said:withdraw", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PY_BALANCE".into(), "QV0S0".into()), ("PY_CHART".into(), "QV1S0".into()), ("PY_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("PY_EMPTY".into(), "QV3S0".into()), ("PY_HISTORY".into(), "QV4S0".into()), ("PY_NEXT".into(), "QV5S0 {when}".into()), ("PY_SERIES".into(), "QV6S0".into()), ("PY_TITLE".into(), "QV7S0".into()), ("PY_WITHDRAW".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payouts_panel().balance(1200.0).next("APR 15").currency("USD").on_withdraw(move || said.set("withdraw".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payouts_panel().balance(1200.0).next("APR 15").currency("USD").on_withdraw(move || said.set("withdraw".into()))))
}

#[test]
fn payouts_panel_overrides_copy() {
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
