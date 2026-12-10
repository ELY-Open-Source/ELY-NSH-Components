//! 1445 ShutterButton: generated from compose; renders and answers its checks.

use ely_video::{shutter_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shutter_button().shots(11).live(true).on_shoot(move || said.set("shoot".into())))))
}

#[test]
fn shutter_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shoot").unwrap(), "missing {}; on screen: {:?}", "text:said:shoot", app.screen().texts());
}
