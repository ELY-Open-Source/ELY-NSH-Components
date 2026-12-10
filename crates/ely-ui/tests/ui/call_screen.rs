//! 1665 CallScreen: generated from compose; renders and answers its checks.

use ely_car::{call_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_screen().name("Sam Patel").number("+44 7700 900123").duration("02:14"))))
}

#[test]
fn call_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/02:14/").unwrap(), "missing {}; on screen: {:?}", "text:/02:14/", app.screen().texts());
}
