//! 2227 CycleTimeChart: generated from compose; renders and answers its checks.

use ely_industry::{cycle_time_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cycle_time_chart().stations(vec!["Weld".into(), "Paint".into()]).samples(vec![vec![50.0, 54.0], vec![62.0, 66.0]]).takt(58.0))))
}

#[test]
fn cycle_time_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/58\\.0/").unwrap(), "missing {}; on screen: {:?}", "label:/58\\.0/", app.screen().texts());
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}
