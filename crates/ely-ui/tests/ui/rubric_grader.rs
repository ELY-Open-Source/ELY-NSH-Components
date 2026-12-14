//! 0983 RubricGrader: generated from compose; renders and answers its checks.

use ely_nsh_education::{RubricGraderEvent, rubric_grader};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rubric_grader().student("Omar Said").criteria(vec!["Thesis".into()]).levels(vec!["Weak".into(), "Strong".into()]).on_save(move |e: &RubricGraderEvent| { let RubricGraderEvent::Save(l, _) = e; said.set(format!("save {l:?}").into()) })))
}

#[test]
fn rubric_grader_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STRONG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE GRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:save [1]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RG_COMMENT".into(), "QV0S0".into()), ("RG_HINT".into(), "QV1S0".into()), ("RG_INDEX".into(), "QV2S0".into()), ("RG_SAVE".into(), "QV3S0".into()), ("RG_TOTAL".into(), "QV4S0 {max}".into()), ("RG_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rubric_grader().student("Omar Said").criteria(vec!["Thesis".into()]).levels(vec!["Weak".into(), "Strong".into()]).on_save(move |e: &RubricGraderEvent| { let RubricGraderEvent::Save(l, _) = e; said.set(format!("save {l:?}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rubric_grader().student("Omar Said").criteria(vec!["Thesis".into()]).levels(vec!["Weak".into(), "Strong".into()]).on_save(move |e: &RubricGraderEvent| { let RubricGraderEvent::Save(l, _) = e; said.set(format!("save {l:?}").into()) })))
}

#[test]
fn rubric_grader_overrides_copy() {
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
