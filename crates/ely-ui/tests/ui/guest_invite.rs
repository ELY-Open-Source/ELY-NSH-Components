//! 1496 GuestInvite: generated from compose; renders and answers its checks.

use ely_video::{guest_invite};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_invite().link("https://live.example/join/h3"))))
}

#[test]
fn guest_invite_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SCAN TO JOIN GREEN ROOM").unwrap(), "missing {}; on screen: {:?}", "text:SCAN TO JOIN GREEN ROOM", app.screen().texts());
}
