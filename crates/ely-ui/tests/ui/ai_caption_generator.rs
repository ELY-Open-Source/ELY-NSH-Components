//! 2029 AiCaptionGenerator: generated from compose; renders and answers its checks.

use ely_media::{ai_caption_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ai_caption_generator().drafts(vec!["One".into()]).on_generate(move |t: &u32| said.set(format!("gen {t}").into())))))
}

#[test]
fn ai_caption_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CASUAL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:GENERATE DRAFTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gen 2").unwrap(), "missing {}; on screen: {:?}", "text:said:gen 2", app.screen().texts());
}
