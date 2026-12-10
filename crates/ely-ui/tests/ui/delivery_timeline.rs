//! 0650 DeliveryTimeline: generated from compose; renders and answers its checks.

use ely_commerce::{delivery_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_timeline().events(vec!["PICKED UP".into(), "SORTED".into()]).times(vec!["08:10".into(), "13:02".into()]).places(vec!["OSLO".into(), "BERGEN".into()])))
}

#[test]
fn delivery_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SORTED").unwrap(), "missing {}; on screen: {:?}", "text:SORTED", app.screen().texts());
}
