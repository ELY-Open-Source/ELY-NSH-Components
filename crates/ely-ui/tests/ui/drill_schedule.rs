//! 2467 DrillSchedule: generated from compose; renders and answers its checks.

use ely_gov::{drill_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drill_schedule().drills(vec![vec!["2026-12-12".into(), "10:00".into(), "11:30".into(), "Fire drill".into(), "City Hall".into()]]).on_select(move |i: &u32| said.set(format!("drill {i}").into())))))
}

#[test]
fn drill_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Fire drill$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:drill 0").unwrap(), "missing {}; on screen: {:?}", "text:said:drill 0", app.screen().texts());
}
