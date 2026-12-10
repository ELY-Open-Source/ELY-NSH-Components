//! 2128 LobbyScreen: generated from compose; renders and answers its checks.

use ely_game::{lobby_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lobby_screen().players(vec!["Ana".into(), "Bo".into()]).ready(1).host(true).on_start(move || said.set("start".into())))))
}

#[test]
fn lobby_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START MATCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
