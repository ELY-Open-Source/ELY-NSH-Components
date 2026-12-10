//! 1853 ForwardedMessage: generated from compose; renders and answers its checks.

use ely_social::{forwarded_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(forwarded_message().origin("Climbing club").author("Ines").text("Gym shut Friday").hops(1))))
}

#[test]
fn forwarded_message_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Gym shut Friday").unwrap(), "missing {}; on screen: {:?}", "text:Gym shut Friday", app.screen().texts());
}
