//! 0425 PeerComparisonTable: generated from compose; renders and answers its checks.

use ely_nsh_finance::{peer_comparison_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_comparison_table().peers(vec!["AAPL".into(), "MSFT".into()]).values(vec![vec!["29x".into(), "35x".into()]])))
}

#[test]
fn peer_comparison_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MSFT").unwrap(), "missing {}; on screen: {:?}", "text:MSFT", app.screen().texts());
    assert!(app.screen().matches("text:35x").unwrap(), "missing {}; on screen: {:?}", "text:35x", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC2_METRICS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("PC2_SUBJECT".into(), "QV1S0".into()), ("PC2_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_comparison_table().peers(vec!["AAPL".into(), "MSFT".into()]).values(vec![vec!["29x".into(), "35x".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_comparison_table().peers(vec!["AAPL".into(), "MSFT".into()]).values(vec![vec!["29x".into(), "35x".into()]])))
}

#[test]
fn peer_comparison_table_overrides_copy() {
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
