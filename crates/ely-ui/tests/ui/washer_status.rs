//! 1515 WasherStatus: generated from compose; renders and answers its checks.

use ely_home::{washer_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(washer_status().program("Cotton 40°").stage(1).left("0:42").on_pause(move || said.set("pause".into())))))
}

#[test]
fn washer_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAUSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pause").unwrap(), "missing {}; on screen: {:?}", "text:said:pause", app.screen().texts());
}
