//! 1514 RobotVacuum: generated from compose; renders and answers its checks.

use ely_home::{robot_vacuum};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(robot_vacuum().running(true).progress(35.0).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn robot_vacuum_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 2").unwrap(), "missing {}; on screen: {:?}", "text:said:act 2", app.screen().texts());
}
