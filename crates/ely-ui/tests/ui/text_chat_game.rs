//! 2139 TextChatGame: generated from compose; renders and answers its checks.

use ely_game::{text_chat_game};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_chat_game().authors(vec!["Ana".into(), "".into()]).messages(vec!["gg".into(), "Round 2".into()]).me("Ana"))))
}

#[test]
fn text_chat_game_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:gg").unwrap(), "missing {}; on screen: {:?}", "text:gg", app.screen().texts());
    assert!(app.screen().matches("text:Round 2").unwrap(), "missing {}; on screen: {:?}", "text:Round 2", app.screen().texts());
}
