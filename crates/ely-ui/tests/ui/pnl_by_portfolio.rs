//! 2373 PnlByPortfolio: generated from compose; renders and answers its checks.

use ely_nsh_energy::{pnl_by_portfolio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pnl_by_portfolio().total(412000.0).portfolios(vec!["Wind".into()]).pnl(vec![vec![300000.0], vec![112000.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn pnl_by_portfolio_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412000").unwrap(), "missing {}; on screen: {:?}", "text:412000", app.screen().texts());
    app.press("text:300000").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PB_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("PB_CURRENCY".into(), "QV1S0".into()), ("PB_EMPTY".into(), "QV2S0".into()), ("PB_SERIES".into(), "QV3S0 | QV3S1".into()), ("PB_SORT".into(), "QV4S0 {column}".into()), ("PB_TABLE".into(), "QV5S0".into()), ("PB_TITLE".into(), "QV6S0".into()), ("PB_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pnl_by_portfolio().total(412000.0).portfolios(vec!["Wind".into()]).pnl(vec![vec![300000.0], vec![112000.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pnl_by_portfolio().total(412000.0).portfolios(vec!["Wind".into()]).pnl(vec![vec![300000.0], vec![112000.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn pnl_by_portfolio_overrides_copy() {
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
