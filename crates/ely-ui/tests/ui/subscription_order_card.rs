//! 0663 SubscriptionOrderCard: generated from compose; renders and answers its checks.

use ely_commerce::{subscription_order_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(subscription_order_card().product("COFFEE").next("APR 20").on_skip(move || said.set("skip".into()))))
}

#[test]
fn subscription_order_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
