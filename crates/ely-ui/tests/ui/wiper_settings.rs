//! 1682 WiperSettings: generated from compose; renders and answers its checks.

use ely_car::{wiper_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wiper_settings().speed(1).sensitivity(3.0).on_wash(move || said.set("wash".into())))))
}

#[test]
fn wiper_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WASH SCREEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wash").unwrap(), "missing {}; on screen: {:?}", "text:said:wash", app.screen().texts());
}
