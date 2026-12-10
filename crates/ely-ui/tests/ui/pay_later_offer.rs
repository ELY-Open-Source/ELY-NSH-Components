//! 0535 PayLaterOffer: generated from compose; renders and answers its checks.

use ely_banking::{pay_later_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pay_later_offer().amount(200.0).currency("USD").on_choose(move || said.set("choose".into()))))
}

#[test]
fn pay_later_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:50.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:50.00 USD", app.screen().texts());
    app.press("text:CHOOSE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}
