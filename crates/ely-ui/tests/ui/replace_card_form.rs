//! 0521 ReplaceCardForm: generated from compose; renders and answers its checks.

use ely_banking::{replace_card_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replace_card_form().address(vec!["12 HARBOR ST".into()])))
}

#[test]
fn replace_card_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CURRENT CARD BLOCKED").unwrap(), "missing {}; on screen: {:?}", "text:CURRENT CARD BLOCKED", app.screen().texts());
    app.press("text:STOLEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CURRENT CARD STAYS ACTIVE").unwrap(), "missing {}; on screen: {:?}", "text:CURRENT CARD STAYS ACTIVE", app.screen().texts());
}
