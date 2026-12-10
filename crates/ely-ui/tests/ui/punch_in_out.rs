//! 1335 PunchInOut: generated from compose; renders and answers its checks.

use ely_audio::{punch_in_out};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(punch_in_out().start(9.0).end(12.0).total(64.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn punch_in_out_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IN & OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}
