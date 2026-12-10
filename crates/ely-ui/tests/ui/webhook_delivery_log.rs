//! 1129 WebhookDeliveryLog: generated from compose; renders and answers its checks.

use ely_saas::{webhook_delivery_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(webhook_delivery_log().times(vec!["10:02".into(), "10:05".into()]).events(vec!["invoice.paid".into(), "seat.added".into()]).codes(vec![200, 500]).durations(vec![120.0, 3000.0]).payloads(vec!["{}".into(), "{}".into()]).on_redeliver(move |i: &u32| said.set(format!("again {i}").into())))))
}

#[test]
fn webhook_delivery_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:seat.added").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REDELIVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again 1").unwrap(), "missing {}; on screen: {:?}", "text:said:again 1", app.screen().texts());
}
