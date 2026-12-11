//! 2324 WindFarmMap: generated from compose; renders and answers its checks.

use ely_energy::{wind_farm_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wind_farm_map().turbines(vec![vec![0.0, 1.0, 2.0, 3.2]]))))
}

#[test]
fn wind_farm_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Producing/i").unwrap(), "missing {}; on screen: {:?}", "label:/Producing/i", app.screen().texts());
}
