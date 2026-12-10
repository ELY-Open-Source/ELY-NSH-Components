//! 2164 ParentalSpendLimit: generated from compose; renders and answers its checks.

use ely_game::{parental_spend_limit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_spend_limit().limit(20.0).spent(5.0).currency("EUR"))))
}

#[test]
fn parental_spend_limit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/5\\.00/").unwrap(), "missing {}; on screen: {:?}", "label:/5\\.00/", app.screen().texts());
    assert!(app.screen().matches("label:Parent PIN").unwrap(), "missing {}; on screen: {:?}", "label:Parent PIN", app.screen().texts());
}
