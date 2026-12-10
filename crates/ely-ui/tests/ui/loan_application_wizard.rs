//! 0553 LoanApplicationWizard: generated from compose; renders and answers its checks.

use ely_banking::{loan_application_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_application_wizard())))
}

#[test]
fn loan_application_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOAN PURPOSE").unwrap(), "missing {}; on screen: {:?}", "text:LOAN PURPOSE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:REQUESTED AMOUNT").unwrap(), "missing {}; on screen: {:?}", "text:REQUESTED AMOUNT", app.screen().texts());
}
