//! 2319 InverterStatus: generated from compose; renders and answers its checks.

use ely_energy::{inverter_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inverter_status().name("INV-07").state(3).running(true).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn inverter_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Fault$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Fault$/i", app.screen().texts());
    app.press("label:Inverter run switch").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run false").unwrap(), "missing {}; on screen: {:?}", "text:said:run false", app.screen().texts());
}
