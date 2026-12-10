//! 1272 KeybindingEditor: generated from compose; renders and answers its checks.

use ely_devtools::{keybinding_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(keybinding_editor().commands(vec!["Save".into(), "Find".into()]).keys(vec!["Ctrl+S".into(), "Ctrl+F".into()]).contexts(vec!["editor".into(), "editor".into()]))))
}

#[test]
fn keybinding_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Ctrl+F").unwrap(), "missing {}; on screen: {:?}", "text:Ctrl+F", app.screen().texts());
}
