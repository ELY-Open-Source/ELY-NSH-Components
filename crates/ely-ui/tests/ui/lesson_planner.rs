//! 0991 LessonPlanner: generated from compose; renders and answers its checks.

use ely_nsh_education::{LessonPlannerEvent, lesson_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_planner().title("Fractions 4").date("2026-12-14").objective("Add fractions with unlike denominators.").steps(vec!["Warm-up".into()]).on_save(move |e: &LessonPlannerEvent| { let LessonPlannerEvent::Save(d, _, s) = e; said.set(format!("save {d} {}", s.len()).into()) })))
}

#[test]
fn lesson_planner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 2026-12-14 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 2026-12-14 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LN_ADD".into(), "QV0S0".into()), ("LN_ADD_TAG".into(), "QV1S0".into()), ("LN_DATE".into(), "QV2S0".into()), ("LN_DATE_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("LN_INDEX".into(), "QV4S0".into()), ("LN_LIMIT".into(), "QV5S0".into()), ("LN_MATERIALS".into(), "QV6S0".into()), ("LN_MONTHS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6 | QV7S7 | QV7S8 | QV7S9 | QV7S10 | QV7S11".into()), ("LN_OBJECTIVE".into(), "QV8S0".into()), ("LN_OBJECTIVE_HINT".into(), "QV9S0".into()), ("LN_REMOVE".into(), "QV10S0 {tag}".into()), ("LN_SAVE".into(), "QV11S0".into()), ("LN_STEP".into(), "QV12S0 {n}".into()), ("LN_STEPS".into(), "QV13S0".into()), ("LN_STEP_KEYS".into(), "QV14S0 {name} | QV14S1 {name} | QV14S2 {name}".into()), ("LN_TAG_HINT".into(), "QV15S0".into()), ("LN_WEEKDAYS".into(), "QV16S0 | QV16S1 | QV16S2 | QV16S3 | QV16S4 | QV16S5 | QV16S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_planner().title("Fractions 4").date("2026-12-14").objective("Add fractions with unlike denominators.").steps(vec!["Warm-up".into()]).on_save(move |e: &LessonPlannerEvent| { let LessonPlannerEvent::Save(d, _, s) = e; said.set(format!("save {d} {}", s.len()).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_planner().title("Fractions 4").date("2026-12-14").objective("Add fractions with unlike denominators.").steps(vec!["Warm-up".into()]).on_save(move |e: &LessonPlannerEvent| { let LessonPlannerEvent::Save(d, _, s) = e; said.set(format!("save {d} {}", s.len()).into()) })))
}

#[test]
fn lesson_planner_overrides_copy() {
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
