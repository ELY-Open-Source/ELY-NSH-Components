//! 1301 LoudnessMeter: generated from compose; renders and answers its checks.

use ely_audio::{loudness_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loudness_meter().momentary(-12.0).integrated(-14.2).range(6.5).peak(-1.1).history(vec![-15.0, -13.5]).on_target(move |i: &u32| said.set(format!("target {i}").into())))))
}

#[test]
fn loudness_meter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-14.2").unwrap(), "missing {}; on screen: {:?}", "text:-14.2", app.screen().texts());
    app.press("text:BROADCAST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:target 1").unwrap(), "missing {}; on screen: {:?}", "text:said:target 1", app.screen().texts());
}
