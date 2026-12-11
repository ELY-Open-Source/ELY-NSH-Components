//! 2370 TradeTicketEnergy: generated from compose; renders and answers its checks.

use ely_energy::{trade_ticket_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_ticket_energy().products(vec!["Base Jan-27".into()]))))
}

#[test]
fn trade_ticket_energy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK TRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a product").unwrap(), "missing {}; on screen: {:?}", "text:Choose a product", app.screen().texts());
}
