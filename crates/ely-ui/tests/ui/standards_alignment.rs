//! 1001 StandardsAlignment: generated from compose; renders and answers its checks.

use ely_nsh_education::{standards_alignment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(standards_alignment().lessons(vec!["L1".into()]).standards(vec!["7.NS.1".into(), "7.NS.2".into()]).coverage(vec![vec![2.0, 0.0]])))
}

#[test]
fn standards_alignment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7.NS.2").unwrap(), "missing {}; on screen: {:?}", "text:7.NS.2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_GAPS".into(), "QV0S0".into()), ("SA_LABEL".into(), "QV1S0".into()), ("SA_LEGEND".into(), "QV2S0 | QV2S1".into()), ("SA_NO_GAPS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(standards_alignment().lessons(vec!["L1".into()]).standards(vec!["7.NS.1".into(), "7.NS.2".into()]).coverage(vec![vec![2.0, 0.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(standards_alignment().lessons(vec!["L1".into()]).standards(vec!["7.NS.1".into(), "7.NS.2".into()]).coverage(vec![vec![2.0, 0.0]])))
}

#[test]
fn standards_alignment_overrides_copy() {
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
