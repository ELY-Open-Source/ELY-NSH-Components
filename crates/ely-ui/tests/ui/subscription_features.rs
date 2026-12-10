//! 1726 SubscriptionFeatures: generated from compose; renders and answers its checks.

use ely_car::{subscription_features};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subscription_features().features(vec!["Heated rear seats".into()]).prices(vec!["£5 a month".into()]).states(vec![1]).on_subscribe(move |i: &u32| said.set(format!("subscribe {i}").into())))))
}

#[test]
fn subscription_features_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:subscribe 0").unwrap(), "missing {}; on screen: {:?}", "text:said:subscribe 0", app.screen().texts());
}
