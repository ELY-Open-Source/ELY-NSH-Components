//! 2349 DispatchSignal: generated from compose; renders and answers its checks.

use ely_energy::{dispatch_signal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_signal().setpoint("-420").lit(true))))
}

#[test]
fn dispatch_signal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/AGC tracking Following/i").unwrap(), "missing {}; on screen: {:?}", "label:/AGC tracking Following/i", app.screen().texts());
}
