//! 1958 ArticleBody: generated from compose; renders and answers its checks.

use ely_media::{article_body};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_body().headings(vec!["Start".into(), "Flood".into()]).paragraphs(vec!["One".into(), "Two".into()]).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn article_body_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Flood >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}
