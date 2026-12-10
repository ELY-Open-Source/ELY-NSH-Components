//! 0802 FreightInvoiceTable: generated from compose; renders and answers its checks.

use ely_logistics::{freight_invoice_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_invoice_table().rows(vec![vec!["INV-1".into(), "NORDPOST".into(), "820.00".into(), "DEC 30".into(), "OPEN".into()]]).amounts(vec![820.0]).currency("EUR").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn freight_invoice_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Selected total 820.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Selected total 820.00 EUR", app.screen().texts());
    app.press("text:INV-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
