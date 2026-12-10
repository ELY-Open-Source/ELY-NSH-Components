//! 1367 GainReductionMeter: generated from compose; renders and answers its checks.

use ely_audio::{gain_reduction_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gain_reduction_meter().value(3.0).hold(6.5).on_reset(move || said.set("reset".into()))))
}

#[test]
fn gain_reduction_meter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-6.5").unwrap(), "missing {}; on screen: {:?}", "text:-6.5", app.screen().texts());
    app.press("text:RESET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
