//! 0524 CreditCardStatement: generated from compose; renders and answers its checks.

use ely_banking::{credit_card_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_card_statement().figures(vec!["$812.40".into()]).on_pay(move || said.set("pay".into()))))
}

#[test]
fn credit_card_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$812.40").unwrap(), "missing {}; on screen: {:?}", "text:$812.40", app.screen().texts());
    app.press("text:PAY STATEMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
