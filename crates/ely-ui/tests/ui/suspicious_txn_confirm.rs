//! 0582 SuspiciousTxnConfirm: generated from compose; renders and answers its checks.

use ely_banking::{suspicious_txn_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(suspicious_txn_confirm().details(vec!["VELD".into()]).on_block(move || said.set("block".into())))))
}

#[test]
fn suspicious_txn_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VELD").unwrap(), "missing {}; on screen: {:?}", "text:VELD", app.screen().texts());
    app.press("text:BLOCK TRANSFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:block").unwrap(), "missing {}; on screen: {:?}", "text:said:block", app.screen().texts());
}
