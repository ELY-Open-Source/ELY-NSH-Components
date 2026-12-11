//! 2604 NodePalette: generated from compose; renders and answers its checks.

use ely_ai::{node_palette};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_palette().groups(vec!["AI".into(), "Logic".into()]).nodes(vec!["LLM".into(), "If".into()]).members(vec![0, 1]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn node_palette_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^If$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}
