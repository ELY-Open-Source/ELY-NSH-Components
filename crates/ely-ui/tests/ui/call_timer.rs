//! 1922 CallTimer: generated from compose; renders and answers its checks.

use ely_social::{call_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_timer().seconds(75).connected(true))))
}

#[test]
fn call_timer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/01:15/").unwrap(), "missing {}; on screen: {:?}", "label:/01:15/", app.screen().texts());
}
