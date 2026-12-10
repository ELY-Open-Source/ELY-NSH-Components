//! 1557 DoorAccessLog: generated from compose; renders and answers its checks.

use ely_home::{door_access_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_access_log().door("Front door").on_earlier(move || said.set("earlier".into())))))
}

#[test]
fn door_access_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD EARLIER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:earlier").unwrap(), "missing {}; on screen: {:?}", "text:said:earlier", app.screen().texts());
}
