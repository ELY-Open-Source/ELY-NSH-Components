//! 0961 ClassTimer: generated from compose; renders and answers its checks.

use ely_education::{class_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_timer().activity("Pair work").on_start(move |m: &u32| said.set(format!("start {m}").into()))))
}

#[test]
fn class_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:5 MIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 5").unwrap(), "missing {}; on screen: {:?}", "text:said:start 5", app.screen().texts());
}
