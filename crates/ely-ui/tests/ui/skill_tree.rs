//! 1027 SkillTree: generated from compose; renders and answers its checks.

use ely_nsh_education::{skill_tree};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(skill_tree().skills(vec!["Counting".into(), "Adding".into()]).parents(vec![0, 0]).locked(vec![1])))
}

#[test]
fn skill_tree_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SKILL TREE").unwrap(), "missing {}; on screen: {:?}", "text:SKILL TREE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SK_FORMAT".into(), "QV0S0 {value}".into()), ("SK_LABEL".into(), "QV1S0".into()), ("SK_NEEDS".into(), "QV2S0".into()), ("SK_NEEDS_TITLE".into(), "QV3S0".into()), ("SK_NONE".into(), "QV4S0".into()), ("SK_PICK".into(), "QV5S0".into()), ("SK_PROGRESS".into(), "QV6S0".into()), ("SK_START".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(skill_tree().skills(vec!["Counting".into(), "Adding".into()]).parents(vec![0, 0]).locked(vec![1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(skill_tree().skills(vec!["Counting".into(), "Adding".into()]).parents(vec![0, 0]).locked(vec![1])))
}

#[test]
fn skill_tree_overrides_copy() {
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
