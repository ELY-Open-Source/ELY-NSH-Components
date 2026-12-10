//! 0795 NeighborDelivery: generated from compose; renders and answers its checks.

use ely_logistics::{neighbor_delivery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(neighbor_delivery().recipient("ANA BERG")))
}

#[test]
fn neighbor_delivery_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NEIGHBOUR NAME").unwrap(), "missing {}; on screen: {:?}", "text:NEIGHBOUR NAME", app.screen().texts());
}
