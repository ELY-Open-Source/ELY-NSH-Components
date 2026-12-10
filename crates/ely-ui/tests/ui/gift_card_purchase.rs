//! 0676 GiftCardPurchase: generated from compose; renders and answers its checks.

use ely_commerce::{GiftCardPurchaseEvent, gift_card_purchase};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_card_purchase().amounts(vec![25.0, 50.0]).currency("USD").on_buy(move |e: &GiftCardPurchaseEvent| { let GiftCardPurchaseEvent::Buy(a, _) = e; said.set(format!("gift {a}").into()) })))
}

#[test]
fn gift_card_purchase_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD GIFT CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift 25").unwrap(), "missing {}; on screen: {:?}", "text:said:gift 25", app.screen().texts());
}
