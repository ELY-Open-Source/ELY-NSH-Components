//! 2053 ArticleEditor: generated from compose; renders and answers its checks.

use ely_media::{article_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_editor().headline("Flood").on_submit(move |h: &String| said.set(format!("send {h}").into())))))
}

#[test]
fn article_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND TO EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send Flood").unwrap(), "missing {}; on screen: {:?}", "text:said:send Flood", app.screen().texts());
}
