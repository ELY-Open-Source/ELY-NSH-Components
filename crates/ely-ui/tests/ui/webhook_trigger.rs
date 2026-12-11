//! 2616 WebhookTrigger: generated from compose; renders and answers its checks.

use ely_ai::{webhook_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(webhook_trigger().url("hooks.example/wf/42").secret("s3cr3t").rows(vec![vec!["09:40".into(), "200".into(), "84".into()]]).on_test(move || said.set("test".into())))))
}

#[test]
fn webhook_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:84").unwrap(), "missing {}; on screen: {:?}", "text:84", app.screen().texts());
    app.press("text:SEND TEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}
