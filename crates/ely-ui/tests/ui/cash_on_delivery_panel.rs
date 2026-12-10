//! 0786 CashOnDeliveryPanel: generated from compose; renders and answers its checks.

use ely_logistics::{CashOnDeliveryPanelEvent, cash_on_delivery_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cash_on_delivery_panel().due(42.5).currency("NOK").on_collect(move |e: &CashOnDeliveryPanelEvent| { let CashOnDeliveryPanelEvent::Collect(m, _) = e; said.set(format!("collect {m}").into()) })))
}

#[test]
fn cash_on_delivery_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Amount due 42.50 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Amount due 42.50 NOK", app.screen().texts());
    app.press("text:CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM PAYMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:collect 1").unwrap(), "missing {}; on screen: {:?}", "text:said:collect 1", app.screen().texts());
}
