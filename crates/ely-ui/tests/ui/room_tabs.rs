//! 1522 RoomTabs: generated from compose; renders and answers its checks.

use ely_home::{room_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(room_tabs().rooms(vec!["Kitchen".into(), "Office".into()]).summaries(vec!["Lights on".into(), "Quiet".into()]))))
}

#[test]
fn room_tabs_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/lights on/i").unwrap(), "missing {}; on screen: {:?}", "text:/lights on/i", app.screen().texts());
}
