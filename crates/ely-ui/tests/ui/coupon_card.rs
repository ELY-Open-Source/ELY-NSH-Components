//! 0666 CouponCard: generated from compose; renders and answers its checks.

use ely_commerce::{coupon_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_card().value("$10 OFF").condition("ON $50+").expires("APR 30").on_claim(move || said.set("claim".into()))))
}

#[test]
fn coupon_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$10 OFF").unwrap(), "missing {}; on screen: {:?}", "text:$10 OFF", app.screen().texts());
    app.press("text:CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim").unwrap(), "missing {}; on screen: {:?}", "text:said:claim", app.screen().texts());
}
