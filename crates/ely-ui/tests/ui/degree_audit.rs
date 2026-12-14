//! 1015 DegreeAudit: generated from compose; renders and answers its checks.

use ely_nsh_education::{degree_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(degree_audit().programme("BSc Biology").requirements(vec!["Core".into()]).done(vec![30.0]).needed(vec![60.0]).remaining(vec!["BIO 301".into()])))
}

#[test]
fn degree_audit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BIO 301").unwrap(), "missing {}; on screen: {:?}", "text:BIO 301", app.screen().texts());
    assert!(app.screen().matches("text:CORE").unwrap(), "missing {}; on screen: {:?}", "text:CORE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DA_FORMAT".into(), "QV0S0 {done} {needed}".into()), ("DA_NONE".into(), "QV1S0".into()), ("DA_REMAINING".into(), "QV2S0".into()), ("DA_RING".into(), "QV3S0".into()), ("DA_RING_FORMAT".into(), "QV4S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(degree_audit().programme("BSc Biology").requirements(vec!["Core".into()]).done(vec![30.0]).needed(vec![60.0]).remaining(vec!["BIO 301".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(degree_audit().programme("BSc Biology").requirements(vec!["Core".into()]).done(vec![30.0]).needed(vec![60.0]).remaining(vec!["BIO 301".into()])))
}

#[test]
fn degree_audit_overrides_copy() {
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
