//! 2189 PumpControl: generated from compose; renders and answers its checks.

use ely_industry::{pump_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pump_control().name("P-101A").speed(70.0).hours(1280.0).on_run(move |v: &bool| said.set(format!("run {v}").into())))))
}

#[test]
fn pump_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1280").unwrap(), "missing {}; on screen: {:?}", "text:1280", app.screen().texts());
    app.press("label:Pump power").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run true").unwrap(), "missing {}; on screen: {:?}", "text:said:run true", app.screen().texts());
}
