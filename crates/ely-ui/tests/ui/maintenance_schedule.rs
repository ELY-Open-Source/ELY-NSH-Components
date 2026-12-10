//! 1717 MaintenanceSchedule: generated from compose; renders and answers its checks.

use ely_car::{maintenance_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(maintenance_schedule().services(vec!["Year 1".into(), "Year 2".into()]).due(vec!["Cabin filter".into(), "Brake fluid".into()]).next(1))))
}

#[test]
fn maintenance_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/brake fluid/i").unwrap(), "missing {}; on screen: {:?}", "text:/brake fluid/i", app.screen().texts());
}
