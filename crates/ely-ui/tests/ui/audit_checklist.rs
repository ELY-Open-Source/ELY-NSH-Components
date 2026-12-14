//! 2256 AuditChecklist: generated from compose; renders and answers its checks.

use ely_nsh_industry::{AuditChecklistEvent, audit_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_checklist().clauses(vec!["7.1.5 Measuring resources".into()]).on_mark(move |e: &AuditChecklistEvent| { let AuditChecklistEvent::Mark(c, f) = e; said.set(format!("mark {c} {f}").into()) }))))
}

#[test]
fn audit_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MINOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mark 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mark 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_FINDINGS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AU_PERCENT".into(), "QV1S0 {value}".into()), ("AU_PROGRESS".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_checklist().clauses(vec!["7.1.5 Measuring resources".into()]).on_mark(move |e: &AuditChecklistEvent| { let AuditChecklistEvent::Mark(c, f) = e; said.set(format!("mark {c} {f}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_checklist().clauses(vec!["7.1.5 Measuring resources".into()]).on_mark(move |e: &AuditChecklistEvent| { let AuditChecklistEvent::Mark(c, f) = e; said.set(format!("mark {c} {f}").into()) }))))
}

#[test]
fn audit_checklist_overrides_copy() {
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
