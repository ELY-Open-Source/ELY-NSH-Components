//! 1270 AiChatSidebar: generated from compose; renders and answers its checks.

use ely_devtools::{ai_chat_sidebar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ai_chat_sidebar().authors(vec!["me".into(), "ai".into()]).messages(vec!["Why does this panic?".into(), "The index is out of range.".into()]).times(vec!["09:12".into(), "09:12".into()]).me("me").files(vec!["main.rs".into()]))))
}

#[test]
fn ai_chat_sidebar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The index is out of range.").unwrap(), "missing {}; on screen: {:?}", "text:The index is out of range.", app.screen().texts());
}
