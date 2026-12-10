//! 1346 TapeMachineView: generated from compose; renders and answers its checks.

use ely_audio::{tape_machine_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tape_machine_view().position(30.0).length(1800.0).speeds(vec!["15 ips".into(), "30 ips".into()]).levels(vec![-3.0, -4.0]).on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[test]
fn tape_machine_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/30 ips/i").unwrap(), "missing {}; on screen: {:?}", "text:/30 ips/i", app.screen().texts());
}
