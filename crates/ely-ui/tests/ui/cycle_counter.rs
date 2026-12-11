//! 2344 CycleCounter: generated from compose; renders and answers its checks.

use ely_energy::{cycle_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cycle_counter().cycles(1460).limit(6000))))
}

#[test]
fn cycle_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Equivalent cycles/i").unwrap(), "missing {}; on screen: {:?}", "label:/Equivalent cycles/i", app.screen().texts());
}
