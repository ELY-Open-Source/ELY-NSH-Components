//! 0813 CustomerBillingStatement: generated from compose; renders and answers its checks.

use ely_logistics::{customer_billing_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_billing_statement().customer("NORDHUS").total(4120.5).currency("EUR").on_download(move || said.set("download".into()))))
}

#[test]
fn customer_billing_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Amount due 4120.50 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Amount due 4120.50 EUR", app.screen().texts());
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
