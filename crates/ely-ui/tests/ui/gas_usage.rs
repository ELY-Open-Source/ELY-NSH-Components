//! 1570 GasUsage: generated from compose; renders and answers its checks.

use ely_home::{gas_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gas_usage().reading(4182).days(vec![3.1, 2.8]))))
}

#[test]
fn gas_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Gas meter/i").unwrap(), "missing {}; on screen: {:?}", "label:/Gas meter/i", app.screen().texts());
}
