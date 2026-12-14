//! 1149 KnowledgeBaseEditor: generated from compose; renders and answers its checks.

use ely_nsh_saas::{knowledge_base_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1400.0)).child(knowledge_base_editor().sections(vec!["Billing".into()]).title("Add a seat").text("Open billing").tags(vec!["seats".into()]).on_save(move |e: &ely_nsh_saas::KnowledgeBaseEditorEvent| { let ely_nsh_saas::KnowledgeBaseEditorEvent::Save(t, _, _, g, s) = e; said.set(format!("save {t} {} {s}", g.len()).into()) }))))
}

#[test]
fn knowledge_base_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISHED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ARTICLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Add a seat 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save Add a seat 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KB_ADD".into(), "QV0S0".into()), ("KB_CHECKED".into(), "QV1S0 {item}".into()), ("KB_MODES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n}".into()), ("KB_REMOVE".into(), "QV3S0 {tag}".into()), ("KB_SAVE".into(), "QV4S0".into()), ("KB_SECTION".into(), "QV5S0".into()), ("KB_STATE".into(), "QV6S0".into()), ("KB_STATES".into(), "QV7S0 | QV7S1".into()), ("KB_TAGS".into(), "QV8S0".into()), ("KB_TAG_HINT".into(), "QV9S0".into()), ("KB_TEXT".into(), "QV10S0".into()), ("KB_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1400.0)).child(knowledge_base_editor().sections(vec!["Billing".into()]).title("Add a seat").text("Open billing").tags(vec!["seats".into()]).on_save(move |e: &ely_nsh_saas::KnowledgeBaseEditorEvent| { let ely_nsh_saas::KnowledgeBaseEditorEvent::Save(t, _, _, g, s) = e; said.set(format!("save {t} {} {s}", g.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1400.0)).child(knowledge_base_editor().sections(vec!["Billing".into()]).title("Add a seat").text("Open billing").tags(vec!["seats".into()]).on_save(move |e: &ely_nsh_saas::KnowledgeBaseEditorEvent| { let ely_nsh_saas::KnowledgeBaseEditorEvent::Save(t, _, _, g, s) = e; said.set(format!("save {t} {} {s}", g.len()).into()) }))))
}

#[test]
fn knowledge_base_editor_overrides_copy() {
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
