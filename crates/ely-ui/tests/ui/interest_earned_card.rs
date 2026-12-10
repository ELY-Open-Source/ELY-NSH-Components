//! 0487 InterestEarnedCard: generated from compose; renders and answers its checks.

use ely_banking::{interest_earned_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interest_earned_card().total(12.5).currency("USD").terms(vec!["4.10%".into()])))
}

#[test]
fn interest_earned_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Year to date 12.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Year to date 12.50 USD", app.screen().texts());
    assert!(app.screen().matches("text:4.10%").unwrap(), "missing {}; on screen: {:?}", "text:4.10%", app.screen().texts());
}
