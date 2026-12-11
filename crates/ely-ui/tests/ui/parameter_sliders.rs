//! 2586 ParameterSliders: generated from compose; renders and answers its checks.

use ely_ai::{parameter_sliders};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parameter_sliders().temperature(0.7).top(0.9).tokens(1024.0).on_reset(move || said.set("reset".into())))))
}

#[test]
fn parameter_sliders_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET DEFAULTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
