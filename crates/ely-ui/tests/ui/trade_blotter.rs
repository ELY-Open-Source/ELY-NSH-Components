//! 0389 TradeBlotter: generated from compose; renders and answers its checks.

use ely_nsh_finance::{trade_blotter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_blotter().trades(vec![vec!["09:31".into(), "AAPL".into(), "BUY".into(), "100".into(), "189.30".into(), "XNAS".into()]])
    .filters(vec!["AAPL".into()]).on_clear(move || said.set("clear".into()))))
}

#[test]
fn trade_blotter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:XNAS").unwrap(), "missing {}; on screen: {:?}", "text:XNAS", app.screen().texts());
    app.press("text:CLEAR ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_ADD".into(), "QV0S0".into()), ("TB_CLEAR".into(), "QV1S0".into()), ("TB_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("TB_COUNT".into(), "QV3S0 {n}".into()), ("TB_EMPTY".into(), "QV4S0".into()), ("TB_FILTERS".into(), "QV5S0".into()), ("TB_REMOVE".into(), "QV6S0 {name}".into()), ("TB_TITLE".into(), "QV7S0".into()), ("TB_TOTALS".into(), "QV8S0".into()), ("TB_TOTAL_NAMES".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_blotter().trades(vec![vec!["09:31".into(), "AAPL".into(), "BUY".into(), "100".into(), "189.30".into(), "XNAS".into()]])
    .filters(vec!["AAPL".into()]).on_clear(move || said.set("clear".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_blotter().trades(vec![vec!["09:31".into(), "AAPL".into(), "BUY".into(), "100".into(), "189.30".into(), "XNAS".into()]])
    .filters(vec!["AAPL".into()]).on_clear(move || said.set("clear".into()))))
}

#[test]
fn trade_blotter_overrides_copy() {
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
