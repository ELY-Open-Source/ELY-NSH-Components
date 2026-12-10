//! 1785 HelmetReminder: generated from compose; renders and answers its checks.

use ely_travel::{helmet_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(helmet_reminder().on_wearing(move |v: &bool| said.set(format!("wearing {v}").into())))))
}

#[test]
fn helmet_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/I am wearing a helmet/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wearing true").unwrap(), "missing {}; on screen: {:?}", "text:said:wearing true", app.screen().texts());
}
