//! 1501 LightControl: generated from compose; renders and answers its checks.

use ely_home::{light_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(light_control().name("Desk lamp").level(60.0).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[test]
fn light_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/desk lamp/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:power true").unwrap(), "missing {}; on screen: {:?}", "text:said:power true", app.screen().texts());
}
