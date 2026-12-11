//! 2516 ElderlyCare: generated from compose; renders and answers its checks.

use ely_gov::{elderly_care};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(elderly_care().services(vec!["Meal delivery".into()]).hints(vec!["Lunch at home".into()]).costs(vec!["8 a day".into()]).on_call(move || said.set("call".into())))))
}

#[test]
fn elderly_care_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Lunch at home$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Lunch at home$/i", app.screen().texts());
    app.press("text:CALL HELPLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}
