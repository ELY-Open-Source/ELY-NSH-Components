//! 0794 VehicleInspection: generated from compose; renders and answers its checks.

use ely_logistics::{VehicleInspectionEvent, vehicle_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_inspection().parts(vec!["TYRES".into(), "LIGHTS".into()]).on_submit(move |e: &VehicleInspectionEvent| { let VehicleInspectionEvent::Submit(d, _) = e; said.set(format!("submit {}", d.len()).into()) })))
}

#[test]
fn vehicle_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEFECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Report safety-critical defects to fleet maintenance before leaving depot.").unwrap(), "missing {}; on screen: {:?}", "text:Report safety-critical defects to fleet maintenance before leaving depot.", app.screen().texts());
    app.press("text:SUBMIT INSPECTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 1", app.screen().texts());
}
