//! 2508 WaterSupplyStatus: generated from compose; renders and answers its checks.

use ely_gov::{water_supply_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_supply_status().reservoir(0.72).rows(vec![vec!["Old Town".into(), "Normal".into(), "0.32 MPa".into()]]).planned(vec!["Main repair, Elm Rd".into()]).dates(vec!["Dec 12 22:00-04:00".into()]))))
}

#[test]
fn water_supply_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^0.32 MPa$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^0.32 MPa$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Main repair, Elm Rd$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Main repair, Elm Rd$/i", app.screen().texts());
}
