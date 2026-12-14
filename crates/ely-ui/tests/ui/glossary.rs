//! 0947 Glossary: generated from compose; renders and answers its checks.

use ely_nsh_education::{glossary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glossary().terms(vec!["Median".into(), "Axis".into()]).meanings(vec!["The middle value".into(), "A reference line".into()])))
}

#[test]
fn glossary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Median").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:The middle value").unwrap(), "missing {}; on screen: {:?}", "text:The middle value", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GL_CLEAR".into(), "QV0S0".into()), ("GL_LABEL".into(), "QV1S0".into()), ("GL_LETTERS".into(), "QV2S0".into()), ("GL_PICK".into(), "QV3S0".into()), ("GL_PLACEHOLDER".into(), "QV4S0".into()), ("GL_SEARCH".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glossary().terms(vec!["Median".into(), "Axis".into()]).meanings(vec!["The middle value".into(), "A reference line".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glossary().terms(vec!["Median".into(), "Axis".into()]).meanings(vec!["The middle value".into(), "A reference line".into()])))
}

#[test]
fn glossary_overrides_copy() {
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
