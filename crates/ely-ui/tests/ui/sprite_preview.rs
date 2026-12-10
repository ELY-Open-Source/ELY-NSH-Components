//! 2168 SpritePreview: generated from compose; renders and answers its checks.

use ely_game::{sprite_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sprite_preview().frames(vec!["a.png".into(), "b.png".into()]).fps(12.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn sprite_preview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}
