//! 2005 AudiobookPlayer: generated from compose; renders and answers its checks.

use ely_media::{audiobook_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audiobook_player().title("Sea Wolf").length(1200.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn audiobook_player_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}
