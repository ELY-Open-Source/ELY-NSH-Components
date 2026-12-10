//! 0536 InvoicePaymentForm: generated from compose; renders and answers its checks.

use ely_banking::{invoice_payment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_payment_form().invoice(vec!["INV-204".into()]).due(320.0)))
}

#[test]
fn invoice_payment_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INV-204").unwrap(), "missing {}; on screen: {:?}", "text:INV-204", app.screen().texts());
    assert!(app.screen().matches("text:PAY FROM").unwrap(), "missing {}; on screen: {:?}", "text:PAY FROM", app.screen().texts());
}
