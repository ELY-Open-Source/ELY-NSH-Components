//! 2580 EntityGraph: generated from compose; renders and answers its checks.

use ely_ai::{entity_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(entity_graph().kinds(vec!["Person".into()]).points(vec![vec![0.0, 0.2, 0.4, 3.0]]).relations(vec![vec!["Ada".into(), "works at".into(), "Acme".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn entity_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:works at").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
