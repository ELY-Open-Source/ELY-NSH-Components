//! 1118 BillingAlerts: generated from compose; renders and answers its checks.

use ely_saas::{billing_alerts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(billing_alerts().budget(2000.0).currency("USD").channels(vec!["Email".into(), "Slack".into()]).on_save(move |e: &ely_saas::BillingAlertsEvent| { let ely_saas::BillingAlertsEvent::Save(_, c, _) = e; said.set(format!("via {c:?}").into()) }))))
}

#[test]
fn billing_alerts_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Slack").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ALERTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:via [\"Slack\"]").unwrap(), "missing {}; on screen: {:?}", "text:said:via [\"Slack\"]", app.screen().texts());
}
