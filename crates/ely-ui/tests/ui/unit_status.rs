//! 2492 UnitStatus: generated from compose; renders and answers its checks.

use ely_gov::{UnitStatusEvent, unit_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unit_status().units(vec!["Car 12".into(), "Car 14".into()]).states(vec![0, 1]).on_set(move |e: &UnitStatusEvent| { let UnitStatusEvent::Set(u, s) = e; said.set(format!("set {u} {s}").into()) }))))
}

#[test]
fn unit_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Car 14$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:On scene").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 1 2").unwrap(), "missing {}; on screen: {:?}", "text:said:set 1 2", app.screen().texts());
}
