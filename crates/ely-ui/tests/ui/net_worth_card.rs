//! 0484 NetWorthCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{net_worth_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(net_worth_card().assets(1000.0).liabilities(250.0).currency("USD")))
}

#[test]
fn net_worth_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:750.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:750.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:250.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:250.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NW_DOWN".into(), "QV0S0 {delta}".into()), ("NW_PERIOD".into(), "QV1S0".into()), ("NW_RATIO".into(), "QV2S0".into()), ("NW_RATIO_VALUE".into(), "QV3S0 {value}".into()), ("NW_SIDES".into(), "QV4S0 | QV4S1".into()), ("NW_SPLIT".into(), "QV5S0".into()), ("NW_TITLE".into(), "QV6S0".into()), ("NW_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(net_worth_card().assets(1000.0).liabilities(250.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(net_worth_card().assets(1000.0).liabilities(250.0).currency("USD")))
}

#[test]
fn net_worth_card_overrides_copy() {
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
