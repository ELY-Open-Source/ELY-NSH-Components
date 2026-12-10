//! 1804 PriceAlertTravel: generated from compose; renders and answers its checks.

use ely_travel::{price_alert_travel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(price_alert_travel().route("LHR to LIS").on_alert(move |v: &bool| said.set(format!("alert {v}").into())))))
}

#[test]
fn price_alert_travel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Price drop alert/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert true").unwrap(), "missing {}; on screen: {:?}", "text:said:alert true", app.screen().texts());
}
