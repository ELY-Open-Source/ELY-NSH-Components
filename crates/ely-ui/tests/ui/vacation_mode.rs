//! 1591 VacationMode: generated from compose; renders and answers its checks.

use ely_home::{vacation_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vacation_mode().dates("2026-12-20/2027-01-03").on_change(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[test]
fn vacation_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Vacation mode/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on true").unwrap(), "missing {}; on screen: {:?}", "text:said:on true", app.screen().texts());
}
