//! 0466 SubscriptionTierCard: generated from compose; renders and answers its checks.

use ely_finance::{subscription_tier_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(subscription_tier_card().on_subscribe(move |e: &ely_finance::SubscriptionTierCardEvent| { let ely_finance::SubscriptionTierCardEvent::Subscribe(t, b) = e; said.set(format!("sub {t} {b}").into()) })))
}

#[test]
fn subscription_tier_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SELECT PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:sub 0 0", app.screen().texts());
}
