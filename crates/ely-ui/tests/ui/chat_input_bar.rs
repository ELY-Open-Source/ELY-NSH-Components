//! 1857 ChatInputBar: generated from compose; renders and answers its checks.

use ely_social::{chat_input_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_input_bar().placeholder("Message").on_attach(move || said.set("attach".into())))))
}

#[test]
fn chat_input_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Attach").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:attach").unwrap(), "missing {}; on screen: {:?}", "text:said:attach", app.screen().texts());
}
