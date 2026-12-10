//! 0588 AccountClosureRequest: generated from compose; renders and answers its checks.

use ely_banking::{account_closure_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_request().accounts(vec!["SAVINGS".into()]).destinations(vec!["CHECKING".into()])))
}

#[test]
fn account_closure_request_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECKING").unwrap(), "missing {}; on screen: {:?}", "text:CHECKING", app.screen().texts());
    assert!(app.screen().matches("text:REASON FOR CLOSING").unwrap(), "missing {}; on screen: {:?}", "text:REASON FOR CLOSING", app.screen().texts());
}
