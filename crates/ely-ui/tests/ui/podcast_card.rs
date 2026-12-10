//! 1995 PodcastCard: generated from compose; renders and answers its checks.

use ely_media::{podcast_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(podcast_card().title("Deep Sea").host("Ana").episodes(40).on_follow(move || said.set("follow".into())))))
}

#[test]
fn podcast_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:follow").unwrap(), "missing {}; on screen: {:?}", "text:said:follow", app.screen().texts());
}
