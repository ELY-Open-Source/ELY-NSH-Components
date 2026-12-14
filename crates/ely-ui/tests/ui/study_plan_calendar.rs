//! 1043 StudyPlanCalendar: generated from compose; renders and answers its checks.

use ely_nsh_education::{study_plan_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_plan_calendar().blocks(vec![vec!["0".into(), "16:00".into(), "17:30".into(), "Maths".into(), "Unit 3 review".into()]]).goal(6.0)))
}

#[test]
fn study_plan_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.5 / 6 H").unwrap(), "missing {}; on screen: {:?}", "text:1.5 / 6 H", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP2_ACTIONS".into(), "QV0S0".into()), ("SP2_KEYS".into(), "QV1S0 | QV1S1".into()), ("SP2_LABEL".into(), "QV2S0".into()), ("SP2_NOW".into(), "QV3S0".into()), ("SP2_PLANNED".into(), "QV4S0".into()), ("SP2_READOUT".into(), "QV5S0 {h} {goal}".into()), ("SP2_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_plan_calendar().blocks(vec![vec!["0".into(), "16:00".into(), "17:30".into(), "Maths".into(), "Unit 3 review".into()]]).goal(6.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_plan_calendar().blocks(vec![vec!["0".into(), "16:00".into(), "17:30".into(), "Maths".into(), "Unit 3 review".into()]]).goal(6.0)))
}

#[test]
fn study_plan_calendar_overrides_copy() {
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
