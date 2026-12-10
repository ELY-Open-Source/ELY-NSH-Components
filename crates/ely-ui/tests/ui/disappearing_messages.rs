//! 1940 DisappearingMessages: generated from compose; renders and answers its checks.

use ely_social::{disappearing_messages};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(disappearing_messages().on_change(move |v: &bool| said.set(format!("timer {v}").into())))))
}

#[test]
fn disappearing_messages_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Disappearing timer").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:timer true").unwrap(), "missing {}; on screen: {:?}", "text:said:timer true", app.screen().texts());
}
