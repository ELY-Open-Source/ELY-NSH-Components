//! 0905 FormularySearch: generated from compose; renders and answers its checks.

use ely_nsh_medical::{formulary_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(formulary_search().rows(vec![vec!["Atorvastatin".into(), "1".into(), "No".into(), "90/30d".into()], vec!["Adalimumab".into(), "3".into(), "Yes".into(), "2/28d".into()]])))
}

#[test]
fn formulary_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Adalimumab").unwrap(), "missing {}; on screen: {:?}", "text:Adalimumab", app.screen().texts());
    app.press("text:TIER 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Adalimumab").unwrap(), "still shows {}; on screen: {:?}", "text:Adalimumab", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_CLEAR".into(), "QV0S0".into()), ("FS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("FS_EMPTY".into(), "QV2S0".into()), ("FS_LABEL".into(), "QV3S0".into()), ("FS_PLACEHOLDER".into(), "QV4S0".into()), ("FS_SEARCH".into(), "QV5S0".into()), ("FS_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("FS_TERMS_TITLE".into(), "QV7S0".into()), ("FS_TIER".into(), "QV8S0".into()), ("FS_TIERS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(formulary_search().rows(vec![vec!["Atorvastatin".into(), "1".into(), "No".into(), "90/30d".into()], vec!["Adalimumab".into(), "3".into(), "Yes".into(), "2/28d".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(formulary_search().rows(vec![vec!["Atorvastatin".into(), "1".into(), "No".into(), "90/30d".into()], vec!["Adalimumab".into(), "3".into(), "Yes".into(), "2/28d".into()]])))
}

#[test]
fn formulary_search_overrides_copy() {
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
