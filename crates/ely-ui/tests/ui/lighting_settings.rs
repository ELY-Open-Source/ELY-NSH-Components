//! 1681 LightingSettings: generated from compose; renders and answers its checks.

use ely_car::{lighting_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lighting_settings().mode(2).on_extras(move |v: &Vec<String>| said.set(format!("extras {}", v.len()).into())))))
}

#[test]
fn lighting_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Auto high beam/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:extras 1").unwrap(), "missing {}; on screen: {:?}", "text:said:extras 1", app.screen().texts());
}
