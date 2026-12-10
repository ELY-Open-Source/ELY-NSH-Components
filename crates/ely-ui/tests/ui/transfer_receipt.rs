//! 0498 TransferReceipt: generated from compose; renders and answers its checks.

use ely_banking::{transfer_receipt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(transfer_receipt().amount("$120.00").reference("TX42").on_share(move || said.set("share".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn transfer_receipt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$120.00").unwrap(), "missing {}; on screen: {:?}", "text:$120.00", app.screen().texts());
    app.press("text:SHARE RECEIPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
