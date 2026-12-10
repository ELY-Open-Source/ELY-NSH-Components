//! 1232 IndexAdvisor: generated from compose; renders and answers its checks.

use ely_devtools::{index_advisor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(index_advisor().targets(vec!["orders(user_id)".into(), "users(email)".into()]).reasons(vec!["Scan".into(), "Lookup".into()]).gains(vec![40.0, 12.0]).statements(vec!["CREATE INDEX a".into(), "CREATE INDEX b".into()]).on_create(move |i: &u32| said.set(format!("make {i}").into())))))
}

#[test]
fn index_advisor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE INDEX >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:make 1").unwrap(), "missing {}; on screen: {:?}", "text:said:make 1", app.screen().texts());
}
