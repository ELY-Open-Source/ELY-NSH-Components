//! 0364 MarketIndexStrip: generated from compose; renders and answers its checks.

use ely_nsh_finance::{market_index_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_index_strip().regions(vec![vec!["SPX|5,321.4|+0.6%".into()], vec!["DAX|18,402.1|-0.2%".into()]])
    .on_region(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn market_index_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SPX").unwrap(), "missing {}; on screen: {:?}", "text:SPX", app.screen().texts());
    app.press("text:EUROPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
    assert!(app.screen().matches("text:DAX").unwrap(), "missing {}; on screen: {:?}", "text:DAX", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MI_ASIA".into(), "QV0S0".into()), ("MI_EUROPE".into(), "QV1S0".into()), ("MI_REGION".into(), "QV2S0".into()), ("MI_TITLE".into(), "QV3S0".into()), ("MI_TREND".into(), "QV4S0".into()), ("MI_US".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_index_strip().regions(vec![vec!["SPX|5,321.4|+0.6%".into()], vec!["DAX|18,402.1|-0.2%".into()]])
    .on_region(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_index_strip().regions(vec![vec!["SPX|5,321.4|+0.6%".into()], vec!["DAX|18,402.1|-0.2%".into()]])
    .on_region(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn market_index_strip_overrides_copy() {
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
