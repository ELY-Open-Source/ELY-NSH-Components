//! 0379 PreMarketPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{pre_market_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_market_panel().sessions(vec![vec!["190.10".into(), "+0.4%".into(), "1.2M".into()], vec!["188.70".into(), "-0.3%".into(), "0.8M".into()]])
    .on_session(move |i: &u32| said.set(format!("session {i}").into()))))
}

#[test]
fn pre_market_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:190.10").unwrap(), "missing {}; on screen: {:?}", "text:190.10", app.screen().texts());
    app.press("text:AFTER-HOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:session 1").unwrap(), "missing {}; on screen: {:?}", "text:said:session 1", app.screen().texts());
    assert!(app.screen().matches("text:188.70").unwrap(), "missing {}; on screen: {:?}", "text:188.70", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_DOWN".into(), "QV0S0 {delta}".into()), ("PM_PERIOD".into(), "QV1S0".into()), ("PM_POST".into(), "QV2S0".into()), ("PM_PRE".into(), "QV3S0".into()), ("PM_PRICE".into(), "QV4S0".into()), ("PM_SESSION".into(), "QV5S0".into()), ("PM_TITLE".into(), "QV6S0".into()), ("PM_UP".into(), "QV7S0 {delta}".into()), ("PM_VOLUME".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_market_panel().sessions(vec![vec!["190.10".into(), "+0.4%".into(), "1.2M".into()], vec!["188.70".into(), "-0.3%".into(), "0.8M".into()]])
    .on_session(move |i: &u32| said.set(format!("session {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_market_panel().sessions(vec![vec!["190.10".into(), "+0.4%".into(), "1.2M".into()], vec!["188.70".into(), "-0.3%".into(), "0.8M".into()]])
    .on_session(move |i: &u32| said.set(format!("session {i}").into()))))
}

#[test]
fn pre_market_panel_overrides_copy() {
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
