//! 0407 CashBalanceCard: generated from compose; renders and answers its checks.

use ely_finance::{cash_balance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cash_balance_card().currencies(vec!["USD".into(), "EUR".into()]).balances(vec![vec![1000.0, 50.0, 950.0], vec![200.0, 0.0, 200.0]]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn cash_balance_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:950.00").unwrap(), "missing {}; on screen: {:?}", "text:950.00", app.screen().texts());
    app.press("text:DEPOSIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deposit").unwrap(), "missing {}; on screen: {:?}", "text:said:deposit", app.screen().texts());
}
