//! 0618 CollectionRow: generated from compose; renders and answers its checks.

use ely_commerce::{collection_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collection_row().title("SPRING EDIT").names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn collection_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$49").unwrap(), "missing {}; on screen: {:?}", "text:$49", app.screen().texts());
    app.press("text:Browse full collection").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
