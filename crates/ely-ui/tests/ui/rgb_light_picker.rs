//! 1504 RgbLightPicker: generated from compose; renders and answers its checks.

use ely_home::{rgb_light_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rgb_light_picker().value("#ff5a1f").level(80.0))))
}

#[test]
fn rgb_light_picker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Brightness/").unwrap(), "missing {}; on screen: {:?}", "label:/Brightness/", app.screen().texts());
}
