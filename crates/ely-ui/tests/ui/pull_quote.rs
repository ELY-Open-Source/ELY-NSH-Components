//! 1960 PullQuote: generated from compose; renders and answers its checks.

use ely_media::{pull_quote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pull_quote().quote("We hold the line").cite("Mayor").on_share(move || said.set("share".into())))))
}

#[test]
fn pull_quote_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Share quote").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
