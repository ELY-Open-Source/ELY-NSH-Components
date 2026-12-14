//! 2640 ComplianceReport: generated from compose; renders and answers its checks.

use ely_nsh_ai::{compliance_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compliance_report().rows(vec![vec!["Human review".into(), "EU AI Act".into(), "Passed".into(), "Log 12".into()]]).figures(vec!["18".into(), "2".into(), "3".into()]).score(78.0).on_export(move || said.set("export".into())))))
}

#[test]
fn compliance_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EU AI Act").unwrap(), "missing {}; on screen: {:?}", "text:EU AI Act", app.screen().texts());
    app.press("text:EXPORT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CM_EMPTY".into(), "QV1S0".into()), ("CM_EXPORT".into(), "QV2S0".into()), ("CM_PASSED".into(), "QV3S0".into()), ("CM_PERCENT".into(), "QV4S0 {value}".into()), ("CM_SORT".into(), "QV5S0 {column}".into()), ("CM_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("CM_TITLE".into(), "QV7S0".into()), ("CM_TOTALS".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compliance_report().rows(vec![vec!["Human review".into(), "EU AI Act".into(), "Passed".into(), "Log 12".into()]]).figures(vec!["18".into(), "2".into(), "3".into()]).score(78.0).on_export(move || said.set("export".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compliance_report().rows(vec![vec!["Human review".into(), "EU AI Act".into(), "Passed".into(), "Log 12".into()]]).figures(vec!["18".into(), "2".into(), "3".into()]).score(78.0).on_export(move || said.set("export".into())))))
}

#[test]
fn compliance_report_overrides_copy() {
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
