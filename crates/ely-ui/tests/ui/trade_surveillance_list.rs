//! 0446 TradeSurveillanceList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{trade_surveillance_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_surveillance_list().alerts(vec![vec!["10:02".into(), "T-17".into(), "XYZ".into(), "WASH".into(), "0.92".into()]]).open(4)))
}

#[test]
fn trade_surveillance_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:T-17").unwrap(), "missing {}; on screen: {:?}", "text:T-17", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("SV_EMPTY".into(), "QV1S0".into()), ("SV_OPEN".into(), "QV2S0 {n}".into()), ("SV_RULES".into(), "QV3S0".into()), ("SV_RULE_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SV_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_surveillance_list().alerts(vec![vec!["10:02".into(), "T-17".into(), "XYZ".into(), "WASH".into(), "0.92".into()]]).open(4)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_surveillance_list().alerts(vec![vec!["10:02".into(), "T-17".into(), "XYZ".into(), "WASH".into(), "0.92".into()]]).open(4)))
}

#[test]
fn trade_surveillance_list_overrides_copy() {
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
