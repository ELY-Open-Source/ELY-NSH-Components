//! 2367 ImbalanceCost: generated from compose; renders and answers its checks.

use ely_energy::{imbalance_cost};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(imbalance_cost().cost("€38,120").prices(vec!["€42.10".into()]))))
}

#[test]
fn imbalance_cost_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:€38,120").unwrap(), "missing {}; on screen: {:?}", "text:€38,120", app.screen().texts());
    assert!(app.screen().matches("text:€42.10").unwrap(), "missing {}; on screen: {:?}", "text:€42.10", app.screen().texts());
}
