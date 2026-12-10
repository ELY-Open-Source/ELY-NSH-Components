//! 0921 WorkoutSummary: generated from compose; renders and answers its checks.

use ely_medical::{workout_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(workout_summary().kind("RUN").stats(vec!["32:10".into(), "5.2 KM".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn workout_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:5.2 KM").unwrap(), "missing {}; on screen: {:?}", "text:5.2 KM", app.screen().texts());
    app.press("text:SHARE WORKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
