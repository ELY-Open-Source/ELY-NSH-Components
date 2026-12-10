//! 0674 PriceDropAlert: generated from compose; renders and answers its checks.

use ely_commerce::{PriceDropAlertEvent, price_drop_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_drop_alert().price(100.0).history(vec![120.0, 110.0, 100.0]).currency("USD").on_change(move |e: &PriceDropAlertEvent| { let PriceDropAlertEvent::Change(o, t) = e; said.set(format!("watch {o} {t}").into()) })))
}

#[test]
fn price_drop_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch true 90").unwrap(), "missing {}; on screen: {:?}", "text:said:watch true 90", app.screen().texts());
}
