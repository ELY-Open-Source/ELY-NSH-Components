//! 0740 ZoneUtilization: generated from compose; renders and answers its checks.

use ely_logistics::{zone_utilization};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(zone_utilization().zones(vec!["AMBIENT".into(), "COLD".into()]).used(vec![80.0, 20.0]).capacity(vec![100.0, 100.0])))
}

#[test]
fn zone_utilization_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:COLD").unwrap(), "missing {}; on screen: {:?}", "text:COLD", app.screen().texts());
}
