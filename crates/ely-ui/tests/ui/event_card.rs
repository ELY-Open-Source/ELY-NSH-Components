//! 1909 EventCard: generated from compose; renders and answers its checks.

use ely_social::{event_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_card().title("Night ride").date("DEC 12").on_rsvp(move || said.set("rsvp".into())))))
}

#[test]
fn event_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RSVP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rsvp").unwrap(), "missing {}; on screen: {:?}", "text:said:rsvp", app.screen().texts());
}
