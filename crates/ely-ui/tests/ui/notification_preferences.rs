//! 0472 NotificationPreferences: generated from compose; renders and answers its checks.

use ely_finance::{notification_preferences};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(notification_preferences().values(vec![vec![0]]).on_change(move |e: &ely_finance::NotificationPreferencesEvent| { let ely_finance::NotificationPreferencesEvent::Change(a, b, c) = e; said.set(format!("pref {a} {b} {c}").into()) })))
}

#[test]
fn notification_preferences_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Quiet hours start").unwrap(), "missing {}; on screen: {:?}", "label:Quiet hours start", app.screen().texts());
}
