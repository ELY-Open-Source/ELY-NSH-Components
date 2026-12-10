//! 0998 ParentMessage: generated from compose; renders and answers its checks.

use ely_education::{parent_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parent_message().guardian("M. Haddad").student("Lina")))
}

#[test]
fn parent_message_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M. Haddad").unwrap(), "missing {}; on screen: {:?}", "text:M. Haddad", app.screen().texts());
}
