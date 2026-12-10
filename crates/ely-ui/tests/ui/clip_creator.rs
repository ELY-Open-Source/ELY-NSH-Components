//! 1494 ClipCreator: generated from compose; renders and answers its checks.

use ely_video::{ClipCreatorEvent, clip_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_creator().on_create(move |e: &ClipCreatorEvent| if let ClipCreatorEvent::Create(_, a, b) = e { said.set(format!("create {a} {b}").into()) }))))
}

#[test]
fn clip_creator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create 30 0").unwrap(), "missing {}; on screen: {:?}", "text:said:create 30 0", app.screen().texts());
}
