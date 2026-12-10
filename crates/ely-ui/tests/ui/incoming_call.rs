//! 1919 IncomingCall: generated from compose; renders and answers its checks.

use ely_social::{incoming_call};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incoming_call().name("Mara").on_accept(move || said.set("accept".into())))))
}

#[test]
fn incoming_call_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Accept call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept").unwrap(), "missing {}; on screen: {:?}", "text:said:accept", app.screen().texts());
}
