//! 0497 TransferReview: generated from compose; renders and answers its checks.

use ely_banking::{transfer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_review().amount("$120.00").on_edit(move || said.set("edit".into()))))
}

#[test]
fn transfer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$120.00").unwrap(), "missing {}; on screen: {:?}", "text:$120.00", app.screen().texts());
    app.press("text:EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}
