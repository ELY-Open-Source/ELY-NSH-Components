//! 2190 MotorStatus: generated from compose; renders and answers its checks.

use ely_industry::{motor_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(motor_status().name("M-7").amps(42.0).rated(50.0).readings(vec!["68 °C".into(), "1480 rpm".into(), "2.1 mm/s".into()]).state(2))))
}

#[test]
fn motor_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1480/").unwrap(), "missing {}; on screen: {:?}", "text:/1480/", app.screen().texts());
    assert!(app.screen().matches("label:Fault").unwrap(), "missing {}; on screen: {:?}", "label:Fault", app.screen().texts());
}
