//! 0475 BalanceHeader: generated from compose; renders and answers its checks.

use ely_nsh_banking::{balance_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(balance_header().account("CHECKING").balance(1234.5).available(1000.0).currency("USD")))
}

#[test]
fn balance_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Current balance 1234.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Current balance 1234.50 USD", app.screen().texts());
    app.press("label:Hide balance").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("label:Current balance 1234.50 USD").unwrap(), "still shows {}; on screen: {:?}", "label:Current balance 1234.50 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BH_AVAILABLE".into(), "QV0S0 {amount} {currency}".into()), ("BH_BALANCE".into(), "QV1S0".into()), ("BH_HIDE".into(), "QV2S0".into()), ("BH_MASK".into(), "QV3S0".into()), ("BH_SHOW".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(balance_header().account("CHECKING").balance(1234.5).available(1000.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(balance_header().account("CHECKING").balance(1234.5).available(1000.0).currency("USD")))
}

#[test]
fn balance_header_overrides_copy() {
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
