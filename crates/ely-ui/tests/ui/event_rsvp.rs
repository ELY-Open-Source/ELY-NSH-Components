//! 1910 EventRsvp: generated from compose; renders and answers its checks.

use ely_social::{event_rsvp};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_rsvp().title("Night ride").on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn event_rsvp_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAYBE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE RSVP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1", app.screen().texts());
}
