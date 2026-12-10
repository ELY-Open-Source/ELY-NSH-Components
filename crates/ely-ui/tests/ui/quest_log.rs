//! 2122 QuestLog: generated from compose; renders and answers its checks.

use ely_game::{quest_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quest_log().groups(vec![0, 1]).quests(vec!["Gate".into(), "Well".into()]).accounts(vec!["Open it.".into(), "Fix it.".into()]).on_track(move |i: &u32| said.set(format!("track {i}").into())))))
}

#[test]
fn quest_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:WELL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:TRACK QUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track 1").unwrap(), "missing {}; on screen: {:?}", "text:said:track 1", app.screen().texts());
}
