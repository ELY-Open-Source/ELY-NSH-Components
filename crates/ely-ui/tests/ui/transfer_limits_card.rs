//! 0508 TransferLimitsCard: generated from compose; renders and answers its checks.

use ely_banking::{transfer_limits_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(transfer_limits_card().used(vec![50.0, 10.0, 100.0]).limits(vec![100.0, 100.0, 1000.0]).currency("USD").on_raise(move || said.set("raise".into())))))
}

#[test]
fn transfer_limits_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:50%").unwrap(), "missing {}; on screen: {:?}", "text:50%", app.screen().texts());
    app.press("text:REQUEST INCREASE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:raise").unwrap(), "missing {}; on screen: {:?}", "text:said:raise", app.screen().texts());
}
