//! 0883 MeasurementTool: generated from compose; renders and answers its checks.

use ely_medical::{measurement_tool};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(measurement_tool().span(100.0).on_keep(move |d: &f64| { said.set(format!("keep {d:.1}").into()) })))
}

#[test]
fn measurement_tool_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE MEASURE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 70.7").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 70.7", app.screen().texts());
}
