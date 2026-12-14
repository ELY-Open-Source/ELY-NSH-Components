//! 2358 IntradayTrading: generated from compose; renders and answers its checks.

use ely_nsh_energy::{IntradayTradingEvent, intraday_trading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intraday_trading().contract("Q 14:15").on_order(move |e: &IntradayTradingEvent| { let IntradayTradingEvent::Order(s, v, _) = e; said.set(format!("order {s} {v}").into()) }))))
}

#[test]
fn intraday_trading_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Sell").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLACE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 1 5").unwrap(), "missing {}; on screen: {:?}", "text:said:order 1 5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_BOOK".into(), "QV0S0".into()), ("ID_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("ID_CURRENCY".into(), "QV2S0".into()), ("ID_EMPTY".into(), "QV3S0".into()), ("ID_MW".into(), "QV4S0".into()), ("ID_PLACE".into(), "QV5S0".into()), ("ID_PRICE".into(), "QV6S0".into()), ("ID_SIDE".into(), "QV7S0".into()), ("ID_SIDES".into(), "QV8S0 | QV8S1".into()), ("ID_SORT".into(), "QV9S0 {column}".into()), ("ID_VOLUME".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intraday_trading().contract("Q 14:15").on_order(move |e: &IntradayTradingEvent| { let IntradayTradingEvent::Order(s, v, _) = e; said.set(format!("order {s} {v}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intraday_trading().contract("Q 14:15").on_order(move |e: &IntradayTradingEvent| { let IntradayTradingEvent::Order(s, v, _) = e; said.set(format!("order {s} {v}").into()) }))))
}

#[test]
fn intraday_trading_overrides_copy() {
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
