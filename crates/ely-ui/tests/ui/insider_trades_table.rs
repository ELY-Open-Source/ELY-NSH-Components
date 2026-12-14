//! 0428 InsiderTradesTable: generated from compose; renders and answers its checks.

use ely_nsh_finance::{insider_trades_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insider_trades_table().trades(vec![vec!["05-02".into(), "J. DOE".into(), "CFO".into(), "SELL".into(), "10,000".into(), "1.9M".into()]])))
}

#[test]
fn insider_trades_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:J. DOE").unwrap(), "missing {}; on screen: {:?}", "text:J. DOE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("IT_EMPTY".into(), "QV1S0".into()), ("IT_NET".into(), "QV2S0".into()), ("IT_TITLE".into(), "QV3S0".into()), ("IT_TOTALS".into(), "QV4S0".into()), ("IT_TOTAL_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insider_trades_table().trades(vec![vec!["05-02".into(), "J. DOE".into(), "CFO".into(), "SELL".into(), "10,000".into(), "1.9M".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insider_trades_table().trades(vec![vec!["05-02".into(), "J. DOE".into(), "CFO".into(), "SELL".into(), "10,000".into(), "1.9M".into()]])))
}

#[test]
fn insider_trades_table_overrides_copy() {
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
