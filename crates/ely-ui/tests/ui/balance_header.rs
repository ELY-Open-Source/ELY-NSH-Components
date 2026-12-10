//! 0475 BalanceHeader: generated from compose; renders and answers its checks.

use ely_banking::{balance_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(balance_header().account("CHECKING").balance(1234.5).available(1000.0).currency("USD")))
}

#[test]
fn balance_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Current balance 1234.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Current balance 1234.50 USD", app.screen().texts());
    app.press("label:Hide balance").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("label:Current balance 1234.50 USD").unwrap(), "still shows {}; on screen: {:?}", "label:Current balance 1234.50 USD", app.screen().texts());
}
