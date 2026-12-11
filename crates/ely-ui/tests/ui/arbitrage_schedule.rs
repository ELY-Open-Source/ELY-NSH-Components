//! 2347 ArbitrageSchedule: generated from compose; renders and answers its checks.

use ely_energy::{arbitrage_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arbitrage_schedule().margin(1840.0))))
}

#[test]
fn arbitrage_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/1840/").unwrap(), "missing {}; on screen: {:?}", "label:/1840/", app.screen().texts());
}
