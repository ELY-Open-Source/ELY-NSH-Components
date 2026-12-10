//! 1675 SteeringHeat: generated from compose; renders and answers its checks.

use ely_car::{steering_heat};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(steering_heat().on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn steering_heat_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 1").unwrap(), "missing {}; on screen: {:?}", "text:said:level 1", app.screen().texts());
}
