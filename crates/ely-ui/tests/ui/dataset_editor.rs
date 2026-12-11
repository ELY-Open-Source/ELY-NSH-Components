//! 2597 DatasetEditor: generated from compose; renders and answers its checks.

use ely_ai::{dataset_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dataset_editor().rows(vec![vec!["1".into(), "Hi".into(), "Hello!".into(), "train".into()]]).on_add(move || said.set("add".into())))))
}

#[test]
fn dataset_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Hello!").unwrap(), "missing {}; on screen: {:?}", "text:Hello!", app.screen().texts());
    app.press("text:ADD ROW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
