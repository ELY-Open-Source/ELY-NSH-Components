//! 1985 LikeDislike: generated from compose; renders and answers its checks.

use ely_media::{like_dislike};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(like_dislike().likes(9).dislikes(1).on_change(move |c: &u32| said.set(format!("pick {c}").into())))))
}

#[test]
fn like_dislike_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/9/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
