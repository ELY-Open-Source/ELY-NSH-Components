//! 1279 TimeRuler: generated from compose; renders and answers its checks.

use ely_audio::{time_ruler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(time_ruler().at(30.0).duration(120.0).tempo(120.0).on_format(move |i: &u32| said.set(format!("format {i}").into())))))
}

#[test]
fn time_ruler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:00:30").unwrap(), "missing {}; on screen: {:?}", "text:00:30", app.screen().texts());
    app.press("text:MINUTES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:format 1").unwrap(), "missing {}; on screen: {:?}", "text:said:format 1", app.screen().texts());
}
