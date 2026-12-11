//! 2334 HydroReservoir: generated from compose; renders and answers its checks.

use ely_energy::{hydro_reservoir};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hydro_reservoir().level(0.64).flows(vec!["412 m³/s".into()]))))
}

#[test]
fn hydro_reservoir_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^412 m³.s$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^412 m³.s$/i", app.screen().texts());
}
