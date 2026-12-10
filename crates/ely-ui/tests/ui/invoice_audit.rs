//! 0803 InvoiceAudit: generated from compose; renders and answers its checks.

use ely_logistics::{invoice_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_audit().invoice("INV-1").charges(vec!["LINEHAUL".into(), "FUEL".into()]).billed(vec![800.0, 120.0]).contracted(vec![800.0, 96.0]).currency("EUR").on_dispute(move |x: &f64| said.set(format!("dispute {x}").into()))))
}

#[test]
fn invoice_audit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+24.00").unwrap(), "missing {}; on screen: {:?}", "text:+24.00", app.screen().texts());
    app.press("text:DISPUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute 24").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute 24", app.screen().texts());
}
