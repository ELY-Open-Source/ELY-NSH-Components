//! 1126 IntegrationCard: generated from compose; renders and answers its checks.

use ely_saas::{integration_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(integration_card().name("Slack").summary("Post alerts").scopes(vec!["Read channels".into()]).connected(false).on_connect(move || said.set("connect".into()))))
}

#[test]
fn integration_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/read channels/i").unwrap(), "missing {}; on screen: {:?}", "text:/read channels/i", app.screen().texts());
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}
