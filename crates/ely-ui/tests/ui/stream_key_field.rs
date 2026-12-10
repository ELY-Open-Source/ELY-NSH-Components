//! 1490 StreamKeyField: generated from compose; renders and answers its checks.

use ely_video::{stream_key_field};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stream_key_field().value("live_8f2k-91x0").on_reset(move || said.set("reset".into())))))
}

#[test]
fn stream_key_field_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET KEY").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
