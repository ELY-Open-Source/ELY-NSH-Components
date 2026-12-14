//! 1095 AuditLogTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{audit_log_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(audit_log_table().actors(vec!["Ana".into()]).actions(vec!["changed role".into()]).targets(vec!["Ben".into()]).times(vec!["09:40".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn audit_log_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_ADD".into(), "QV0S0".into()), ("AL_CLEAR".into(), "QV1S0".into()), ("AL_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AL_COUNT".into(), "QV3S0 {n}".into()), ("AL_EMPTY".into(), "QV4S0".into()), ("AL_EXPORT".into(), "QV5S0".into()), ("AL_FILTERS".into(), "QV6S0".into()), ("AL_LABEL".into(), "QV7S0".into()), ("AL_MORE".into(), "QV8S0".into()), ("AL_NEXT".into(), "QV9S0".into()), ("AL_PAGE".into(), "QV10S0 {n}".into()), ("AL_PAGES".into(), "QV11S0".into()), ("AL_PREVIOUS".into(), "QV12S0".into()), ("AL_REMOVE".into(), "QV13S0 {name}".into()), ("AL_SORT".into(), "QV14S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(audit_log_table().actors(vec!["Ana".into()]).actions(vec!["changed role".into()]).targets(vec!["Ben".into()]).times(vec!["09:40".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(audit_log_table().actors(vec!["Ana".into()]).actions(vec!["changed role".into()]).targets(vec!["Ben".into()]).times(vec!["09:40".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn audit_log_table_overrides_copy() {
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
