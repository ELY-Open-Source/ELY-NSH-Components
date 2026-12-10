//! 1164 CommitGraph: generated from compose; renders and answers its checks.

use ely_devtools::{commit_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_graph().branches(vec!["main".into(), "dev".into()]).lanes(vec![0, 1, 0]).messages(vec!["Init".into(), "Try".into(), "Merge".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn commit_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 2").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 2", app.screen().texts());
}
