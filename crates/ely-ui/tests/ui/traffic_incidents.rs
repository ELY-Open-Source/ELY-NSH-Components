//! 1641 TrafficIncidents: generated from compose; renders and answers its checks.

use ely_car::{traffic_incidents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_incidents())))
}

#[test]
fn traffic_incidents_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO INCIDENTS ON ROUTE.").unwrap(), "missing {}; on screen: {:?}", "text:NO INCIDENTS ON ROUTE.", app.screen().texts());
}
