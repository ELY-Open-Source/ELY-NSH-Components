//! 0488 LowBalanceBanner: generated from compose; renders and answers its checks.

use ely_banking::{low_balance_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(low_balance_banner().balance(40.0).threshold(100.0).currency("USD").on_transfer(move || said.set("transfer".into()))))
}

#[test]
fn low_balance_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD FUNDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:transfer").unwrap(), "missing {}; on screen: {:?}", "text:said:transfer", app.screen().texts());
    app.press("label:Dismiss").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:ADD FUNDS").unwrap(), "still shows {}; on screen: {:?}", "text:ADD FUNDS", app.screen().texts());
}
