//! 1524 DeviceTile: generated from compose; renders and answers its checks.

use ely_home::{device_tile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_tile().name("Floor lamp").room("Lounge").connected(true).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[test]
fn device_tile_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:power true").unwrap(), "missing {}; on screen: {:?}", "text:said:power true", app.screen().texts());
}
