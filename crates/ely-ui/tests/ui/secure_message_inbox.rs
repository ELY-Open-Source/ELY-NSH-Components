//! 0584 SecureMessageInbox: generated from compose; renders and answers its checks.

use ely_banking::{secure_message_inbox};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(secure_message_inbox().subjects(vec!["CARD DELIVERY".into()]).previews(vec!["It ships today.".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn secure_message_inbox_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:It ships today.").unwrap(), "missing {}; on screen: {:?}", "text:It ships today.", app.screen().texts());
    app.press("text:NEW MESSAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:compose").unwrap(), "missing {}; on screen: {:?}", "text:said:compose", app.screen().texts());
}
