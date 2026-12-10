//! 0478 TransactionDetail: generated from compose; renders and answers its checks.

use ely_banking::{transaction_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_detail().merchant("CAFE").amount(-4.5).currency("USD").on_dispute(move || said.set("dispute".into()))))
}

#[test]
fn transaction_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Amount -4.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Amount -4.50 USD", app.screen().texts());
    app.press("text:DISPUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute", app.screen().texts());
}
