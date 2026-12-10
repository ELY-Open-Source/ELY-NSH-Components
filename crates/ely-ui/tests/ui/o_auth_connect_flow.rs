//! 1127 OAuthConnectFlow: generated from compose; renders and answers its checks.

use ely_saas::{o_auth_connect_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(o_auth_connect_flow().app("Slack").scopes(vec!["Read channels".into(), "Post messages".into()]).stage(0).on_authorize(move |v: &Vec<String>| said.set(format!("grant {}", v.len()).into()))))
}

#[test]
fn o_auth_connect_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Read channels").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ALLOW ACCESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grant 1").unwrap(), "missing {}; on screen: {:?}", "text:said:grant 1", app.screen().texts());
}
