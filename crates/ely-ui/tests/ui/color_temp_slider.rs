//! 1503 ColorTempSlider: generated from compose; renders and answers its checks.

use ely_home::{color_temp_slider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_temp_slider().kelvin(3000.0).on_change(move |k: &f64| said.set(format!("kelvin {k}").into())))))
}

#[test]
fn color_temp_slider_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAYLIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kelvin 6500").unwrap(), "missing {}; on screen: {:?}", "text:said:kelvin 6500", app.screen().texts());
}
