//! 2460 FireSpreadModel: generated from compose; renders and answers its checks.

use ely_gov::{fire_spread_model};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_spread_model().conditions(vec!["32 km/h".into()]).sectors(vec!["North ridge".into()]).hours(vec!["+1h".into(), "+2h".into()]).chance(vec![vec![20.0, 60.0]]).burned(vec![40.0, 95.0]))))
}

#[test]
fn fire_spread_model_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^32 km/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^32 km/h$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^North ridge$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^North ridge$/i", app.screen().texts());
}
