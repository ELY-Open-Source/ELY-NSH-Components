//! 2401 FlowMeterPanel: generated from compose; renders and answers its checks.

use ely_energy::{flow_meter_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flow_meter_panel().serial(4471).rate("1284.6").lit(true))))
}

#[test]
fn flow_meter_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Calibration valid Calibrated/i").unwrap(), "missing {}; on screen: {:?}", "label:/Calibration valid Calibrated/i", app.screen().texts());
}
