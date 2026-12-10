//! 0659 ServiceChatEntry: generated from compose; renders and answers its checks.

use ely_commerce::{service_chat_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(service_chat_entry().agents(3).wait("2 MIN").topics(vec!["MY ORDER".into()]).on_start(move |i: &u32| said.set(format!("start {i}").into()))))
}

#[test]
fn service_chat_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUPPORT CHAT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:MY ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0", app.screen().texts());
}
