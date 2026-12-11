//! 2340 SocSohGauge: generated from compose; renders and answers its checks.

use ely_energy::{soc_soh_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soc_soh_gauge().soc(64.0).soh(0.93))))
}

#[test]
fn soc_soh_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/State of health/i").unwrap(), "missing {}; on screen: {:?}", "label:/State of health/i", app.screen().texts());
}
