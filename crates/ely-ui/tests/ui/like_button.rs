//! 1870 LikeButton: generated from compose; renders and answers its checks.

use ely_social::{like_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(like_button().count(41).on_change(move |v: &bool| said.set(format!("like {v}").into())))))
}

#[test]
fn like_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LIKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:like true").unwrap(), "missing {}; on screen: {:?}", "text:said:like true", app.screen().texts());
}
