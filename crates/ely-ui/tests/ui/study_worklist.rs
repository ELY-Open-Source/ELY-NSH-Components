//! 0885 StudyWorklist: generated from compose; renders and answers its checks.

use ely_nsh_medical::{study_worklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_worklist().rows(vec![vec!["08:10".into(), "Lie, I.".into(), "CT".into(), "Chest".into(), "Unread".into()], vec!["08:20".into(), "Berg, O.".into(), "MR".into(), "Knee".into(), "Unread".into()]]).modalities(vec!["CT".into(), "MR".into()])))
}

#[test]
fn study_worklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Knee").unwrap(), "missing {}; on screen: {:?}", "text:Knee", app.screen().texts());
    app.press("text:CT >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Knee").unwrap(), "still shows {}; on screen: {:?}", "text:Knee", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SW_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("SW_EMPTY".into(), "QV1S0".into()), ("SW_LABEL".into(), "QV2S0".into()), ("SW_MODALITY".into(), "QV3S0".into()), ("SW_UNREAD".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_worklist().rows(vec![vec!["08:10".into(), "Lie, I.".into(), "CT".into(), "Chest".into(), "Unread".into()], vec!["08:20".into(), "Berg, O.".into(), "MR".into(), "Knee".into(), "Unread".into()]]).modalities(vec!["CT".into(), "MR".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_worklist().rows(vec![vec!["08:10".into(), "Lie, I.".into(), "CT".into(), "Chest".into(), "Unread".into()], vec!["08:20".into(), "Berg, O.".into(), "MR".into(), "Knee".into(), "Unread".into()]]).modalities(vec!["CT".into(), "MR".into()])))
}

#[test]
fn study_worklist_overrides_copy() {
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
