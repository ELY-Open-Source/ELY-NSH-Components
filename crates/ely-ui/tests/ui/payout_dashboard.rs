//! 2045 PayoutDashboard: generated from compose; renders and answers its checks.

use ely_media::{payout_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payout_dashboard().balance(120.0).floor(100.0).currency("EUR").on_withdraw(move || said.set("withdraw".into())))))
}

#[test]
fn payout_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WITHDRAW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:withdraw").unwrap(), "missing {}; on screen: {:?}", "text:said:withdraw", app.screen().texts());
}
