//! 2209 PreventiveSchedule: generated from compose; renders and answers its checks.

use ely_industry::{preventive_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preventive_schedule().tasks(vec!["Lube P-101".into(), "Belt check".into()]).starts(vec![2, 9]).days(vec![1, 2]).today(1))))
}

#[test]
fn preventive_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Lube P-101/i").unwrap(), "missing {}; on screen: {:?}", "text:/Lube P-101/i", app.screen().texts());
    assert!(app.screen().matches("text:/Preventive schedule/i >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:/Preventive schedule/i >> nth=0", app.screen().texts());
}
