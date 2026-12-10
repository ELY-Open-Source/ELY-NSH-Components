//! 1970 AudioArticle: generated from compose; renders and answers its checks.

use ely_media::{audio_article};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_article().title("Tides").narrator("Ana").length("6 min").on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[test]
fn audio_article_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1.5X").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:speed 2").unwrap(), "missing {}; on screen: {:?}", "text:said:speed 2", app.screen().texts());
}
