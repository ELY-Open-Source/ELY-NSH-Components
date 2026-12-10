//! 1844 ChatHeader: generated from compose; renders and answers its checks.

use ely_social::{chat_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_header().name("Mara Quinn").on_back(move || said.set("back".into())))))
}

#[test]
fn chat_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Back to chats").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:back").unwrap(), "missing {}; on screen: {:?}", "text:said:back", app.screen().texts());
}
