//! 1195 WorkflowYamlEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{workflow_yaml_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_yaml_editor().path("ci.yml").value("on: push\njobs:\n  build: {}").on_save(move |t: &String| said.set(format!("saved {}", t.lines().count()).into())))))
}

#[test]
fn workflow_yaml_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:saved 3").unwrap(), "missing {}; on screen: {:?}", "text:said:saved 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WY_EDITOR_WORDS".into(), "QV0S0 {line} {col} | QV0S1 | QV0S2 | QV0S3".into()), ("WY_ERRORS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WY_HEADING".into(), "QV2S0 {n}".into()), ("WY_JUMP".into(), "QV3S0 {field}".into()), ("WY_LABEL".into(), "QV4S0".into()), ("WY_LINE".into(), "QV5S0 {n}".into()), ("WY_SAVE".into(), "QV6S0".into()), ("WY_SUMMARY".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_yaml_editor().path("ci.yml").value("on: push\njobs:\n  build: {}").on_save(move |t: &String| said.set(format!("saved {}", t.lines().count()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_yaml_editor().path("ci.yml").value("on: push\njobs:\n  build: {}").on_save(move |t: &String| said.set(format!("saved {}", t.lines().count()).into())))))
}

#[test]
fn workflow_yaml_editor_overrides_copy() {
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
