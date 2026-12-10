//! 1834 CheckInReminder: generated from compose; renders and answers its checks.

use ely_travel::{check_in_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(check_in_reminder().flight("TP 1351 at 07:40").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn check_in_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Check in/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}
