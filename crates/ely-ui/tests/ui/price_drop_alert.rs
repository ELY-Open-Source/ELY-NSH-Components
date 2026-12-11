//! 0674 PriceDropAlert: generated from compose; renders and answers its checks.

use ely_commerce::{PriceDropAlertEvent, price_drop_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_base::button().label("tick").on_press(move || price.update(|p| *p -= 10.0))).child(scroll().h(px(1600.0)).child(price_drop_alert().price(price).history(vec![120.0, 110.0, 100.0]).currency("USD").on_change(move |e: &PriceDropAlertEvent| { let PriceDropAlertEvent::Change(o, t) = e; said.set(format!("watch {o} {t}").into()) }))) }))
}

#[test]
fn price_drop_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch true 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch true 81", app.screen().texts());
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch false 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch false 81", app.screen().texts());
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch true 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch true 81", app.screen().texts());
}
