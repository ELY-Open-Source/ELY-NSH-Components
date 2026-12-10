//! 0847 WaitingRoomScreen: generated from compose; renders and answers its checks.

use ely_medical::{waiting_room_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waiting_room_screen().calls(vec!["A12 ROOM 3".into()]).rows(vec![vec!["A13".into(), "ROOM 2".into(), "Next".into()]])))
}

#[test]
fn waiting_room_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A13").unwrap(), "missing {}; on screen: {:?}", "text:A13", app.screen().texts());
}
