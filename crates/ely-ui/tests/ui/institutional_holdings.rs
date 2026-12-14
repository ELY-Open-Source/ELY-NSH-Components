//! 0429 InstitutionalHoldings: generated from compose; renders and answers its checks.

use ely_nsh_finance::{institutional_holdings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(institutional_holdings().holders(vec!["VANGUARD".into()]).shares(vec![8.4]).rows(vec![vec!["VANGUARD".into(), "1.3B".into(), "$246B".into(), "+0.8%".into()]])))
}

#[test]
fn institutional_holdings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$246B").unwrap(), "missing {}; on screen: {:?}", "text:$246B", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IH_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IH_TABLE".into(), "QV1S0".into()), ("IH_TITLE".into(), "QV2S0".into()), ("IH_TOTAL".into(), "QV3S0".into()), ("IH_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(institutional_holdings().holders(vec!["VANGUARD".into()]).shares(vec![8.4]).rows(vec![vec!["VANGUARD".into(), "1.3B".into(), "$246B".into(), "+0.8%".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(institutional_holdings().holders(vec!["VANGUARD".into()]).shares(vec![8.4]).rows(vec![vec!["VANGUARD".into(), "1.3B".into(), "$246B".into(), "+0.8%".into()]])))
}

#[test]
fn institutional_holdings_overrides_copy() {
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
