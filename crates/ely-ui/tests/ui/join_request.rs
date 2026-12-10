//! 1912 JoinRequest: generated from compose; renders and answers its checks.

use ely_social::{join_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(join_request().name("Ola").since("3 years").on_approve(move || said.set("approve".into())))))
}

#[test]
fn join_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approve").unwrap(), "missing {}; on screen: {:?}", "text:said:approve", app.screen().texts());
}
