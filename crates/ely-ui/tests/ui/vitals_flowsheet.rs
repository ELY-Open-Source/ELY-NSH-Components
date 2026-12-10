//! 0858 VitalsFlowsheet: generated from compose; renders and answers its checks.

use ely_medical::{vitals_flowsheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vitals_flowsheet().vitals(vec!["Pulse".into()]).units(vec!["bpm".into()]).times(vec!["08:00".into(), "12:00".into()]).values(vec![vec![72.0, 88.0]])))
}

#[test]
fn vitals_flowsheet_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pulse >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:Pulse >> nth=0", app.screen().texts());
    assert!(app.screen().matches("text:88").unwrap(), "missing {}; on screen: {:?}", "text:88", app.screen().texts());
}
