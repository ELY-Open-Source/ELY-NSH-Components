//! 0469 MarketDataAgreement: generated from compose; renders and answers its checks.

use ely_finance::{market_data_agreement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_data_agreement().terms(vec!["Data is for personal use.".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn market_data_agreement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline").unwrap(), "missing {}; on screen: {:?}", "text:said:decline", app.screen().texts());
}
