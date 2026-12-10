//! 1561 SolarProduction: generated from compose; renders and answers its checks.

use ely_home::{solar_production};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(solar_production().value("3.2 kW").delta("+12%"))))
}

#[test]
fn solar_production_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/3.2 kW/i").unwrap(), "missing {}; on screen: {:?}", "text:/3.2 kW/i", app.screen().texts());
}
