//! 1436 SearchByTranscript: generated from compose; renders and answers its checks.

use ely_video::{search_by_transcript};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(search_by_transcript().lines(vec!["The tide comes in at six.".into(), "We left before dawn.".into()]).times(vec!["00:01:12".into(), "00:02:40".into()]).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn search_by_transcript_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:00:02:40").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}
