//! 0390 AlgoOrderPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{algo_order_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(algo_order_panel().qty(1000.0).filled(250.0).window(vec!["09:30".into(), "16:00".into()]).on_start(move |e: &ely_nsh_finance::AlgoOrderPanelEvent| { if let ely_nsh_finance::AlgoOrderPanelEvent::Start(s, r) = e { said.set(format!("start {s} {r}").into()) } })))
}

#[test]
fn algo_order_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START ALGO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0 10").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0 10", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AO_END".into(), "QV0S0".into()), ("AO_PAUSE".into(), "QV1S0".into()), ("AO_PROGRESS".into(), "QV2S0".into()), ("AO_PROGRESS_FORMAT".into(), "QV3S0 {value}".into()), ("AO_QTY".into(), "QV4S0 {qty}".into()), ("AO_RATE".into(), "QV5S0".into()), ("AO_RATE_FORMAT".into(), "QV6S0 {value}".into()), ("AO_START".into(), "QV7S0".into()), ("AO_START_ALGO".into(), "QV8S0".into()), ("AO_STRATEGIES".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into()), ("AO_STRATEGY".into(), "QV10S0".into()), ("AO_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(algo_order_panel().qty(1000.0).filled(250.0).window(vec!["09:30".into(), "16:00".into()]).on_start(move |e: &ely_nsh_finance::AlgoOrderPanelEvent| { if let ely_nsh_finance::AlgoOrderPanelEvent::Start(s, r) = e { said.set(format!("start {s} {r}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(algo_order_panel().qty(1000.0).filled(250.0).window(vec!["09:30".into(), "16:00".into()]).on_start(move |e: &ely_nsh_finance::AlgoOrderPanelEvent| { if let ely_nsh_finance::AlgoOrderPanelEvent::Start(s, r) = e { said.set(format!("start {s} {r}").into()) } })))
}

#[test]
fn algo_order_panel_overrides_copy() {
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
