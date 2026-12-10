//! 0991 LessonPlanner: generated from compose; renders and answers its checks.

use ely_education::{LessonPlannerEvent, lesson_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_planner().title("Fractions 4").date("2026-12-14").objective("Add fractions with unlike denominators.").steps(vec!["Warm-up".into()]).on_save(move |e: &LessonPlannerEvent| { if let LessonPlannerEvent::Save(d, _, s) = e { said.set(format!("save {d} {}", s.len()).into()) } })))
}

#[test]
fn lesson_planner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 2026-12-14 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 2026-12-14 1", app.screen().texts());
}
