//! 0933 CourseSyllabus: generated from compose; renders and answers its checks.

use ely_nsh_education::{course_syllabus};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_syllabus().title("Data Basics").rows(vec![vec!["Week 1".into(), "".into(), "".into()], vec!["Tables".into(), "Video".into(), "Mon".into()]]).depths(vec![0, 1])))
}

#[test]
fn course_syllabus_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WEEK 1").unwrap(), "missing {}; on screen: {:?}", "text:WEEK 1", app.screen().texts());
    assert!(app.screen().matches("text:TABLES").unwrap(), "missing {}; on screen: {:?}", "text:TABLES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SY_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SY_LABEL".into(), "QV1S0".into()), ("SY_TOTALS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SY_TOTALS_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_syllabus().title("Data Basics").rows(vec![vec!["Week 1".into(), "".into(), "".into()], vec!["Tables".into(), "Video".into(), "Mon".into()]]).depths(vec![0, 1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_syllabus().title("Data Basics").rows(vec![vec!["Week 1".into(), "".into(), "".into()], vec!["Tables".into(), "Video".into(), "Mon".into()]]).depths(vec![0, 1])))
}

#[test]
fn course_syllabus_overrides_copy() {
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
