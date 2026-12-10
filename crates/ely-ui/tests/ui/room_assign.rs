//! 1608 RoomAssign: generated from compose; renders and answers its checks.

use ely_home::{room_assign};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(room_assign().rooms(vec!["Kitchen".into()]).room("0").on_new(move || said.set("new".into())))))
}

#[test]
fn room_assign_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW ROOM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new").unwrap(), "missing {}; on screen: {:?}", "text:said:new", app.screen().texts());
}
