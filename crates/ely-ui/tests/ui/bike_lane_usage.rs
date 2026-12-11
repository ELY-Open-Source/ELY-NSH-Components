//! 2478 BikeLaneUsage: generated from compose; renders and answers its checks.

use ely_gov::{bike_lane_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bike_lane_usage().lanes(vec!["Canal path".into()]).hourly(vec![vec![120.0, 340.0]]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn bike_lane_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Canal path$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Canal path$/i", app.screen().texts());
}
