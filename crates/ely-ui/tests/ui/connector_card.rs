//! 2568 ConnectorCard: generated from compose; renders and answers its checks.

use ely_ai::{connector_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connector_card().name("Drive").about("Files and folders").connected(false).scopes(vec!["Read".into()]).on_connect(move |c: &bool| said.set(format!("connect {c}").into())))))
}

#[test]
fn connector_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect true").unwrap(), "missing {}; on screen: {:?}", "text:said:connect true", app.screen().texts());
}
