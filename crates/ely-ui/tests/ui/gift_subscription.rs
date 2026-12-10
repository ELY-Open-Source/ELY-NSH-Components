//! 2039 GiftSubscription: generated from compose; renders and answers its checks.

use ely_media::{GiftSubscriptionEvent, gift_subscription};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gift_subscription().creator("Sky").monthly(5.0).currency("$").on_gift(move |e: &GiftSubscriptionEvent| if let GiftSubscriptionEvent::Gift(_, m) = e { said.set(format!("gift {m}").into()) }))))
}

#[test]
fn gift_subscription_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:6 MONTHS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND GIFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift 6").unwrap(), "missing {}; on screen: {:?}", "text:said:gift 6", app.screen().texts());
}
