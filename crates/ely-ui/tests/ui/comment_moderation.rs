//! 2026 CommentModeration: generated from compose; renders and answers its checks.

use ely_media::{comment_moderation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_moderation().authors(vec!["Lu".into()]).comments(vec!["spam".into()]).times(vec!["1 h".into()]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn comment_moderation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
