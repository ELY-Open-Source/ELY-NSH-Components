//! 0775 LaneRateTable: generated from compose; renders and answers its checks.

use ely_logistics::{lane_rate_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_rate_table().rows(vec![vec!["OSLO".into(), "BERGEN".into(), "FTL".into(), "820".into(), "2027-06-30".into()]])))
}

#[test]
fn lane_rate_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BERGEN").unwrap(), "missing {}; on screen: {:?}", "text:BERGEN", app.screen().texts());
}
