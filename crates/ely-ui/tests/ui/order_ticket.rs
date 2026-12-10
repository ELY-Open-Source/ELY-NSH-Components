//! 0380 OrderTicket: generated from compose; renders and answers its checks.

use ely_finance::{order_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_ticket().symbol("AAPL").price(10.0).power(1000.0).on_submit(move |e: &ely_finance::OrderTicketEvent| { let ely_finance::OrderTicketEvent::Submit(s, k, q, _) = e; said.set(format!("send {s} {k} {q}").into()) })))
}

#[test]
fn order_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10.00").unwrap(), "missing {}; on screen: {:?}", "text:10.00", app.screen().texts());
    app.press("text:SUBMIT BUY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 0 1", app.screen().texts());
}
