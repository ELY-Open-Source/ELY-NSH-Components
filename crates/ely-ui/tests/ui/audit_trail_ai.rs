//! 2629 AuditTrailAi: generated from compose; renders and answers its checks.

use ely_nsh_ai::{audit_trail_ai};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_trail_ai().events(vec!["Key created".into(), "Model changed".into()]).times(vec!["09:00".into(), "09:30".into()]).actors(vec!["".into(), "".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn audit_trail_ai_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Model changed/i").unwrap(), "missing {}; on screen: {:?}", "text:/Model changed/i", app.screen().texts());
    app.press("text:EXPORT CSV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_CLEAR".into(), "QV0S0".into()), ("AU_EXPORT".into(), "QV1S0".into()), ("AU_HINT".into(), "QV2S0".into()), ("AU_LATEST".into(), "QV3S0".into()), ("AU_SEARCH".into(), "QV4S0".into()), ("AU_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_trail_ai().events(vec!["Key created".into(), "Model changed".into()]).times(vec!["09:00".into(), "09:30".into()]).actors(vec!["".into(), "".into()]).on_export(move || said.set("export".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_trail_ai().events(vec!["Key created".into(), "Model changed".into()]).times(vec!["09:00".into(), "09:30".into()]).actors(vec!["".into(), "".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn audit_trail_ai_overrides_copy() {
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
