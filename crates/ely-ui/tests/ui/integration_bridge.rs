//! 1613 IntegrationBridge: generated from compose; renders and answers its checks.

use ely_home::{integration_bridge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(integration_bridge().pairs(vec!["HOST=hub.local".into()]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn integration_bridge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT BRIDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}
