//! 0771 TemperatureLog: generated from compose; renders and answers its checks.

use ely_logistics::{temperature_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_log().ticks(vec!["08:00".into(), "09:00".into()]).readings(vec![4.0, 9.5]).limits(vec![2.0, 8.0]).excursions(vec!["09:00 · 25 MIN".into()])))
}

#[test]
fn temperature_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:00 · 25 MIN").unwrap(), "missing {}; on screen: {:?}", "text:09:00 · 25 MIN", app.screen().texts());
}
