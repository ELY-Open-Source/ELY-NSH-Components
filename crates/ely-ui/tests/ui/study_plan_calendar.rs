//! 1043 StudyPlanCalendar: generated from compose; renders and answers its checks.

use ely_education::{study_plan_calendar};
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
