//! 0552 LoanOfferCard: generated from compose; renders and answers its checks.

use ely_banking::{loan_offer_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_offer_card().apr("6.49").lender("NORD BANK").on_accept(move || said.set("accept".into()))))
}

#[test]
fn loan_offer_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORD BANK").unwrap(), "missing {}; on screen: {:?}", "text:NORD BANK", app.screen().texts());
    app.press("text:ACCEPT OFFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept").unwrap(), "missing {}; on screen: {:?}", "text:said:accept", app.screen().texts());
}
