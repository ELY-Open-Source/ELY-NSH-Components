//! 2382 EvChargingSchedule: generated from compose; renders and answers its checks.

use ely_energy::{ev_charging_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ev_charging_schedule().ready("07:00").checked(false).on_smart(move |b: &bool| said.set(format!("smart {b}").into())))))
}

#[test]
fn ev_charging_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Smart off-peak charging").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:smart true").unwrap(), "missing {}; on screen: {:?}", "text:said:smart true", app.screen().texts());
}
