//! 1124 NotificationSettings: generated from compose; renders and answers its checks.

use ely_saas::{notification_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(notification_settings().channels(vec!["Email".into(), "Slack".into()]).events(vec!["Invoice paid".into(), "Seat added".into()]).on(vec![vec![0], vec![]]).on_change(move |e: &ely_saas::NotificationSettingsEvent| { if let ely_saas::NotificationSettingsEvent::Change(c, v) = e { said.set(format!("ch {c} {v:?}").into()) } }))))
}

#[test]
fn notification_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SLACK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Seat added").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ch 1 [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:ch 1 [1]", app.screen().texts());
}
