//! 2393 NeighborCompare: generated from compose; renders and answers its checks.

use ely_energy::{neighbor_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(neighbor_compare().usage(vec!["612 kWh".into()]).lit(true))))
}

#[test]
fn neighbor_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:612 kWh").unwrap(), "missing {}; on screen: {:?}", "text:612 kWh", app.screen().texts());
    assert!(app.screen().matches("label:/Usage vs average Above average/i").unwrap(), "missing {}; on screen: {:?}", "label:/Usage vs average Above average/i", app.screen().texts());
}
