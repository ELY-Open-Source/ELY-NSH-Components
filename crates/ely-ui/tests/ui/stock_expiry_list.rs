//! 0906 StockExpiryList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{stock_expiry_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_expiry_list().months(vec!["JAN".into()]).counts(vec![4.0]).rows(vec![vec!["Insulin".into(), "L-22".into(), "2027-01-10".into(), "4".into(), "31".into()]])))
}

#[test]
fn stock_expiry_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:L-22").unwrap(), "still shows {}; on screen: {:?}", "text:L-22", app.screen().texts());
    app.press("text:60 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:L-22").unwrap(), "missing {}; on screen: {:?}", "text:L-22", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CHART".into(), "QV0S0".into()), ("SE_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SE_EMPTY".into(), "QV2S0".into()), ("SE_LABEL".into(), "QV3S0".into()), ("SE_PACKS".into(), "QV4S0".into()), ("SE_SERIES".into(), "QV5S0".into()), ("SE_WINDOW".into(), "QV6S0".into()), ("SE_WINDOWS".into(), "QV7S0 | QV7S1 | QV7S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_expiry_list().months(vec!["JAN".into()]).counts(vec![4.0]).rows(vec![vec!["Insulin".into(), "L-22".into(), "2027-01-10".into(), "4".into(), "31".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_expiry_list().months(vec!["JAN".into()]).counts(vec![4.0]).rows(vec![vec!["Insulin".into(), "L-22".into(), "2027-01-10".into(), "4".into(), "31".into()]])))
}

#[test]
fn stock_expiry_list_overrides_copy() {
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
