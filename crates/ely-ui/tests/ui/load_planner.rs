//! 0761 LoadPlanner: generated from compose; renders and answers its checks.

use ely_logistics::{load_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(load_planner().orders(vec!["NS-1".into(), "NS-2".into()]).weights(vec![800.0, 900.0]).volumes(vec![4.0, 5.0]).capacity(vec![1000.0, 20.0])))
}

#[test]
fn load_planner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NS-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:CAPACITY EXCEEDED").unwrap(), "still shows {}; on screen: {:?}", "text:CAPACITY EXCEEDED", app.screen().texts());
    app.press("text:NS-2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CAPACITY EXCEEDED").unwrap(), "missing {}; on screen: {:?}", "text:CAPACITY EXCEEDED", app.screen().texts());
}
