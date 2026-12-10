//! 0934 LessonPlayer: generated from compose; renders and answers its checks.

use ely_education::{lesson_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_player().title("Tables").cues(vec!["Welcome back.".into()]).times(vec![0.0]).on_done(move || said.set("done".into()))))
}

#[test]
fn lesson_player_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MARK COMPLETE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done").unwrap(), "missing {}; on screen: {:?}", "text:said:done", app.screen().texts());
}
