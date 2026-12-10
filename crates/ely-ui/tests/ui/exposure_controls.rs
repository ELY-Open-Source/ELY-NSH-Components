//! 1446 ExposureControls: generated from compose; renders and answers its checks.

use ely_video::{exposure_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(exposure_controls().ev(-0.3).on_metering(move |i: &u32| said.set(format!("metering {i}").into())))))
}

#[test]
fn exposure_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:metering 2").unwrap(), "missing {}; on screen: {:?}", "text:said:metering 2", app.screen().texts());
}
