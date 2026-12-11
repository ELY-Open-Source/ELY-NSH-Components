//! 2372 RiskLimitsEnergy: generated from compose; renders and answers its checks.

use ely_energy::{risk_limits_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(risk_limits_energy().limits(vec!["VaR".into()]).used(vec![104.0]))))
}

#[test]
fn risk_limits_energy_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Limit breach Breached/i").unwrap(), "missing {}; on screen: {:?}", "label:/Limit breach Breached/i", app.screen().texts());
}
