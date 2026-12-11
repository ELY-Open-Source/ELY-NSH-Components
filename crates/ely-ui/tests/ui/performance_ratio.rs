//! 2322 PerformanceRatio: generated from compose; renders and answers its checks.

use ely_energy::{performance_ratio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(performance_ratio().ratio(81.4).yields(vec!["52.1 MWh".into(), "42.4 MWh".into()]))))
}

#[test]
fn performance_ratio_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42.4 MWh").unwrap(), "missing {}; on screen: {:?}", "text:42.4 MWh", app.screen().texts());
}
