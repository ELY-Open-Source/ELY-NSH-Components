//! 0522 CardRewardsPanel: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_rewards_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(card_rewards_panel().points(500).next(1000).options(vec!["MILES".into(), "CASH".into()]).on_redeem(move |i: &u32| said.set(format!("redeem {i}").into())))))
}

#[test]
fn card_rewards_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CASH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REDEEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redeem 1").unwrap(), "missing {}; on screen: {:?}", "text:said:redeem 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RW_EMPTY".into(), "QV0S0".into()), ("RW_OPTIONS".into(), "QV1S0".into()), ("RW_POINTS".into(), "QV2S0".into()), ("RW_REDEEM".into(), "QV3S0".into()), ("RW_TIER".into(), "QV4S0".into()), ("RW_TIER_VALUE".into(), "QV5S0 {value}".into()), ("RW_TITLE".into(), "QV6S0".into()), ("RW_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(card_rewards_panel().points(500).next(1000).options(vec!["MILES".into(), "CASH".into()]).on_redeem(move |i: &u32| said.set(format!("redeem {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(card_rewards_panel().points(500).next(1000).options(vec!["MILES".into(), "CASH".into()]).on_redeem(move |i: &u32| said.set(format!("redeem {i}").into())))))
}

#[test]
fn card_rewards_panel_overrides_copy() {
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
