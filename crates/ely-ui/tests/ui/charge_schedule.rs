//! 1693 ChargeSchedule: generated from compose; renders and answers its checks.

use ely_car::{charge_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_schedule().start("23:30").ready("07:00").on_change(move |v: &bool| said.set(format!("schedule {v}").into())))))
}

#[test]
fn charge_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Scheduled charging/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:schedule true").unwrap(), "missing {}; on screen: {:?}", "text:said:schedule true", app.screen().texts());
}
