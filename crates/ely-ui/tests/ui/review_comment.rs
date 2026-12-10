//! 1168 ReviewComment: generated from compose; renders and answers its checks.

use ely_devtools::{review_comment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_comment().path("a.rs").code("let x = 1;\nlet y = 2;").marked(vec![2]).authors(vec!["Ada".into()]).comments(vec!["Rename y".into()]).times(vec!["1h".into()]).on_resolve(move || said.set("resolved".into())))))
}

#[test]
fn review_comment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolved").unwrap(), "missing {}; on screen: {:?}", "text:said:resolved", app.screen().texts());
}
