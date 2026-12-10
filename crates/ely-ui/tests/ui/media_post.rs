//! 1864 MediaPost: generated from compose; renders and answers its checks.

use ely_social::{media_post};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_post().author("Theo").text("Ridge walk").images(vec!["a.png".into(), "b.png".into()]).captions(vec!["One".into(), "Two".into()]))))
}

#[test]
fn media_post_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Ridge walk").unwrap(), "missing {}; on screen: {:?}", "text:Ridge walk", app.screen().texts());
}
