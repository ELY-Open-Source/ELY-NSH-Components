//! 1107 CancelSubscriptionFlow: generated from compose; renders and answers its checks.

use ely_saas::{cancel_subscription_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(cancel_subscription_flow().reasons(vec!["Too expensive".into()]).offer("Half price for 3 months").ends("1 Jan").on_stay(move || said.set("stay".into())))))
}

#[test]
fn cancel_subscription_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:KEEP PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stay").unwrap(), "missing {}; on screen: {:?}", "text:said:stay", app.screen().texts());
}
