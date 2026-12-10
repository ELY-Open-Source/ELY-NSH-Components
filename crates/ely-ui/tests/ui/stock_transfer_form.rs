//! 0748 StockTransferForm: generated from compose; renders and answers its checks.

use ely_logistics::{StockTransferFormEvent, stock_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_transfer_form().warehouses(vec!["OSLO DC".into(), "BERGEN".into()]).on_transfer(move |e: &StockTransferFormEvent| { let StockTransferFormEvent::Transfer(f, t, _, q) = e; said.set(format!("transfer {f} {t} {q}").into()) })))
}

#[test]
fn stock_transfer_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT TRANSFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:transfer 0 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:transfer 0 1 1", app.screen().texts());
}
