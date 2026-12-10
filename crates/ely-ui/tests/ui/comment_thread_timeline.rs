//! 1466 CommentThreadTimeline: generated from compose; renders and answers its checks.

use ely_video::{comment_thread_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_thread_timeline().duration(120.0).marks(vec![12.0]).authors(vec!["Ana".into()]).comments(vec!["Hold this shot longer.".into()]).times(vec!["9:40".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn comment_thread_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/hold this shot/i").unwrap(), "missing {}; on screen: {:?}", "text:/hold this shot/i", app.screen().texts());
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve", app.screen().texts());
}
