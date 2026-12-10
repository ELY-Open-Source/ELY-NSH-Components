//! 1784 GroupRide: generated from compose; renders and answers its checks.

use ely_travel::{group_ride};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_ride().on_action(move |i: &u32| said.set(format!("action {i}").into())))))
}

#[test]
fn group_ride_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNLOCK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 1").unwrap(), "missing {}; on screen: {:?}", "text:said:action 1", app.screen().texts());
}
