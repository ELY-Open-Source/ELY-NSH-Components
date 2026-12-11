//! 2365 CarbonCredits: generated from compose; renders and answers its checks.

use ely_energy::{carbon_credits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(carbon_credits().held("412,000").on_buy(move || said.set("buy".into())))))
}

#[test]
fn carbon_credits_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412,000").unwrap(), "missing {}; on screen: {:?}", "text:412,000", app.screen().texts());
    app.press("text:BUY ALLOWANCES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
