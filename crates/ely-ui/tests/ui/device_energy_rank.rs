//! 1560 DeviceEnergyRank: generated from compose; renders and answers its checks.

use ely_home::{device_energy_rank};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_energy_rank().names(vec!["Heat pump".into()]).kwh(vec![312.0]))))
}

#[test]
fn device_energy_rank_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/heat pump/i").unwrap(), "missing {}; on screen: {:?}", "text:/heat pump/i", app.screen().texts());
}
