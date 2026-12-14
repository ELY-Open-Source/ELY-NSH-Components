//! 0988 TeacherDashboard: generated from compose; renders and answers its checks.

use ely_nsh_education::{teacher_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(teacher_dashboard().values(vec!["4".into(), "112".into(), "23".into(), "78%".into()]).students(vec!["Omar Said".into()]).reasons(vec!["3 missing".into()]).on_student(move |i: &u32| said.set(format!("student {i}").into()))))
}

#[test]
fn teacher_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:112").unwrap(), "missing {}; on screen: {:?}", "text:112", app.screen().texts());
    app.press("text:OMAR SAID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:student 0").unwrap(), "missing {}; on screen: {:?}", "text:said:student 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_ALL_WELL".into(), "QV0S0".into()), ("TD_ATTENTION".into(), "QV1S0".into()), ("TD_ITEMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("TD_LESSONS".into(), "QV3S0".into()), ("TD_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("TD_NO_LESSONS".into(), "QV5S0".into()), ("TD_TODAY".into(), "QV6S0".into()), ("TD_TODAY_TAG".into(), "QV7S0".into()), ("TD_WEEKDAYS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(teacher_dashboard().values(vec!["4".into(), "112".into(), "23".into(), "78%".into()]).students(vec!["Omar Said".into()]).reasons(vec!["3 missing".into()]).on_student(move |i: &u32| said.set(format!("student {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(teacher_dashboard().values(vec!["4".into(), "112".into(), "23".into(), "78%".into()]).students(vec!["Omar Said".into()]).reasons(vec!["3 missing".into()]).on_student(move |i: &u32| said.set(format!("student {i}").into()))))
}

#[test]
fn teacher_dashboard_overrides_copy() {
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
