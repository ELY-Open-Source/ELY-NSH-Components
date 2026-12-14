//! 0373 MarketBreadth: generated from compose; renders and answers its checks.

use ely_nsh_finance::{market_breadth};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_breadth().values(vec![1800.0, 1200.0, 100.0, 140.0, 35.0])))
}

#[test]
fn market_breadth_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1800").unwrap(), "missing {}; on screen: {:?}", "text:1800", app.screen().texts());
    assert!(app.screen().matches("label:Advance ratio").unwrap(), "missing {}; on screen: {:?}", "label:Advance ratio", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_ADVANCING".into(), "QV0S0".into()), ("MB_COUNTS".into(), "QV1S0".into()), ("MB_DECLINING".into(), "QV2S0".into()), ("MB_FORMAT".into(), "QV3S0 {value}".into()), ("MB_HIGHS".into(), "QV4S0".into()), ("MB_HIGHS_LOWS".into(), "QV5S0".into()), ("MB_LOWS".into(), "QV6S0".into()), ("MB_RATIO".into(), "QV7S0".into()), ("MB_TITLE".into(), "QV8S0".into()), ("MB_UNCHANGED".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_breadth().values(vec![1800.0, 1200.0, 100.0, 140.0, 35.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_breadth().values(vec![1800.0, 1200.0, 100.0, 140.0, 35.0])))
}

#[test]
fn market_breadth_overrides_copy() {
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
