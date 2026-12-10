//! 2170 SceneHierarchy: generated from compose; renders and answers its checks.

use ely_game::{scene_hierarchy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scene_hierarchy().rows(vec![vec!["World".into(), "Root".into(), "Yes".into()]]).depths(vec![0]).on_add(move || said.set("add".into())))))
}

#[test]
fn scene_hierarchy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Add object").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
