//! 0534 SavedCardSelector: generated from compose; renders and answers its checks.

use ely_banking::{saved_card_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(saved_card_selector().cards(vec!["VISA 4821".into(), "AMEX 1007".into()]).expiries(vec!["09/29".into(), "01/28".into()])))
}

#[test]
fn saved_card_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VISA 4821").unwrap(), "missing {}; on screen: {:?}", "text:VISA 4821", app.screen().texts());
    assert!(app.screen().matches("text:SELECTED CARD").unwrap(), "missing {}; on screen: {:?}", "text:SELECTED CARD", app.screen().texts());
}
