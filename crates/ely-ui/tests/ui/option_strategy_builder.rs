//! 0384 OptionStrategyBuilder: generated from compose; renders and answers its checks.

use ely_nsh_finance::{option_strategy_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_strategy_builder().price(100.0).legs(vec![vec![1.0, 100.0, 1.0, 2.0]])))
}

#[test]
fn option_strategy_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:100.00").unwrap(), "missing {}; on screen: {:?}", "text:100.00", app.screen().texts());
    assert!(app.screen().matches("text:Call").unwrap(), "missing {}; on screen: {:?}", "text:Call", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BUY".into(), "QV0S0".into()), ("SB_CALL".into(), "QV1S0".into()), ("SB_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("SB_LEGS".into(), "QV3S0".into()), ("SB_PAYOFF".into(), "QV4S0".into()), ("SB_PRESET".into(), "QV5S0".into()), ("SB_PRESETS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("SB_PUT".into(), "QV7S0".into()), ("SB_SELL".into(), "QV8S0".into()), ("SB_SERIES".into(), "QV9S0 | QV9S1".into()), ("SB_STATS".into(), "QV10S0".into()), ("SB_STAT_NAMES".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into()), ("SB_TITLE".into(), "QV12S0".into()), ("SB_UNIT".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_strategy_builder().price(100.0).legs(vec![vec![1.0, 100.0, 1.0, 2.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_strategy_builder().price(100.0).legs(vec![vec![1.0, 100.0, 1.0, 2.0]])))
}

#[test]
fn option_strategy_builder_overrides_copy() {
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
