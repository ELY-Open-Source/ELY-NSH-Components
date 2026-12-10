//! 1979 SubscribeButton: generated from compose; renders and answers its checks.

use ely_media::{subscribe_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subscribe_button().on_subscribe(move |v: &bool| said.set(format!("sub {v}").into())))))
}

#[test]
fn subscribe_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub true").unwrap(), "missing {}; on screen: {:?}", "text:said:sub true", app.screen().texts());
}
