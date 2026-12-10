//! 1413 NodeGraph: generated from compose; renders and answers its checks.

use ely_video::{node_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_graph().nodes(vec!["Primary".into(), "Curves".into(), "Key".into()]))))
}

#[test]
fn node_graph_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/3/").unwrap(), "missing {}; on screen: {:?}", "text:/3/", app.screen().texts());
}
