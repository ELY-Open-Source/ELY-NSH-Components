//! 0474 AccountClosureFlow: generated from compose; renders and answers its checks.

use ely_finance::{account_closure_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_flow().destinations(vec!["ANOTHER BROKER".into()])))
}

#[test]
fn account_closure_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ANOTHER BROKER").unwrap(), "missing {}; on screen: {:?}", "text:ANOTHER BROKER", app.screen().texts());
}
