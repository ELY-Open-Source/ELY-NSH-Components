//! 1110 InvoiceTable: generated from compose; renders and answers its checks.

use ely_saas::{invoice_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(invoice_table().numbers(vec!["INV-001".into(), "INV-002".into()]).amounts(vec![120.0, 80.0]).statuses(vec![0, 2]).currency("USD").on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn invoice_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/80\\.00/").unwrap(), "missing {}; on screen: {:?}", "text:/80\\.00/", app.screen().texts());
    app.press("text:OVERDUE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:INV-002").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:get 1").unwrap(), "missing {}; on screen: {:?}", "text:said:get 1", app.screen().texts());
}
