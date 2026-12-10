//! 0711 CustomsStatusCard: generated from compose; renders and answers its checks.

use ely_logistics::{customs_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customs_status_card().stage(2).hold("INVOICE MISSING").duty(42.5).currency("USD").on_pay(move || said.set("pay".into()))))
}

#[test]
fn customs_status_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INVOICE MISSING").unwrap(), "missing {}; on screen: {:?}", "text:INVOICE MISSING", app.screen().texts());
    assert!(app.screen().matches("label:Assessed duty 42.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Assessed duty 42.50 USD", app.screen().texts());
    app.press("text:PAY DUTIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
