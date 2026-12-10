//! 0460 PriceAlertForm: generated from compose; renders and answers its checks.

use ely_finance::{price_alert_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_alert_form().symbol("AAPL").price(190.0).on_submit(move |e: &ely_finance::PriceAlertFormEvent| { let ely_finance::PriceAlertFormEvent::Submit(l, d, c, _) = e; said.set(format!("alert {l} {d} {}", c.len()).into()) })))
}

#[test]
fn price_alert_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert 190 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:alert 190 0 1", app.screen().texts());
}
