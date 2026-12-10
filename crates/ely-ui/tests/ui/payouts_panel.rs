//! 0700 PayoutsPanel: generated from compose; renders and answers its checks.

use ely_commerce::{payouts_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payouts_panel().balance(1200.0).next("APR 15").currency("USD").on_withdraw(move || said.set("withdraw".into()))))
}

#[test]
fn payouts_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Available balance 1200.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Available balance 1200.00 USD", app.screen().texts());
    app.press("text:WITHDRAW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:withdraw").unwrap(), "missing {}; on screen: {:?}", "text:said:withdraw", app.screen().texts());
}
