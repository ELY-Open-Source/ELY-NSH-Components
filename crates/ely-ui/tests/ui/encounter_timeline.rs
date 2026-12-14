//! 0856 EncounterTimeline: generated from compose; renders and answers its checks.

use ely_nsh_medical::{encounter_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(encounter_timeline().events(vec!["ED visit".into(), "Admission".into()]).times(vec!["MAR 1".into(), "MAR 2".into()]).kinds(vec![0, 1])))
}

#[test]
fn encounter_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ADMISSION").unwrap(), "missing {}; on screen: {:?}", "text:ADMISSION", app.screen().texts());
    app.press("text:VISITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:ADMISSION").unwrap(), "still shows {}; on screen: {:?}", "text:ADMISSION", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ET_KINDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("ET_LABEL".into(), "QV1S0".into()), ("ET_NOW".into(), "QV2S0".into()), ("ET_SHOW".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(encounter_timeline().events(vec!["ED visit".into(), "Admission".into()]).times(vec!["MAR 1".into(), "MAR 2".into()]).kinds(vec![0, 1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(encounter_timeline().events(vec!["ED visit".into(), "Admission".into()]).times(vec!["MAR 1".into(), "MAR 2".into()]).kinds(vec![0, 1])))
}

#[test]
fn encounter_timeline_overrides_copy() {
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
