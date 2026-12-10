//! 0765 VehicleCard: generated from compose; renders and answers its checks.

use ely_logistics::{vehicle_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_card().plate("EL 12345").model("VOLVO FH").state(1).fuel(62.0).details(vec!["182 400 KM".into(), "JAN 12".into(), "A. BERG".into()]).on_log(move || said.set("log".into()))))
}

#[test]
fn vehicle_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:IDLE").unwrap(), "missing {}; on screen: {:?}", "text:IDLE", app.screen().texts());
    app.press("text:TRIP LOG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log").unwrap(), "missing {}; on screen: {:?}", "text:said:log", app.screen().texts());
}
