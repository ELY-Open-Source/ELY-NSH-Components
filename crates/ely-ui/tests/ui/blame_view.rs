//! 1162 BlameView: generated from compose; renders and answers its checks.

use ely_devtools::{blame_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(blame_view().commits(vec!["a1 Ada".into(), "b2 Lin".into()]).counts(vec![1, 2]).lines(vec!["fn a()".into(), "fn b()".into(), "fn c()".into()]).on_commit(move |i: &u32| said.set(format!("commit {i}").into())))))
}

#[test]
fn blame_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/fn c/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:commit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:commit 1", app.screen().texts());
}
