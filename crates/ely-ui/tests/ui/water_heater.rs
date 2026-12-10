//! 1518 WaterHeater: generated from compose; renders and answers its checks.

use ely_home::{water_heater};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_heater().temperature(52.0).target(55.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn water_heater_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 1", app.screen().texts());
}
