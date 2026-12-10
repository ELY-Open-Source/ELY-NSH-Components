//! 1143 FeedbackWidget: generated from compose; renders and answers its checks.

use ely_saas::{feedback_widget};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feedback_widget().topics(vec!["Billing".into()]).on_send(move |e: &ely_saas::FeedbackWidgetEvent| { let ely_saas::FeedbackWidgetEvent::Send(s, _, _, _) = e; said.set(format!("score {s}").into()) }))))
}

#[test]
fn feedback_widget_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/(^|[^0-9])4([^0-9]|$)/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND FEEDBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:score 4").unwrap(), "missing {}; on screen: {:?}", "text:said:score 4", app.screen().texts());
    assert!(app.screen().matches("text:FEEDBACK RECEIVED").unwrap(), "missing {}; on screen: {:?}", "text:FEEDBACK RECEIVED", app.screen().texts());
}
