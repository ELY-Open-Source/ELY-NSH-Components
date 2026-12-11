//! 2552 ApprovalRequest: generated from compose; renders and answers its checks.

use ely_ai::{approval_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(approval_request().action("Send 3 emails").detail("To the trip group").risk(1).facts(vec!["gmail.send".into(), "3 people".into(), "Free".into()]).on_deny(move || said.set("deny".into())))))
}

#[test]
fn approval_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Send 3 emails/i").unwrap(), "missing {}; on screen: {:?}", "text:/Send 3 emails/i", app.screen().texts());
    app.press("text:DENY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deny").unwrap(), "missing {}; on screen: {:?}", "text:said:deny", app.screen().texts());
}
