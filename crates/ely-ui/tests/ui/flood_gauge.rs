//! 2458 FloodGauge: generated from compose; renders and answers its checks.

use ely_gov::{flood_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flood_gauge().station("East Bridge").level(4.82).warning(4.5).danger(5.5).history(vec![4.1, 4.8]).hours(vec!["06".into(), "07".into()]))))
}

#[test]
fn flood_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^East Bridge$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^East Bridge$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^4.82$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^4.82$/i", app.screen().texts());
    assert!(app.screen().matches("text:Warning level").unwrap(), "missing {}; on screen: {:?}", "text:Warning level", app.screen().texts());
}
