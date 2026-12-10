//! 2173 DialogueTreeEditor: generated from compose; renders and answers its checks.

use ely_game::{dialogue_tree_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dialogue_tree_editor().conversation("Gate").nodes(12).dead(2).on_check(move || said.set("check".into())))))
}

#[test]
fn dialogue_tree_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VALIDATE GRAPH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:check").unwrap(), "missing {}; on screen: {:?}", "text:said:check", app.screen().texts());
}
