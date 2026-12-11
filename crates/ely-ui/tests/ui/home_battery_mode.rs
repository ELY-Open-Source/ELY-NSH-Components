//! 2381 HomeBatteryMode: generated from compose; renders and answers its checks.

use ely_energy::{home_battery_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_battery_mode().charge(0.7).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn home_battery_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Backup only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}
