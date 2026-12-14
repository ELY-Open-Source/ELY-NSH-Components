//! 0431 BacktestReport: generated from compose; renders and answers its checks.

use ely_nsh_finance::{backtest_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(backtest_report().stats(vec!["14.2%".into(), "1.31".into()])))
}

#[test]
fn backtest_report_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14.2%").unwrap(), "missing {}; on screen: {:?}", "text:14.2%", app.screen().texts());
    assert!(app.screen().matches("label:Monthly returns").unwrap(), "missing {}; on screen: {:?}", "label:Monthly returns", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BT_EQUITY".into(), "QV0S0".into()), ("BT_LEGEND".into(), "QV1S0 | QV1S1".into()), ("BT_MONTHLY".into(), "QV2S0".into()), ("BT_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("BT_SERIES".into(), "QV4S0 | QV4S1".into()), ("BT_STATS".into(), "QV5S0".into()), ("BT_STAT_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into()), ("BT_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(backtest_report().stats(vec!["14.2%".into(), "1.31".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(backtest_report().stats(vec!["14.2%".into(), "1.31".into()])))
}

#[test]
fn backtest_report_overrides_copy() {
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
