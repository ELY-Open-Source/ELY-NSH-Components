//! 0430 StockScreener: generated from compose; renders and answers its checks.

use ely_nsh_finance::{stock_screener};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_screener().results(vec![vec!["NVDA".into(), "NVIDIA".into(), "912".into(), "2.2T".into(), "68".into()]])))
}

#[test]
fn stock_screener_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NVIDIA").unwrap(), "missing {}; on screen: {:?}", "text:NVIDIA", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_ADD".into(), "QV0S0".into()), ("SS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("SS_COMBINATORS".into(), "QV2S0 | QV2S1".into()), ("SS_EMPTY".into(), "QV3S0".into()), ("SS_FIELDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("SS_MATCHES".into(), "QV5S0 {n}".into()), ("SS_OPERATORS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("SS_PREVIEW".into(), "QV7S0".into()), ("SS_REMOVE".into(), "QV8S0 {n}".into()), ("SS_TITLE".into(), "QV9S0".into()), ("SS_VALUE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_screener().results(vec![vec!["NVDA".into(), "NVIDIA".into(), "912".into(), "2.2T".into(), "68".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_screener().results(vec![vec!["NVDA".into(), "NVIDIA".into(), "912".into(), "2.2T".into(), "68".into()]])))
}

#[test]
fn stock_screener_overrides_copy() {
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
