//! 2036 SuperChat: generated from compose; renders and answers its checks.

use ely_media::{super_chat};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(super_chat().sender("Ana").amount("$20").message("Great set").on_thank(move || said.set("thank".into())))))
}

#[test]
fn super_chat_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:THANK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:thank").unwrap(), "missing {}; on screen: {:?}", "text:said:thank", app.screen().texts());
}
