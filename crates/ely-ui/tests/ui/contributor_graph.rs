//! 1175 ContributorGraph: generated from compose; renders and answers its checks.

use ely_devtools::{contributor_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(contributor_graph().people(vec!["Ada".into()]).weeks(vec!["W1".into(), "W2".into()]).commits(vec![vec![3.0, 5.0]]).on_people(move || said.set("people".into())))))
}

#[test]
fn contributor_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/: Ada$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:people").unwrap(), "missing {}; on screen: {:?}", "text:said:people", app.screen().texts());
}
