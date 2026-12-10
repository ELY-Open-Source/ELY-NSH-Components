//! 2050 PricingToggle: generated from compose; renders and answers its checks.

use ely_media::{pricing_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pricing_toggle().monthly(10.0).yearly(96.0).currency("USD").on_change(move |i: &u32| said.set(format!("bill {i}").into())))))
}

#[test]
fn pricing_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:YEARLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bill 1").unwrap(), "missing {}; on screen: {:?}", "text:said:bill 1", app.screen().texts());
}
