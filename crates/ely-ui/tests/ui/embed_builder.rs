//! 2064 EmbedBuilder: generated from compose; renders and answers its checks.

use ely_media::{embed_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(embed_builder().url("https://e.co/v/9"))))
}

#[test]
fn embed_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:400").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/width=\"400\"/").unwrap(), "missing {}; on screen: {:?}", "text:/width=\"400\"/", app.screen().texts());
}
