//! 0547 TipSelector: generated from compose; renders and answers its checks.

use ely_banking::{tip_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tip_selector().bill(100.0).shares(vec![15.0, 20.0]).currency("USD")))
}

#[test]
fn tip_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:115.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:115.00 USD", app.screen().texts());
    app.press("text:20%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:120.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:120.00 USD", app.screen().texts());
}
