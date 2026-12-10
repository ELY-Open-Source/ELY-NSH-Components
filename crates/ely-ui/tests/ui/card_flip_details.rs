//! 0514 CardFlipDetails: generated from compose; renders and answers its checks.

use ely_banking::{card_flip_details};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_flip_details().number("4000123412344821").expiry("09/29").code("123")))
}

#[test]
fn card_flip_details_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO REVEAL").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO REVEAL", app.screen().texts());
    assert!(!app.screen().matches("text:123").unwrap(), "still shows {}; on screen: {:?}", "text:123", app.screen().texts());
}
