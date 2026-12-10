//! 1054 WorkspaceCreate: generated from compose; renders and answers its checks.

use ely_saas::{workspace_create};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(workspace_create().domain(".acme.app").sizes(vec!["Just me".into(), "2–10".into()]).on_create(move |e: &ely_saas::WorkspaceCreateEvent| { let ely_saas::WorkspaceCreateEvent::Create(_, _, t) = e; said.set(format!("team {t}").into()) }))))
}

#[test]
fn workspace_create_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2–10").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CREATE WORKSPACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:team 1").unwrap(), "missing {}; on screen: {:?}", "text:said:team 1", app.screen().texts());
}
