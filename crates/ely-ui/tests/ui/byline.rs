//! 1959 Byline: generated from compose; renders and answers its checks.

use ely_media::{byline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(byline().author("Ana").published("08:00").on_follow(move |v: &bool| said.set(format!("follow {v}").into())))))
}

#[test]
fn byline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:follow true").unwrap(), "missing {}; on screen: {:?}", "text:said:follow true", app.screen().texts());
}
