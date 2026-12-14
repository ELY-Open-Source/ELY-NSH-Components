//! 1135 EmailTemplateEditor: generated from compose; renders and answers its checks.

use ely_nsh_saas::{email_template_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(email_template_editor().templates(vec!["Welcome".into()]).subjects(vec!["Hi there".into()]).bodies(vec!["Glad you joined".into()]).on_save(move |e: &ely_nsh_saas::EmailTemplateEditorEvent| { if let ely_nsh_saas::EmailTemplateEditorEvent::Save(_, s, _) = e { said.set(format!("save {s}").into()) } }))))
}

#[test]
fn email_template_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE TEMPLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Hi there").unwrap(), "missing {}; on screen: {:?}", "text:said:save Hi there", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ET_BODY".into(), "QV0S0".into()), ("ET_BODY_HINT".into(), "QV1S0".into()), ("ET_CHECKED".into(), "QV2S0 {item}".into()), ("ET_COPY".into(), "QV3S0 {name}".into()), ("ET_COUNT".into(), "QV4S0 {n}".into()), ("ET_SAVE".into(), "QV5S0".into()), ("ET_SUBJECT".into(), "QV6S0".into()), ("ET_TEMPLATE".into(), "QV7S0".into()), ("ET_TEST".into(), "QV8S0".into()), ("ET_TOOLS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6 | QV9S7 | QV9S8 | QV9S9".into()), ("ET_TOOL_NAMES".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3 | QV10S4 | QV10S5 | QV10S6 | QV10S7 | QV10S8 | QV10S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(email_template_editor().templates(vec!["Welcome".into()]).subjects(vec!["Hi there".into()]).bodies(vec!["Glad you joined".into()]).on_save(move |e: &ely_nsh_saas::EmailTemplateEditorEvent| { if let ely_nsh_saas::EmailTemplateEditorEvent::Save(_, s, _) = e { said.set(format!("save {s}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(email_template_editor().templates(vec!["Welcome".into()]).subjects(vec!["Hi there".into()]).bodies(vec!["Glad you joined".into()]).on_save(move |e: &ely_nsh_saas::EmailTemplateEditorEvent| { if let ely_nsh_saas::EmailTemplateEditorEvent::Save(_, s, _) = e { said.set(format!("save {s}").into()) } }))))
}

#[test]
fn email_template_editor_overrides_copy() {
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
